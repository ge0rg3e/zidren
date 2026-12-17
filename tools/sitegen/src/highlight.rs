// Small dependency-free Rust syntax highlighter for the documentation generator.
// It preserves the exact source while wrapping tokens in GitHub-dark colors.

pub fn escape_code(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '{' => out.push_str("&#123;"),
            '}' => out.push_str("&#125;"),
            _ => out.push(c),
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Zidren,
    Rust,
    Css,
    Sql,
    Shell,
    PowerShell,
    Toml,
    Json,
    Text,
}

impl Lang {
    fn parse(lang: &str) -> Self {
        match lang.to_ascii_lowercase().as_str() {
            "zidren" => Lang::Zidren,
            "rust" | "rs" => Lang::Rust,
            "css" => Lang::Css,
            "sql" => Lang::Sql,
            "sh" | "shellscript" | "bash" => Lang::Shell,
            "powershell" | "ps" | "ps1" => Lang::PowerShell,
            "toml" => Lang::Toml,
            "json" => Lang::Json,
            _ => Lang::Text,
        }
    }

    fn line_comment(self) -> Option<&'static str> {
        match self {
            Lang::Zidren | Lang::Rust => Some("//"),
            Lang::Sql => Some("--"),
            Lang::Shell | Lang::PowerShell | Lang::Toml => Some("#"),
            _ => None,
        }
    }

    fn block_comment(self) -> Option<(&'static str, &'static str)> {
        match self {
            Lang::Rust | Lang::Css | Lang::Sql => Some(("/*", "*/")),
            _ => None,
        }
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Lang::Zidren => &[
                "if", "else", "each", "as", "let", "mut", "fn", "derived", "prop", "true",
                "false", "await", "for", "in", "bind", "key", "slot", "style", "script",
                "return", "null", "and", "or", "not",
            ],
            Lang::Rust => &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
                "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static",
                "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
                "Option", "Some", "None", "Result", "Ok", "Err", "String", "Vec", "bool",
            ],
            Lang::Css => &["important", "from", "to", "and", "not", "only", "screen", "print"],
            Lang::Sql => &[
                "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE",
                "CREATE", "TABLE", "ALTER", "DROP", "INDEX", "JOIN", "LEFT", "RIGHT", "INNER",
                "OUTER", "ON", "GROUP", "BY", "ORDER", "LIMIT", "OFFSET", "AS", "AND", "OR",
                "NOT", "NULL", "PRIMARY", "KEY", "UNIQUE", "DEFAULT", "REFERENCES", "CASCADE",
                "select", "from", "where", "insert", "into", "values", "update", "set", "delete",
                "create", "table", "alter", "drop", "index", "join", "on", "order", "by", "limit",
                "as", "and", "or", "not", "null",
            ],
            Lang::Shell | Lang::PowerShell => &[
                "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case",
                "esac", "function", "export", "local", "echo", "cd", "set", "param", "return",
                "foreach", "try", "catch", "finally", "throw",
            ],
            Lang::Toml => &["true", "false"],
            Lang::Json => &["true", "false", "null"],
            Lang::Text => &[],
        }
    }
}

struct Token {
    text: String,
    color: Option<&'static str>,
}

const KEYWORD: &str = "#F97583";
const STRING: &str = "#9ECBFF";
const COMMENT: &str = "#6A737D";
const NUMBER: &str = "#79B8FF";
const TAG: &str = "#85E89D";
const PLAIN: &str = "#E1E4E8";
const FUNCTION: &str = "#B392F0";

fn slice_starts(chars: &[char], i: usize, pattern: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    i + p.len() <= chars.len() && chars[i..i + p.len()] == p[..]
}

fn lex(code: &str, lang: Lang) -> Vec<Token> {
    let chars: Vec<char> = code.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let keywords = lang.keywords();

    while i < chars.len() {
        let c = chars[i];

        if let Some(marker) = lang.line_comment() {
            if slice_starts(&chars, i, marker) {
                let start = i;
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                tokens.push(Token {
                    text: chars[start..i].iter().collect(),
                    color: Some(COMMENT),
                });
                continue;
            }
        }

        if lang == Lang::Zidren && slice_starts(&chars, i, "<!--") {
            let start = i;
            i += 4;
            while i < chars.len() && !slice_starts(&chars, i, "-->") {
                i += 1;
            }
            if i < chars.len() {
                i += 3;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                color: Some(COMMENT),
            });
            continue;
        }
        if let Some((open, close)) = lang.block_comment() {
            if slice_starts(&chars, i, open) {
                let start = i;
                i += open.chars().count();
                while i < chars.len() && !slice_starts(&chars, i, close) {
                    i += 1;
                }
                if i < chars.len() {
                    i += close.chars().count();
                }
                tokens.push(Token {
                    text: chars[start..i].iter().collect(),
                    color: Some(COMMENT),
                });
                continue;
            }
        }

        let quote = match lang {
            Lang::Text => false,
            Lang::Json => c == '"',
            Lang::Rust => {
                c == '"'
                    || (c == '\'' && {
                        let mut closing = None;
                        for k in 1..=5 {
                            if i + k < chars.len() {
                                if chars[i + k] == '\'' && chars[i + k - 1] != '\\' {
                                    closing = Some(k);
                                    break;
                                }
                                if chars[i + k] == '\n' {
                                    break;
                                }
                            }
                        }
                        closing.is_some()
                    })
            }
            _ => c == '"' || c == '\'' || (c == '`' && matches!(lang, Lang::Shell | Lang::PowerShell)),
        };
        if quote {
            let start = i;
            let q = c;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == q {
                    i += 1;
                    break;
                }
                if chars[i] == '\n' && matches!(lang, Lang::Rust | Lang::Json | Lang::Css | Lang::Sql) {
                    break;
                }
                i += 1;
            }
            let end = i.min(chars.len());
            tokens.push(Token {
                text: chars[start..end].iter().collect(),
                color: Some(STRING),
            });
            i = end;
            continue;
        }

        if c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_hexdigit() || ".xX_".contains(chars[i])) {
                i += 1;
            }
            tokens.push(Token {
                text: chars[start..i].iter().collect(),
                color: Some(NUMBER),
            });
            continue;
        }

        if c.is_ascii_alphabetic() || c == '_' || (c == '-' && matches!(lang, Lang::Css | Lang::Zidren)) {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-')
            {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let after_is_paren = i < chars.len() && chars[i] == '(';
            let is_tag = matches!(lang, Lang::Zidren)
                && (start >= 1 && chars[start - 1] == '<'
                    || start >= 2 && chars[start - 2] == '<' && chars[start - 1] == '/');
            let color = if is_tag {
                Some(TAG)
            } else if keywords.iter().any(|k| *k == word) {
                Some(KEYWORD)
            } else if after_is_paren {
                Some(FUNCTION)
            } else {
                None
            };
            tokens.push(Token { text: word, color });
            continue;
        }

        let color = match lang {
            Lang::Zidren if !c.is_whitespace() => Some(PLAIN),
            Lang::Css if !c.is_whitespace() => Some(PLAIN),
            _ => None,
        };
        tokens.push(Token {
            text: c.to_string(),
            color,
        });
        i += 1;
    }
    tokens
}

pub fn highlight(code: &str, lang: &str) -> String {
    let parsed = Lang::parse(lang);
    if parsed == Lang::Text {
        return escape_code(code);
    }
    let mut out = String::with_capacity(code.len() * 2);
    for token in lex(code, parsed) {
        let escaped = escape_code(&token.text);
        if let Some(color) = token.color {
            out.push_str("<span style=\"color:");
            out.push_str(color);
            out.push_str("\">");
            out.push_str(&escaped);
            out.push_str("</span>");
        } else {
            out.push_str(&escaped);
        }
    }
    out
}
