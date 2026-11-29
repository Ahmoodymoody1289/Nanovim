use serde::Deserialize;

#[derive(Deserialize)]
pub struct RustSyntax {
    pub extensions: Vec<String>,
    pub keywords: Vec<String>,
    pub types: Vec<String>,
    pub booleans: Vec<String>,
    pub operators: Vec<String>,
    pub line_comment: String,
    pub block_comment: BlockComment,
}

#[derive(Deserialize)]
pub struct BlockComment {
    pub start: String,
    pub end: String,
}

#[derive(Debug)]
pub enum Token {
    Keyword(String),
    Type(String),
    Boolean(String),
    Operator(String),
    Comment(String),
    String(String),
    Text(String),
    Macro(String),
}

impl RustSyntax {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let data = include_str!("rust.json");

        let syntax: RustSyntax = serde_json::from_str(data)?;

        Ok(syntax)
    }

    fn match_operator(&self, chars: &[char], start: usize) -> Option<String> {
        let remaining: String = chars[start..].iter().collect();

        self.operators
            .iter()
            .filter(|operator| remaining.starts_with(operator.as_str()))
            .max_by_key(|operator| operator.len())
            .cloned()
    }

    pub fn tokenize(&self, line: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = line.chars().collect();

        let mut current = String::new();
        let mut i = 0;

        while i < chars.len() {
            let remaining: String = chars[i..].iter().collect();

            // Line comment
            if remaining.starts_with(&self.line_comment) {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                let comment: String = chars[i..].iter().collect();
                tokens.push(Token::Comment(comment));

                break;
            }

            // Block comment
            if remaining.starts_with(&self.block_comment.start) {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                if let Some(end_position) = remaining.find(&self.block_comment.end) {
                    let end_length = self.block_comment.end.chars().count();
                    let comment_end = end_position + end_length;

                    let comment: String =
                        remaining.chars().take(comment_end).collect();

                    tokens.push(Token::Comment(comment));

                    i += comment_end;
                    continue;
                } else {
                    let comment: String = chars[i..].iter().collect();

                    tokens.push(Token::Comment(comment));

                    break;
                }
            }

            let ch = chars[i];

            // String
            if ch == '"' {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                let mut string = String::new();
                string.push(ch);

                i += 1;

                while i < chars.len() {
                    string.push(chars[i]);

                    // End of string, unless the quote is escaped
                    if chars[i] == '"' && chars[i - 1] != '\\' {
                        i += 1;
                        break;
                    }

                    i += 1;
                }

                tokens.push(Token::String(string));

                continue;
            }

            // Whitespace
            if ch.is_whitespace() {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                tokens.push(Token::Text(ch.to_string()));

                i += 1;
                continue;
            }

            // Macro
            if ch == '!' && !current.is_empty() {
                let macro_name = format!("{}!", current);
                current.clear();

                tokens.push(Token::Macro(macro_name));

                i += 1;
                continue;
            }

            // Operators
            if let Some(operator) = self.match_operator(&chars, i) {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                let length = operator.chars().count();

                tokens.push(Token::Operator(operator));

                i += length;
                continue;
            }

            // Punctuation
            if "(){}[];:,".contains(ch) {
                if !current.is_empty() {
                    self.push_token(&mut tokens, &current);
                    current.clear();
                }

                tokens.push(Token::Text(ch.to_string()));

                i += 1;
                continue;
            }

            // Normal text
            current.push(ch);
            i += 1;
        }

        if !current.is_empty() {
            self.push_token(&mut tokens, &current);
        }

        tokens
    }

    fn push_token(&self, tokens: &mut Vec<Token>, text: &str) {
        if self.is_keyword(text) {
            tokens.push(Token::Keyword(text.to_string()));
        } else if self.is_type(text) {
            tokens.push(Token::Type(text.to_string()));
        } else if self.is_boolean(text) {
            tokens.push(Token::Boolean(text.to_string()));
        } else {
            tokens.push(Token::Text(text.to_string()));
        }
    }

    pub fn is_keyword(&self, key: &str) -> bool {
        self.keywords.iter().any(|keyword| keyword == key)
    }

    pub fn is_type(&self, ty: &str) -> bool {
        self.types.iter().any(|type_name| type_name == ty)
    }

    pub fn is_boolean(&self, word: &str) -> bool {
        self.booleans.iter().any(|boolean| boolean == word)
    }

    pub fn is_operator(&self, sign: &str) -> bool {
        self.operators.iter().any(|operator| operator == sign)
    }

    pub fn is_line_comment(&self, text: &str) -> bool {
        text.starts_with(&self.line_comment)
    }

    pub fn is_block_comment(&self, text: &str) -> bool {
        text.starts_with(&self.block_comment.start)
    }
}