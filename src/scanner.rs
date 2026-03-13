use crate::error::{Pos, SourceFile};
use crate::token::{self, Token};

const BOM: char = '\u{FEFF}';

pub struct Scanner<'a> {
    file: &'a mut SourceFile,
    src: &'a [u8],
    ch: char,
    offset: usize,
    read_offset: usize,
    insert_semi: bool,
    pub errors: Vec<ScanError>,
}

#[derive(Debug, Clone)]
pub struct ScanError {
    pub pos: Pos,
    pub msg: String,
}

impl<'a> Scanner<'a> {
    pub fn new(file: &'a mut SourceFile, src: &'a [u8]) -> Self {
        let mut s = Scanner {
            file,
            src,
            ch: ' ',
            offset: 0,
            read_offset: 0,
            insert_semi: false,
            errors: Vec::new(),
        };
        s.next();
        if s.ch == BOM {
            s.next();
        }
        s
    }

    fn error(&mut self, offset: usize, msg: String) {
        let pos = Pos(self.file.base + offset);
        self.errors.push(ScanError { pos, msg });
    }

    fn next(&mut self) {
        if self.read_offset < self.src.len() {
            self.offset = self.read_offset;
            if self.ch == '\n' {
                self.file.add_line(self.offset);
            }
            let (ch, size) = decode_utf8(&self.src[self.read_offset..]);
            if ch == '\0' {
                self.error(self.offset, "illegal character NUL".into());
            }
            self.read_offset += size;
            self.ch = ch;
        } else {
            self.offset = self.src.len();
            if self.ch == '\n' {
                self.file.add_line(self.offset);
            }
            self.ch = '\0'; // EOF sentinel
        }
    }

    fn peek(&self) -> u8 {
        if self.read_offset < self.src.len() {
            self.src[self.read_offset]
        } else {
            0
        }
    }

    pub fn scan(&mut self) -> (Token, String, Pos) {
        self.skip_whitespace();
        let pos = Pos(self.file.base + self.offset);
        let mut insert_semi = false;
        let (tok, lit);

        if is_letter(self.ch) {
            let literal = self.scan_identifier();
            let keyword = token::lookup_ident(&literal);
            match keyword {
                Token::Ident | Token::Break | Token::Continue | Token::Return |
                Token::Export | Token::True | Token::False | Token::Undefined => {
                    insert_semi = true;
                }
                _ => {}
            }
            self.insert_semi = insert_semi;
            return (keyword, literal, pos);
        }

        if is_decimal(self.ch) || (self.ch == '.' && is_decimal(self.peek() as char)) {
            insert_semi = true;
            let (t, l) = self.scan_number();
            self.insert_semi = insert_semi;
            return (t, l, pos);
        }

        let ch = self.ch;
        self.next(); // always advance

        match ch {
            '\0' => {
                if self.insert_semi {
                    self.insert_semi = false;
                    return (Token::Semicolon, "\n".into(), pos);
                }
                return (Token::EOF, String::new(), pos);
            }
            '\n' => {
                self.insert_semi = false;
                return (Token::Semicolon, "\n".into(), pos);
            }
            '"' => {
                insert_semi = true;
                let s = self.scan_string();
                tok = Token::String;
                lit = s;
            }
            '\'' => {
                insert_semi = true;
                let s = self.scan_rune();
                tok = Token::Char;
                lit = s;
            }
            '`' => {
                insert_semi = true;
                let s = self.scan_raw_string();
                tok = Token::String;
                lit = s;
            }
            ':' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::Define;
                    lit = ":=".into();
                } else {
                    tok = Token::Colon;
                    lit = ":".into();
                }
            }
            '.' => {
                if self.ch == '.' && self.peek() == b'.' {
                    self.next();
                    self.next();
                    tok = Token::Ellipsis;
                    lit = "...".into();
                } else {
                    tok = Token::Period;
                    lit = ".".into();
                }
            }
            ',' => { tok = Token::Comma; lit = ",".into(); }
            '?' => { tok = Token::Question; lit = "?".into(); }
            ';' => { tok = Token::Semicolon; lit = ";".into(); }
            '(' => { tok = Token::LParen; lit = "(".into(); }
            ')' => { insert_semi = true; tok = Token::RParen; lit = ")".into(); }
            '[' => { tok = Token::LBrack; lit = "[".into(); }
            ']' => { insert_semi = true; tok = Token::RBrack; lit = "]".into(); }
            '{' => { tok = Token::LBrace; lit = "{".into(); }
            '}' => { insert_semi = true; tok = Token::RBrace; lit = "}".into(); }
            '+' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::AddAssign;
                    lit = "+=".into();
                } else if self.ch == '+' {
                    self.next();
                    insert_semi = true;
                    tok = Token::Inc;
                    lit = "++".into();
                } else {
                    tok = Token::Add;
                    lit = "+".into();
                }
            }
            '-' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::SubAssign;
                    lit = "-=".into();
                } else if self.ch == '-' {
                    self.next();
                    insert_semi = true;
                    tok = Token::Dec;
                    lit = "--".into();
                } else {
                    tok = Token::Sub;
                    lit = "-".into();
                }
            }
            '*' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::MulAssign;
                    lit = "*=".into();
                } else {
                    tok = Token::Mul;
                    lit = "*".into();
                }
            }
            '/' => {
                if self.ch == '/' {
                    // Line comment
                    if self.insert_semi {
                        self.ch = '/';
                        self.offset = self.offset.wrapping_sub(1); // won't underflow in practice
                        self.read_offset = self.offset + 1;
                        self.insert_semi = false;
                        return (Token::Semicolon, "\n".into(), pos);
                    }
                    self.scan_line_comment();
                    self.insert_semi = false;
                    return self.scan();
                } else if self.ch == '*' {
                    // Block comment
                    if self.insert_semi {
                        self.ch = '/';
                        self.offset = self.offset.wrapping_sub(1);
                        self.read_offset = self.offset + 1;
                        self.insert_semi = false;
                        return (Token::Semicolon, "\n".into(), pos);
                    }
                    self.scan_block_comment();
                    self.insert_semi = false;
                    return self.scan();
                } else if self.ch == '=' {
                    self.next();
                    tok = Token::QuoAssign;
                    lit = "/=".into();
                } else {
                    tok = Token::Quo;
                    lit = "/".into();
                }
            }
            '%' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::RemAssign;
                    lit = "%=".into();
                } else {
                    tok = Token::Rem;
                    lit = "%".into();
                }
            }
            '^' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::XorAssign;
                    lit = "^=".into();
                } else {
                    tok = Token::Xor;
                    lit = "^".into();
                }
            }
            '<' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::LessEq;
                    lit = "<=".into();
                } else if self.ch == '<' {
                    self.next();
                    if self.ch == '=' {
                        self.next();
                        tok = Token::ShlAssign;
                        lit = "<<=".into();
                    } else {
                        tok = Token::Shl;
                        lit = "<<".into();
                    }
                } else {
                    tok = Token::Less;
                    lit = "<".into();
                }
            }
            '>' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::GreaterEq;
                    lit = ">=".into();
                } else if self.ch == '>' {
                    self.next();
                    if self.ch == '=' {
                        self.next();
                        tok = Token::ShrAssign;
                        lit = ">>=".into();
                    } else {
                        tok = Token::Shr;
                        lit = ">>".into();
                    }
                } else {
                    tok = Token::Greater;
                    lit = ">".into();
                }
            }
            '=' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::Equal;
                    lit = "==".into();
                } else {
                    tok = Token::Assign;
                    lit = "=".into();
                }
            }
            '!' => {
                if self.ch == '=' {
                    self.next();
                    tok = Token::NotEqual;
                    lit = "!=".into();
                } else {
                    tok = Token::Not;
                    lit = "!".into();
                }
            }
            '&' => {
                if self.ch == '&' {
                    self.next();
                    tok = Token::LAnd;
                    lit = "&&".into();
                } else if self.ch == '=' {
                    self.next();
                    tok = Token::AndAssign;
                    lit = "&=".into();
                } else if self.ch == '^' {
                    self.next();
                    if self.ch == '=' {
                        self.next();
                        tok = Token::AndNotAssign;
                        lit = "&^=".into();
                    } else {
                        tok = Token::AndNot;
                        lit = "&^".into();
                    }
                } else {
                    tok = Token::And;
                    lit = "&".into();
                }
            }
            '|' => {
                if self.ch == '|' {
                    self.next();
                    tok = Token::LOr;
                    lit = "||".into();
                } else if self.ch == '=' {
                    self.next();
                    tok = Token::OrAssign;
                    lit = "|=".into();
                } else {
                    tok = Token::Or;
                    lit = "|".into();
                }
            }
            _ => {
                if ch != BOM {
                    self.error(self.offset - 1, format!("illegal character {:?}", ch));
                }
                insert_semi = self.insert_semi;
                tok = Token::Illegal;
                lit = ch.to_string();
            }
        }
        self.insert_semi = insert_semi;
        (tok, lit, pos)
    }

    fn skip_whitespace(&mut self) {
        while self.ch == ' ' || self.ch == '\t' || (self.ch == '\n' && !self.insert_semi) || self.ch == '\r' {
            self.next();
        }
    }

    fn scan_identifier(&mut self) -> String {
        let offs = self.offset;
        while is_letter(self.ch) || is_decimal(self.ch) {
            self.next();
        }
        String::from_utf8_lossy(&self.src[offs..self.offset]).to_string()
    }

    fn scan_number(&mut self) -> (Token, String) {
        let offs = self.offset;
        let mut tok = Token::Int;

        if self.ch == '0' {
            self.next();
            match self.ch {
                'x' | 'X' => {
                    self.next();
                    while is_hex(self.ch) || self.ch == '_' {
                        self.next();
                    }
                }
                'o' | 'O' => {
                    self.next();
                    while is_octal(self.ch) || self.ch == '_' {
                        self.next();
                    }
                }
                'b' | 'B' => {
                    self.next();
                    while self.ch == '0' || self.ch == '1' || self.ch == '_' {
                        self.next();
                    }
                }
                '.' | 'e' | 'E' => {
                    tok = Token::Float;
                    if self.ch == '.' {
                        self.next();
                        while is_decimal(self.ch) || self.ch == '_' {
                            self.next();
                        }
                    }
                    if self.ch == 'e' || self.ch == 'E' {
                        self.next();
                        if self.ch == '+' || self.ch == '-' {
                            self.next();
                        }
                        while is_decimal(self.ch) || self.ch == '_' {
                            self.next();
                        }
                    }
                }
                _ => {
                    // Might be octal or just 0
                    while is_decimal(self.ch) || self.ch == '_' {
                        self.next();
                    }
                    if self.ch == '.' || self.ch == 'e' || self.ch == 'E' {
                        tok = Token::Float;
                        if self.ch == '.' {
                            self.next();
                            while is_decimal(self.ch) || self.ch == '_' {
                                self.next();
                            }
                        }
                        if self.ch == 'e' || self.ch == 'E' {
                            self.next();
                            if self.ch == '+' || self.ch == '-' {
                                self.next();
                            }
                            while is_decimal(self.ch) || self.ch == '_' {
                                self.next();
                            }
                        }
                    }
                }
            }
        } else {
            while is_decimal(self.ch) || self.ch == '_' {
                self.next();
            }
            if self.ch == '.' {
                tok = Token::Float;
                self.next();
                while is_decimal(self.ch) || self.ch == '_' {
                    self.next();
                }
            }
            if self.ch == 'e' || self.ch == 'E' {
                tok = Token::Float;
                self.next();
                if self.ch == '+' || self.ch == '-' {
                    self.next();
                }
                while is_decimal(self.ch) || self.ch == '_' {
                    self.next();
                }
            }
        }

        let lit = String::from_utf8_lossy(&self.src[offs..self.offset]).to_string();
        (tok, lit)
    }

    fn scan_string(&mut self) -> String {
        let offs = self.offset - 1; // include opening quote
        loop {
            match self.ch {
                '\n' | '\0' => {
                    self.error(offs, "string literal not terminated".into());
                    break;
                }
                '\\' => {
                    self.next();
                    self.next(); // skip escaped char
                }
                '"' => {
                    self.next();
                    break;
                }
                _ => {
                    self.next();
                }
            }
        }
        String::from_utf8_lossy(&self.src[offs..self.offset]).to_string()
    }

    fn scan_raw_string(&mut self) -> String {
        let offs = self.offset - 1; // include opening backtick
        loop {
            match self.ch {
                '\0' => {
                    self.error(offs, "raw string literal not terminated".into());
                    break;
                }
                '`' => {
                    self.next();
                    break;
                }
                _ => {
                    self.next();
                }
            }
        }
        String::from_utf8_lossy(&self.src[offs..self.offset]).to_string()
    }

    fn scan_rune(&mut self) -> String {
        let offs = self.offset - 1;
        let mut valid = true;
        let mut n = 0;
        loop {
            let ch = self.ch;
            if ch == '\n' || ch == '\0' {
                if valid {
                    self.error(offs, "rune literal not terminated".into());
                    valid = false;
                }
                break;
            }
            self.next();
            if ch == '\'' {
                break;
            }
            n += 1;
            if ch == '\\' {
                self.next(); // skip escaped char
            }
        }
        if valid && n != 1 {
            self.error(offs, "illegal rune literal".into());
        }
        String::from_utf8_lossy(&self.src[offs..self.offset]).to_string()
    }

    fn scan_line_comment(&mut self) {
        // Already past the first /; scanner is positioned after second /
        self.next(); // skip second /
        while self.ch != '\n' && self.ch != '\0' {
            self.next();
        }
    }

    fn scan_block_comment(&mut self) {
        self.next(); // skip *
        loop {
            if self.ch == '\0' {
                self.error(self.offset, "block comment not terminated".into());
                break;
            }
            if self.ch == '*' && self.peek() == b'/' {
                self.next();
                self.next();
                break;
            }
            self.next();
        }
    }
}

fn decode_utf8(bytes: &[u8]) -> (char, usize) {
    if bytes.is_empty() {
        return ('\0', 0);
    }
    let s = std::str::from_utf8(bytes);
    match s {
        Ok(s) => {
            let ch = s.chars().next().unwrap_or('\0');
            (ch, ch.len_utf8())
        }
        Err(_) => {
            // Try to decode just the first character
            for len in 1..=4.min(bytes.len()) {
                if let Ok(s) = std::str::from_utf8(&bytes[..len]) {
                    if let Some(ch) = s.chars().next() {
                        return (ch, len);
                    }
                }
            }
            ('\u{FFFD}', 1) // replacement character
        }
    }
}

fn is_letter(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_decimal(ch: char) -> bool {
    ch.is_ascii_digit()
}

fn is_hex(ch: char) -> bool {
    ch.is_ascii_hexdigit()
}

fn is_octal(ch: char) -> bool {
    matches!(ch, '0'..='7')
}
