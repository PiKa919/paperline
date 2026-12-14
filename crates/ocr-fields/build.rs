use fancy_regex::{Assertion, Expr, LookAround};
use regex_syntax::hir::{Class, HirKind};
use std::{collections::HashMap, env, fmt::Write, fs, path::Path};
use syn::{parse::Parser, punctuated::Punctuated, Expr as RustExpr, Item, Lit, Token};

mod rules_pattern;
include!("rules_types.rs");

type Ranges = Vec<(u32, u32)>;
type First = [bool; 129]; // ASCII followed by a conservative non-ASCII bucket.

// The compiler emits these instructions as Rust data.
#[allow(dead_code)]
mod program {
    include!("rules_program.rs");
}
use program::Op;

impl Op {
    // The on-disk form is three little-endian words independent of Rust layout.
    fn encode(self) -> [u16; 3] {
        match self {
            Self::Stop => [0, 0, 0],
            Self::Char(class, next) => [1, class, next],
            Self::Literal(index, next) => [2, index, next],
            Self::Run(index, next) => [3, index, next],
            Self::Split(first, second) => [4, first, second],
            Self::Dispatch(index) => [5, index, 0],
            Self::Save(slot, next) => [6, slot, next],
            Self::Start(next) => [7, next, 0],
            Self::End(next) => [8, next, 0],
            Self::Boundary(positive, next) => [9, u16::from(positive), next],
            Self::Look(index, next) => [10, index, next],
        }
    }
}

#[derive(Default)]
struct Compiler {
    classes: Vec<Ranges>,
    literals: Vec<String>,
    dispatch: Vec<[u16; 129]>,
    ops: Vec<Op>,
    interned_ops: HashMap<Op, u16>,
    looks: Vec<(u16, u16, bool)>,
    runs: Vec<Vec<u16>>,
}

fn intern<T: PartialEq>(table: &mut Vec<T>, value: T) -> u16 {
    if let Some(index) = table.iter().position(|item| *item == value) {
        return index.try_into().unwrap();
    }
    let index = table.len().try_into().unwrap();
    table.push(value);
    index
}

fn ranges(pattern: &str, casei: bool) -> Ranges {
    let hir = regex_syntax::ParserBuilder::new()
        .case_insensitive(casei)
        .build()
        .parse(pattern)
        .unwrap_or_else(|error| panic!("{pattern}: {error}"));
    match hir.kind() {
        HirKind::Class(Class::Unicode(class)) => class
            .iter()
            .map(|r| (r.start() as u32, r.end() as u32))
            .collect(),
        HirKind::Literal(value) => {
            let ch = std::str::from_utf8(&value.0)
                .unwrap()
                .chars()
                .next()
                .unwrap() as u32;
            vec![(ch, ch)]
        }
        other => panic!("expected a Unicode character class: {other:?}"),
    }
}

fn buckets(ranges: &Ranges) -> First {
    let mut mask = [false; 129];
    for &(lo, hi) in ranges {
        mask[lo.min(128) as usize..=hi.min(128) as usize].fill(true);
    }
    mask
}

fn width(expr: &Expr) -> Option<usize> {
    match expr {
        Expr::Empty | Expr::Assertion(_) | Expr::LookAround(..) => Some(0),
        Expr::Any { .. } | Expr::Delegate { size: 1, .. } => Some(1),
        Expr::Literal { val, .. } => Some(val.chars().count()),
        Expr::Group(child) => width(child),
        Expr::Concat(items) => items
            .iter()
            .try_fold(0, |sum, item| Some(sum + width(item)?)),
        Expr::Alt(items) => {
            let first = width(items.first()?)?;
            items
                .iter()
                .all(|item| width(item) == Some(first))
                .then_some(first)
        }
        Expr::Repeat { child, lo, hi, .. } if lo == hi => Some(width(child)? * lo),
        _ => None,
    }
}

fn number_groups(expr: &Expr, indexes: &mut HashMap<*const Expr, u16>) {
    match expr {
        Expr::Group(child) => {
            let index = 2 * (1 + indexes.len());
            indexes.insert(expr, index.try_into().unwrap());
            number_groups(child, indexes);
        }
        Expr::Concat(items) | Expr::Alt(items) => {
            for item in items {
                number_groups(item, indexes);
            }
        }
        Expr::LookAround(child, _) | Expr::Repeat { child, .. } => number_groups(child, indexes),
        _ => {}
    }
}

fn first(expr: &Expr) -> (First, bool) {
    let (ranges, nullable) = match expr {
        Expr::Literal { val, casei } => {
            let ch = fancy_regex::escape(&val.chars().next().unwrap().to_string()).into_owned();
            (ranges(&ch, *casei), false)
        }
        Expr::Any { newline } => (ranges(if *newline { "(?s:.)" } else { "." }, false), false),
        Expr::Delegate {
            inner,
            casei,
            size: 1,
        } => (ranges(inner, *casei), false),
        Expr::Group(child) => return first(child),
        Expr::Repeat { child, lo, .. } => {
            let (mask, nullable) = first(child);
            return (mask, *lo == 0 || nullable);
        }
        Expr::Concat(items) | Expr::Alt(items) => {
            let concat = matches!(expr, Expr::Concat(_));
            let mut mask = [false; 129];
            let mut nullable = concat;
            for item in items {
                let (child_mask, child_empty) = first(item);
                for (bucket, active) in mask.iter_mut().zip(child_mask) {
                    *bucket |= active;
                }
                nullable = if concat {
                    nullable && child_empty
                } else {
                    nullable || child_empty
                };
                if concat && !nullable {
                    break;
                }
            }
            return (mask, nullable);
        }
        Expr::Empty | Expr::Assertion(_) | Expr::LookAround(..) => return ([false; 129], true),
        other => panic!("unsupported expression: {other:?}"),
    };
    (buckets(&ranges), nullable)
}

fn ascii_mask(flags: First) -> u128 {
    flags[..128]
        .iter()
        .enumerate()
        .fold(0, |mask, (i, &yes)| mask | (u128::from(yes) << i))
}

fn anchored(expr: &Expr) -> bool {
    match expr {
        Expr::Assertion(Assertion::StartText) => true,
        Expr::Concat(parts) => parts.first().is_some_and(anchored),
        Expr::Alt(parts) => parts.iter().all(anchored),
        Expr::Group(child) => anchored(child),
        _ => false,
    }
}

impl Compiler {
    fn emit(&mut self, op: Op) -> u16 {
        *self.interned_ops.entry(op).or_insert_with(|| {
            let index = self.ops.len().try_into().unwrap();
            self.ops.push(op);
            index
        })
    }

    fn insensitive_run(&mut self, value: &str, next: u16) -> u16 {
        let classes: Vec<_> = value
            .chars()
            .map(|ch| {
                intern(
                    &mut self.classes,
                    ranges(&fancy_regex::escape(&ch.to_string()), true),
                )
            })
            .collect();
        if let [class] = classes.as_slice() {
            return self.emit(Op::Char(*class, next));
        }
        let run = intern(&mut self.runs, classes);
        self.emit(Op::Run(run, next))
    }

    fn class(&mut self, class: Ranges, next: u16) -> u16 {
        let index = intern(&mut self.classes, class);
        self.emit(Op::Char(index, next))
    }

    fn compile(&mut self, expr: &Expr, next: u16, groups: &HashMap<*const Expr, u16>) -> u16 {
        match expr {
            Expr::Empty => next,
            Expr::Any { newline } => {
                self.class(ranges(if *newline { "(?s:.)" } else { "." }, false), next)
            }
            Expr::Literal { val, casei: false } => {
                let index = intern(&mut self.literals, val.clone());
                self.emit(Op::Literal(index, next))
            }
            Expr::Literal { val, casei: true } => self.insensitive_run(val, next),
            Expr::Delegate {
                inner,
                size: 1,
                casei,
            } => self.class(ranges(inner, *casei), next),
            Expr::Assertion(Assertion::StartText) => self.emit(Op::Start(next)),
            Expr::Assertion(Assertion::EndText) => self.emit(Op::End(next)),
            Expr::Assertion(Assertion::WordBoundary) => self.emit(Op::Boundary(true, next)),
            Expr::Assertion(Assertion::NotWordBoundary) => self.emit(Op::Boundary(false, next)),
            Expr::Concat(items) => {
                let mut end = next;
                let mut before = items.len();
                while before > 0 {
                    let last = before;
                    if let Expr::Literal { casei, .. } = &items[last - 1] {
                        while before > 0
                            && matches!(&items[before - 1],
                            Expr::Literal { casei: other, .. } if casei == other)
                        {
                            before -= 1;
                        }
                        let value = items[before..last]
                            .iter()
                            .map(|item| match item {
                                Expr::Literal { val, .. } => val.as_str(),
                                _ => unreachable!(),
                            })
                            .collect::<String>();
                        if *casei {
                            end = self.insensitive_run(&value, end);
                        } else {
                            let index = intern(&mut self.literals, value);
                            end = self.emit(Op::Literal(index, end));
                        }
                    } else {
                        before -= 1;
                        end = self.compile(&items[before], end, groups);
                    }
                }
                end
            }
            Expr::Alt(items) => {
                let entries: Vec<_> = items
                    .iter()
                    .map(|item| self.compile(item, next, groups))
                    .collect();
                if entries.len() < 7 {
                    return self.join_branches(&entries, &mut HashMap::new());
                }
                let masks: Vec<_> = items.iter().map(first).collect();
                let mut pairs = HashMap::new();
                let routes = std::array::from_fn(|bucket| {
                    let viable: Vec<_> = entries
                        .iter()
                        .zip(&masks)
                        .filter_map(|(&entry, (mask, empty))| {
                            (*empty || mask[bucket]).then_some(entry)
                        })
                        .collect();
                    self.join_branches(&viable, &mut pairs)
                });
                let routes = intern(&mut self.dispatch, routes);
                self.emit(Op::Dispatch(routes))
            }
            Expr::Group(child) => {
                let index = groups[&(expr as *const Expr)];
                let finish = self.emit(Op::Save(index + 1, next));
                let entry = self.compile(child, finish, groups);
                self.emit(Op::Save(index, entry))
            }
            Expr::LookAround(child, kind) => {
                let behind = matches!(kind, LookAround::LookBehind | LookAround::LookBehindNeg);
                let positive = matches!(kind, LookAround::LookAhead | LookAround::LookBehind);
                let width = if behind {
                    width(child)
                        .expect("lookbehind must be fixed width")
                        .try_into()
                        .unwrap()
                } else {
                    u16::MAX
                };
                let mut captures = HashMap::new();
                number_groups(child, &mut captures);
                assert!(
                    captures.is_empty(),
                    "captures inside assertions are unsupported"
                );
                let start = self.compile(child, 0, groups);
                let look = intern(&mut self.looks, (start, width, positive));
                self.emit(Op::Look(look, next))
            }
            Expr::Repeat {
                child,
                lo,
                hi,
                greedy,
            } => {
                let branch = |take, skip| {
                    if *greedy {
                        Op::Split(take, skip)
                    } else {
                        Op::Split(skip, take)
                    }
                };
                let mut end = next;
                if *hi == usize::MAX {
                    assert!(!first(child).1, "unbounded repeat must advance");
                    end = self.ops.len().try_into().unwrap();
                    self.ops.push(Op::Stop);
                    let start = self.compile(child, end, groups);
                    self.ops[usize::from(end)] = branch(start, next);
                } else {
                    for _ in *lo..*hi {
                        let take = self.compile(child, end, groups);
                        end = self.emit(branch(take, next));
                    }
                }
                for _ in 0..*lo {
                    end = self.compile(child, end, groups);
                }
                end
            }
            other => panic!("unsupported expression: {other:?}"),
        }
    }

    fn join_branches(&mut self, entries: &[u16], pairs: &mut HashMap<(u16, u16), u16>) -> u16 {
        let Some((&last, preceding)) = entries.split_last() else {
            return u16::MAX;
        };
        preceding.iter().rev().fold(last, |fallback, &entry| {
            *pairs
                .entry((entry, fallback))
                .or_insert_with(|| self.emit(Op::Split(entry, fallback)))
        })
    }

    fn pattern(&mut self, source: &str) -> String {
        let pattern = rules_pattern::python_pattern(source);
        let tree = Expr::parse_tree(&pattern).unwrap_or_else(|error| panic!("{source}: {error}"));
        let mut groups = HashMap::new();
        number_groups(&tree.expr, &mut groups);
        assert!(groups.len() < 16, "capture slot limit exceeded");
        let start = self.compile(&tree.expr, 0, &groups);
        let (flags, empty) = first(&tree.expr);
        format!(
            "Regex {{ start: {start}, ascii: {}, non_ascii: {}, nullable: {empty}, anchored: {} }}",
            ascii_mask(flags),
            flags[128],
            anchored(&tree.expr)
        )
    }

    fn tables(&self, word: u16, output: &mut String, out: &Path) {
        writeln!(output, "pub(super) const WORD: u16 = {word};").unwrap();
        writeln!(
            output,
            "pub(super) static LITERALS: &[&str] = &{:?};",
            self.literals
        )
        .unwrap();
        writeln!(
            output,
            "pub(super) static LOOKS: &[(u16, u16, bool)] = &{:?};",
            self.looks
        )
        .unwrap();

        let mut bytes = Vec::new();
        let mut word = |value: u16| bytes.extend(value.to_le_bytes());
        word(self.ops.len().try_into().unwrap());
        for op in &self.ops {
            op.encode().into_iter().for_each(&mut word);
        }
        word(self.dispatch.len().try_into().unwrap());
        for &route in self.dispatch.iter().flatten() {
            word(route);
        }
        word(self.runs.len().try_into().unwrap());
        for run in &self.runs {
            word(run.len().try_into().unwrap());
            run.iter().copied().for_each(&mut word);
        }
        bytes.extend(u16::try_from(self.classes.len()).unwrap().to_le_bytes());
        let mut unicode_ranges = Vec::new();
        for class in &self.classes {
            let flags = buckets(class);
            bytes.extend(ascii_mask(flags).to_le_bytes());
            let ranges: Vec<_> = class
                .iter()
                .filter_map(|&(lo, hi)| (hi >= 128).then_some((lo.max(128), hi)))
                .collect();
            let index = intern(&mut unicode_ranges, ranges);
            bytes.extend(index.to_le_bytes());
        }
        bytes.extend(u16::try_from(unicode_ranges.len()).unwrap().to_le_bytes());
        for ranges in unicode_ranges {
            bytes.extend(u16::try_from(ranges.len()).unwrap().to_le_bytes());
            for (lo, hi) in ranges {
                bytes.extend(lo.to_le_bytes());
                bytes.extend(hi.to_le_bytes());
            }
        }
        writeln!(
            output,
            "pub(super) const PROGRAM_LEN: usize = {};",
            bytes.len()
        )
        .unwrap();
        let compressed = miniz_oxide::deflate::compress_to_vec(&bytes, 9);
        fs::write(out.join("rules_regex.bin"), compressed).unwrap();
    }
}

fn rust_string(expr: &RustExpr) -> String {
    match expr {
        RustExpr::Lit(expr) => match &expr.lit {
            Lit::Str(text) => text.value(),
            _ => panic!("rule pattern must be a string literal"),
        },
        RustExpr::Macro(expr) if expr.mac.path.is_ident("concat") => {
            let parse = Punctuated::<RustExpr, Token![,]>::parse_terminated;
            parse
                .parse2(expr.mac.tokens.clone())
                .unwrap()
                .iter()
                .map(rust_string)
                .collect()
        }
        _ => panic!("rule pattern must be a string literal or concat!"),
    }
}

fn main() {
    println!("cargo:rerun-if-changed=rules_pattern.rs");
    println!("cargo:rerun-if-changed=rules_types.rs");
    println!("cargo:rerun-if-changed=rules_program.rs");
    let mut compiler = Compiler::default();
    compiler.emit(Op::Stop);
    let word = intern(&mut compiler.classes, ranges(r"[\p{L}\p{N}_]", false));
    let mut output = String::from("use super::Regex;\n");
    for file in ["address", "dates", "holder", "issuer", "receipt"] {
        let source = format!("src/rules/{file}.rs");
        println!("cargo:rerun-if-changed={source}");
        let parsed = syn::parse_file(&fs::read_to_string(source).unwrap()).unwrap();
        for item in parsed.items {
            if let Item::Macro(item) = item {
                if !item.mac.path.is_ident("regex") {
                    continue;
                }
                let parse = Punctuated::<RustExpr, Token![,]>::parse_terminated;
                let args = parse.parse2(item.mac.tokens).unwrap();
                let RustExpr::Path(name) = &args[0] else {
                    panic!("expected a regex name")
                };
                let name = name.path.get_ident().unwrap();
                let regex = compiler.pattern(&rust_string(&args[1]));
                writeln!(
                    output,
                    "pub(in crate::rules) const {name}: Regex = {regex};"
                )
                .unwrap();
            }
        }
    }
    writeln!(
        output,
        "pub(in crate::rules) static TYPE_PATTERNS: &[(&str, Regex); {}] = &[",
        TYPE_WORDS.len()
    )
    .unwrap();
    for (kind, source) in TYPE_WORDS {
        let regex = compiler.pattern(source);
        writeln!(output, "({kind:?}, {regex}),").unwrap();
    }
    writeln!(output, "];").unwrap();
    let out = env::var_os("OUT_DIR").unwrap();
    let out = Path::new(&out);
    compiler.tables(word, &mut output, out);
    fs::write(out.join("rules_regex.rs"), output).unwrap();
}
