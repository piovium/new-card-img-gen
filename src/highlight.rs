#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightKind {
    Normal,
    Comment,
    String,
    Keyword,
    Constant,
    NumberOrFunc,
}

impl HighlightKind {
    pub fn hex_color(self) -> &'static str {
        match self {
            HighlightKind::Normal => "#c9d1d9",
            HighlightKind::Comment => "#8b949e",
            HighlightKind::String => "#a5d6ff",
            HighlightKind::Keyword => "#ff7b72",
            HighlightKind::Constant => "#d2a8ff",
            HighlightKind::NumberOrFunc => "#79c0ff",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HighlightSpan {
    pub text: String,
    pub kind: HighlightKind,
}

const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "break", "case", "catch", "class", "const", "continue",
    "debugger", "declare", "default", "define", "delete", "do", "else", "enum", "export",
    "extends", "finally", "for", "from", "function", "get", "if", "implements", "import", "in",
    "instanceof", "interface", "is", "keyof", "let", "module", "namespace", "new", "of",
    "override", "package", "private", "protected", "public", "readonly", "return", "satisfies",
    "set", "static", "super", "switch", "this", "throw", "try", "type", "typeof", "var", "void",
    "while", "with", "yield",
];

const CONSTANTS: &[&str] = &[
    "true", "false", "null", "undefined", "NaN", "Infinity", "Array", "Boolean", "Date",
    "Error", "Function", "Map", "Math", "Number", "Object", "Promise", "RegExp", "Set",
    "String", "Symbol", "console", "any", "boolean", "never", "number", "object", "string",
    "symbol", "unknown",
];

pub fn highlight_typescript(code: &str) -> Vec<HighlightSpan> {
    let mut spans = Vec::new();
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    let push_span = |spans: &mut Vec<HighlightSpan>, text: &str, kind: HighlightKind| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = spans.last_mut()
            && last.kind == kind {
                last.text.push_str(text);
                return;
            }
        spans.push(HighlightSpan {
            text: text.to_string(),
            kind,
        });
    };

    while i < len {
        // Line comment
        if i + 1 < len && &bytes[i..i + 2] == b"//" {
            let start = i;
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            push_span(&mut spans, &code[start..i], HighlightKind::Comment);
            continue;
        }
        // Block comment
        if i + 1 < len && &bytes[i..i + 2] == b"/*" {
            let start = i;
            i += 2;
            while i + 1 < len && &bytes[i..i + 2] != b"*/" {
                i += 1;
            }
            i = (i + 2).min(len);
            push_span(&mut spans, &code[start..i], HighlightKind::Comment);
            continue;
        }
        // Strings (single, double, backtick)
        if matches!(bytes[i], b'"' | b'\'' | b'`') {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if bytes[i] == quote {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, &code[start..i], HighlightKind::String);
            continue;
        }
        // Numbers
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_span(&mut spans, &code[start..i], HighlightKind::NumberOrFunc);
            continue;
        }
        // Identifiers / Keywords / Constants / ClassNames / Functions
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' || bytes[i] == b'$' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
            }
            let word = &code[start..i];
            // Peek ahead for `(`
            let mut j = i;
            while j < len && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            let followed_by_paren = j < len && bytes[j] == b'(';
            let is_pascal = word.chars().next().is_some_and(|c| c.is_ascii_uppercase());

            let kind = if KEYWORDS.contains(&word) {
                HighlightKind::Keyword
            } else if CONSTANTS.contains(&word) {
                HighlightKind::Constant
            } else if followed_by_paren || is_pascal {
                HighlightKind::NumberOrFunc
            } else {
                HighlightKind::Normal
            };
            push_span(&mut spans, word, kind);
            continue;
        }
        // Other single UTF-8 char
        let ch_len = code[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        push_span(&mut spans, &code[i..i + ch_len], HighlightKind::Normal);
        i += ch_len;
    }

    spans
}
