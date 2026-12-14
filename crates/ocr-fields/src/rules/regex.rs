//! Interpreter for the rule patterns compiled by the build script. The target
//! needs only the matching instructions and shared Unicode character classes.

use std::{collections::HashSet, sync::LazyLock};

include!("../../rules_program.rs");

struct CharClass {
    ascii: u128,
    range_table: u16,
}

impl CharClass {
    fn contains(&self, ch: char, program: &Program) -> bool {
        if ch.is_ascii() {
            self.ascii >> (ch as u32) & 1 != 0
        } else {
            let value = ch as u32;
            let ranges = &program.unicode_ranges[usize::from(self.range_table)];
            ranges
                .get(ranges.partition_point(|&(_, hi)| hi < value))
                .is_some_and(|&(lo, _)| lo <= value)
        }
    }
}

pub(in crate::rules) mod compiled {
    include!(concat!(env!("OUT_DIR"), "/rules_regex.rs"));
}

use compiled::{LITERALS, LOOKS, PROGRAM_LEN, WORD};

struct Program {
    ops: Box<[Op]>,
    dispatch: Box<[[u16; 129]]>,
    runs: Box<[Box<[u16]>]>,
    classes: Box<[CharClass]>,
    unicode_ranges: Box<[Box<[(u32, u32)]>]>,
}

struct ReadProgram<'a>(&'a [u8]);

impl ReadProgram<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (head, tail) = self.0.split_at(N);
        self.0 = tail;
        head.try_into().unwrap()
    }

    fn word(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }

    fn table<T>(&mut self, read: impl Fn(&mut Self) -> T) -> Box<[T]> {
        (0..self.word()).map(|_| read(self)).collect()
    }
}

static PROGRAM: LazyLock<Program> = LazyLock::new(|| {
    let compressed = include_bytes!(concat!(env!("OUT_DIR"), "/rules_regex.bin"));
    let bytes = miniz_oxide::inflate::decompress_to_vec_with_limit(compressed, PROGRAM_LEN)
        .expect("valid embedded rule program");
    let mut reader = ReadProgram(&bytes);
    let ops = reader.table(|r| Op::decode(std::array::from_fn(|_| r.word())));
    let dispatch = reader.table(|r| std::array::from_fn(|_| r.word()));
    let runs = reader.table(|r| r.table(ReadProgram::word));
    let classes = reader.table(|r| CharClass {
        ascii: u128::from_le_bytes(r.take()),
        range_table: r.word(),
    });
    let unicode_ranges =
        reader.table(|r| r.table(|r| (u32::from_le_bytes(r.take()), u32::from_le_bytes(r.take()))));
    assert!(reader.0.is_empty());
    Program {
        ops,
        dispatch,
        runs,
        classes,
        unicode_ranges,
    }
});

const SLOTS: usize = 32;
const UNSET: usize = usize::MAX;

#[derive(Clone, Copy)]
pub(super) struct Regex {
    start: u16,
    ascii: u128,
    non_ascii: bool,
    nullable: bool,
    anchored: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Match<'t> {
    text: &'t str,
    start: usize,
    end: usize,
}

impl<'t> Match<'t> {
    pub(super) fn start(self) -> usize {
        self.start
    }

    pub(super) fn end(self) -> usize {
        self.end
    }

    pub(super) fn as_str(self) -> &'t str {
        &self.text[self.start..self.end]
    }
}

pub(super) struct Captures<'t> {
    text: &'t str,
    slots: [usize; SLOTS],
}

impl<'t> Captures<'t> {
    pub(super) fn get(&self, group: usize) -> Option<Match<'t>> {
        let start = self.slots[2 * group];
        let end = self.slots[2 * group + 1];
        (start != UNSET && end != UNSET).then_some(Match {
            text: self.text,
            start,
            end,
        })
    }
}

#[derive(Default)]
struct Runner {
    branches: Vec<(u16, usize, usize)>,
    undo: Vec<(usize, usize)>,
    visited: HashSet<(u16, usize)>,
}

impl Runner {
    fn run(
        &mut self,
        start: u16,
        text: &str,
        at: usize,
        required_end: Option<usize>,
        slots: &mut Option<&mut [usize; SLOTS]>,
    ) -> Option<usize> {
        self.branches.clear();
        self.undo.clear();
        self.visited.clear();
        let program = &*PROGRAM;
        let (mut pc, mut pos) = (start, at);
        let mut steps = 0;
        loop {
            // For long searches, avoid revisiting a state at the same offset
            // after its preferred path failed. Captures cannot affect a path.
            steps += 1;
            if pc != u16::MAX && (steps < 4096 || self.visited.insert((pc, pos))) {
                pc = match program.ops[usize::from(pc)] {
                    Op::Stop if required_end.is_none_or(|end| end == pos) => return Some(pos),
                    Op::Stop => u16::MAX,
                    Op::Char(class, next) => match text[pos..].chars().next() {
                        Some(ch) if program.classes[usize::from(class)].contains(ch, program) => {
                            pos += ch.len_utf8();
                            next
                        }
                        _ => u16::MAX,
                    },
                    Op::Literal(literal, next) => {
                        let value = LITERALS[usize::from(literal)];
                        if text[pos..].starts_with(value) {
                            pos += value.len();
                            next
                        } else {
                            u16::MAX
                        }
                    }
                    Op::Run(index, next) => {
                        let mut rest = text[pos..].chars();
                        let matched = program.runs[usize::from(index)].iter().all(|&class| {
                            rest.next().is_some_and(|ch| {
                                program.classes[usize::from(class)].contains(ch, program)
                            })
                        });
                        if matched {
                            pos = text.len() - rest.as_str().len();
                            next
                        } else {
                            u16::MAX
                        }
                    }
                    Op::Split(preferred, other) => {
                        self.branches.push((other, pos, self.undo.len()));
                        preferred
                    }
                    Op::Dispatch(index) => {
                        let bucket = text.as_bytes().get(pos).map_or(128, |&ch| ch.min(128));
                        program.dispatch[usize::from(index)][usize::from(bucket)]
                    }
                    Op::Save(slot, next) => {
                        if let Some(slots) = slots.as_deref_mut() {
                            let slot = usize::from(slot);
                            if !self.branches.is_empty() {
                                self.undo.push((slot, slots[slot]));
                            }
                            slots[slot] = pos;
                        }
                        next
                    }
                    Op::Start(next) if pos == 0 => next,
                    Op::End(next) if pos == text.len() => next,
                    Op::Start(_) | Op::End(_) => u16::MAX,
                    Op::Boundary(positive, next) => {
                        let word = &program.classes[usize::from(WORD)];
                        let left = text[..pos]
                            .chars()
                            .next_back()
                            .is_some_and(|ch| word.contains(ch, program));
                        let right = text[pos..]
                            .chars()
                            .next()
                            .is_some_and(|ch| word.contains(ch, program));
                        if (left != right) == positive {
                            next
                        } else {
                            u16::MAX
                        }
                    }
                    Op::Look(index, next) => {
                        let (inner, width, positive) = LOOKS[usize::from(index)];
                        let mut assertion = Runner::default();
                        let found = if width == u16::MAX {
                            assertion.run(inner, text, pos, None, &mut None).is_some()
                        } else {
                            let begin = if width == 0 {
                                Some(pos)
                            } else {
                                text[..pos]
                                    .char_indices()
                                    .rev()
                                    .nth(usize::from(width) - 1)
                                    .map(|(i, _)| i)
                            };
                            begin.is_some_and(|begin| {
                                assertion
                                    .run(inner, text, begin, Some(pos), &mut None)
                                    .is_some()
                            })
                        };
                        if found == positive {
                            next
                        } else {
                            u16::MAX
                        }
                    }
                };
                if pc != u16::MAX {
                    continue;
                }
            }
            let (resume, offset, checkpoint) = self.branches.pop()?;
            (pc, pos) = (resume, offset);
            if let Some(slots) = slots.as_deref_mut() {
                for (slot, previous) in self.undo.drain(checkpoint..).rev() {
                    slots[slot] = previous;
                }
            }
        }
    }
}

impl Regex {
    fn find_from(
        &self,
        text: &str,
        at: usize,
        runner: &mut Runner,
        mut slots: Option<&mut [usize; SLOTS]>,
    ) -> Option<(usize, usize)> {
        let starts = text[at..]
            .char_indices()
            .map(|(i, ch)| (at + i, Some(ch)))
            .chain(self.nullable.then_some((text.len(), None)));
        for (start, ch) in starts {
            if self.anchored && start > 0 {
                return None;
            }
            if !self.nullable
                && !ch.is_some_and(|ch| {
                    if ch.is_ascii() {
                        self.ascii >> (ch as u32) & 1 != 0
                    } else {
                        self.non_ascii
                    }
                })
            {
                continue;
            }
            if let Some(slots) = slots.as_deref_mut() {
                slots.fill(UNSET);
            }
            if let Some(end) = runner.run(self.start, text, start, None, &mut slots) {
                return Some((start, end));
            }
        }
        None
    }

    pub(super) fn is_match(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    pub(super) fn full_match(&self, text: &str) -> bool {
        Runner::default()
            .run(self.start, text, 0, Some(text.len()), &mut None)
            .is_some()
    }

    pub(super) fn find<'t>(&self, text: &'t str) -> Option<Match<'t>> {
        let (start, end) = self.find_from(text, 0, &mut Runner::default(), None)?;
        Some(Match { text, start, end })
    }

    fn iter<'r, 't>(
        &'r self,
        text: &'t str,
        capture_groups: bool,
    ) -> impl Iterator<Item = Captures<'t>> + use<'r, 't> {
        let mut runner = Runner::default();
        let mut at = Some(0);
        let mut previous_end = None;
        std::iter::from_fn(move || loop {
            let mut slots = [UNSET; SLOTS];
            let (start, end) =
                self.find_from(text, at?, &mut runner, capture_groups.then_some(&mut slots))?;
            at = if start == end {
                text[end..].chars().next().map(|ch| end + ch.len_utf8())
            } else {
                Some(end)
            };
            if start == end && previous_end == Some(end) {
                continue;
            }
            previous_end = Some(end);
            slots[0] = start;
            slots[1] = end;
            return Some(Captures { text, slots });
        })
    }

    pub(super) fn matches<'r, 't>(
        &'r self,
        text: &'t str,
    ) -> impl Iterator<Item = Match<'t>> + use<'r, 't> {
        self.iter(text, false)
            .map(|captures| captures.get(0).unwrap())
    }

    pub(super) fn captures<'r, 't>(
        &'r self,
        text: &'t str,
    ) -> impl Iterator<Item = Captures<'t>> + use<'r, 't> {
        self.iter(text, true)
    }

    pub(super) fn replace_all(&self, text: &str, replacement: &str) -> String {
        let mut start = 0;
        let mut output = String::with_capacity(text.len());
        for found in self.captures(text) {
            let matched = found.get(0).unwrap();
            output.push_str(&text[start..matched.start]);
            if let Some(suffix) = replacement.strip_prefix("${1}") {
                if let Some(group) = found.get(1) {
                    output.push_str(group.as_str());
                }
                output.push_str(suffix);
            } else {
                output.push_str(replacement);
            }
            start = matched.end;
        }
        output.push_str(&text[start..]);
        output
    }

    pub(super) fn split<'r, 't>(
        &'r self,
        text: &'t str,
    ) -> impl Iterator<Item = &'t str> + use<'r, 't> {
        let mut start = 0;
        let mut matches = self.matches(text);
        std::iter::from_fn(move || {
            if start > text.len() {
                return None;
            }
            let begin = start;
            if let Some(found) = matches.next() {
                start = found.end();
                Some(&text[begin..found.start()])
            } else {
                start = text.len() + 1;
                Some(&text[begin..])
            }
        })
    }
}

macro_rules! regex {
    ($name:ident, $pattern:expr) => {
        static $name: Regex = super::regex::compiled::$name;
    };
}
pub(super) use regex;
