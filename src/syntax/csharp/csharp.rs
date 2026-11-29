use serde::Deserialize;

#[derive(Deserialize)]
pub struct CSharpSyntax {
    pub extensions: Vec<String>,
    pub keywords: Vec<String>,
    pub types: Vec<String>,
    pub booleans: Vec<String>,
    pub preprocessor: Vec<String>,
    pub operators: Vec<String>,
    pub line_comment: String,
    pub block_comment: BlockComment,
}

#[derive(Deserialize)]
pub struct BlockComment {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone)]
pub enum Token {
    Keyword(String),
    Type(String),
    Boolean(String),
    Preprocessor(String),
    Operator(String),
    Comment(String),
    String(String),
    Text(String),
}

impl CSharpSyntax {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let data = include_str!("csharp.json");
        let syntax: CSharpSyntax = serde_json::from_str(data)?;

        Ok(syntax)
    }

    pub fn tokenize(&self, line: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            // Preprocessor directive
            if chars[i] == '#' {
                let start = i;
                i += 1;

                while i < chars.len()
                    && (chars[i].is_alphabetic() || chars[i] == '_')
                {
                    i += 1;
                }

                let text: String = chars[start..i].iter().collect();

                if self.preprocessor.contains(&text) {
                    tokens.push(Token::Preprocessor(text));
                } else {
                    tokens.push(Token::Text(text));
                }

                continue;
            }

            // Line comment
            if line[i..].starts_with(&self.line_comment) {
                let text: String = chars[i..].iter().collect();
                tokens.push(Token::Comment(text));
                break;
            }

            // Block comment
            if line[i..].starts_with(&self.block_comment.start) {
                let mut end = i + self.block_comment.start.len();

                while end < chars.len() {
                    if line[end..].starts_with(&self.block_comment.end) {
                        end += self.block_comment.end.len();
                        break;
                    }

                    end += 1;
                }

                let text: String = chars[i..end].iter().collect();
                tokens.push(Token::Comment(text));
                i = end;

                continue;
            }

            // Strings and character literals
            if chars[i] == '"' || chars[i] == '\'' {
                let quote = chars[i];
                let start = i;

                i += 1;

                while i < chars.len() {
                    if chars[i] == '\\' {
                        i += 2;
                        continue;
                    }

                    if chars[i] == quote {
                        i += 1;
                        break;
                    }

                    i += 1;
                }

                let text: String = chars[start..i].iter().collect();
                tokens.push(Token::String(text));

                continue;
            }

            // Whitespace
            if chars[i].is_whitespace() {
                let start = i;

                while i < chars.len() && chars[i].is_whitespace() {
                    i += 1;
                }

                let text: String = chars[start..i].iter().collect();
                tokens.push(Token::Text(text));

                continue;
            }

            // Identifier / word
            if chars[i].is_alphabetic() || chars[i] == '_' {
                let start = i;

                i += 1;

                while i < chars.len()
                    && (chars[i].is_alphanumeric() || chars[i] == '_')
                {
                    i += 1;
                }

                let text: String = chars[start..i].iter().collect();

                if self.keywords.contains(&text) {
                    tokens.push(Token::Keyword(text));
                } else if self.types.contains(&text) {
                    tokens.push(Token::Type(text));
                } else if self.booleans.contains(&text) {
                    tokens.push(Token::Boolean(text));
                } else {
                    tokens.push(Token::Text(text));
                }

                continue;
            }

            // Operators
            let mut found_operator = false;

            for operator in &self.operators {
                if line[i..].starts_with(operator) {
                    tokens.push(Token::Operator(operator.clone()));
                    i += operator.chars().count();
                    found_operator = true;
                    break;
                }
            }

            if found_operator {
                continue;
            }

            // Everything else
            tokens.push(Token::Text(chars[i].to_string()));
            i += 1;
        }

        tokens
    }
}