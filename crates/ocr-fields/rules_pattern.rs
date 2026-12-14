/// Python's regex word class includes letters, numbers and underscore. Rust's
/// Unicode word class also includes marks, join controls and other connectors.
pub fn python_pattern(pattern: &str) -> String {
    const WORD: &str = r"[\p{L}\p{N}_]";
    let insensitive = pattern.starts_with("(?i)");
    let pattern = pattern.strip_prefix("(?i)").unwrap_or(pattern);
    let ranges;
    let pattern = if insensitive {
        // Python folds dotted and dotless I together with ASCII I.
        ranges = pattern.replace("a-z", "a-zİı").replace("A-Z", "A-Zİı");
        &ranges
    } else {
        pattern
    };
    let mut output = String::with_capacity(pattern.len());
    if insensitive {
        output.push_str("(?i)");
    }
    let mut chars = pattern.chars();
    let mut class_depth = 0;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next().expect("complete regex escape") {
                'w' => output.push_str(WORD),
                'W' => output.push_str(r"[^\p{L}\p{N}_]"),
                's' => output.push_str(r"[\s\x1c-\x1f]"),
                'S' => output.push_str(r"[^\s\x1c-\x1f]"),
                escaped => {
                    output.push('\\');
                    output.push(escaped);
                }
            },
            '[' => {
                class_depth += 1;
                output.push(ch);
            }
            ']' => {
                class_depth -= 1;
                output.push(ch);
            }
            '$' if class_depth == 0 => output.push_str(r"(?=\n?\z)"),
            'i' | 'I' | 'İ' | 'ı' if insensitive => {
                if class_depth == 0 {
                    output.push('[');
                }
                output.push_str("iİı");
                if class_depth == 0 {
                    output.push(']');
                }
            }
            _ => output.push(ch),
        }
    }
    output
}
