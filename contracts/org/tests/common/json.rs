//! A minimal JSON reader for `scenarios/scenarios.json`. Task: C-16.
//!
//! The workspace has no JSON dependency and adding one is locked, so tests
//! parse the scenario file with this small reader. It accepts the full JSON
//! grammar except number exponents and string escapes beyond `\"`, `\\`,
//! `\n`, `\t` and `\/`, which the scenario file does not use.

#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(i128),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i128(&self) -> Option<i128> {
        match self {
            Json::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn str_of(&self, key: &str) -> &str {
        self.get(key)
            .and_then(Json::as_str)
            .unwrap_or_else(|| panic!("missing string {key}"))
    }

    pub fn i128_of(&self, key: &str) -> i128 {
        self.get(key)
            .and_then(Json::as_i128)
            .unwrap_or_else(|| panic!("missing number {key}"))
    }

    pub fn array_of(&self, key: &str) -> &Vec<Json> {
        self.get(key)
            .and_then(Json::as_array)
            .unwrap_or_else(|| panic!("missing array {key}"))
    }
}

pub fn parse(text: &str) -> Json {
    let mut p = Parser {
        chars: text.chars().collect(),
        pos: 0,
    };
    let value = p.value();
    p.skip_ws();
    assert_eq!(p.pos, p.chars.len(), "trailing characters after JSON");
    value
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> char {
        self.chars.get(self.pos).copied().unwrap_or('\0')
    }

    fn bump(&mut self) -> char {
        let c = self.peek();
        self.pos += 1;
        c
    }

    fn skip_ws(&mut self) {
        while self.peek().is_whitespace() {
            self.pos += 1;
        }
    }

    fn expect(&mut self, c: char) {
        self.skip_ws();
        let got = self.bump();
        assert_eq!(got, c, "expected {c:?} at {}", self.pos);
    }

    fn value(&mut self) -> Json {
        self.skip_ws();
        match self.peek() {
            '{' => self.object(),
            '[' => self.array(),
            '"' => Json::String(self.string()),
            't' => self.literal("true", Json::Bool(true)),
            'f' => self.literal("false", Json::Bool(false)),
            'n' => self.literal("null", Json::Null),
            _ => self.number(),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Json {
        for expected in word.chars() {
            assert_eq!(self.bump(), expected, "bad literal at {}", self.pos);
        }
        value
    }

    fn number(&mut self) -> Json {
        let start = self.pos;
        if self.peek() == '-' {
            self.pos += 1;
        }
        while self.peek().is_ascii_digit() {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        assert!(
            !matches!(self.peek(), '.' | 'e' | 'E'),
            "money is whole numbers; no decimals at {}",
            self.pos
        );
        Json::Number(
            text.parse()
                .unwrap_or_else(|_| panic!("bad number {text:?}")),
        )
    }

    fn string(&mut self) -> String {
        self.expect('"');
        let mut out = String::new();
        loop {
            match self.bump() {
                '"' => return out,
                '\\' => match self.bump() {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => panic!("unsupported escape \\{other}"),
                },
                '\0' => panic!("unterminated string"),
                c => out.push(c),
            }
        }
    }

    fn array(&mut self) -> Json {
        self.expect('[');
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == ']' {
            self.pos += 1;
            return Json::Array(items);
        }
        loop {
            items.push(self.value());
            self.skip_ws();
            match self.bump() {
                ',' => continue,
                ']' => return Json::Array(items),
                c => panic!("expected , or ] got {c:?} at {}", self.pos),
            }
        }
    }

    fn object(&mut self) -> Json {
        self.expect('{');
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == '}' {
            self.pos += 1;
            return Json::Object(map);
        }
        loop {
            self.skip_ws();
            let key = self.string();
            self.expect(':');
            let value = self.value();
            map.insert(key, value);
            self.skip_ws();
            match self.bump() {
                ',' => continue,
                '}' => return Json::Object(map),
                c => panic!("expected , or }} got {c:?} at {}", self.pos),
            }
        }
    }
}
