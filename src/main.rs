use std::{collections::HashMap, env, fs, process};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(i64), String(String), Ident(String),
    Plus, Minus, Star, Slash, Equal, LParen, RParen, Comma, Semi, Newline, Eof,
}

fn lex(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\r' => i += 1,
            '\n' | ';' => { out.push(Token::Newline); i += 1; }
            '/' if chars.get(i + 1) == Some(&'/') => {
                while i < chars.len() && chars[i] != '\n' { i += 1; }
            }
            '+' => { out.push(Token::Plus); i += 1; }
            '-' => { out.push(Token::Minus); i += 1; }
            '*' => { out.push(Token::Star); i += 1; }
            '/' => { out.push(Token::Slash); i += 1; }
            '=' => { out.push(Token::Equal); i += 1; }
            '(' => { out.push(Token::LParen); i += 1; }
            ')' => { out.push(Token::RParen); i += 1; }
            ',' => { out.push(Token::Comma); i += 1; }
            '"' => {
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                        s.push(match chars[i] { 'n' => '\n', 't' => '\t', other => other });
                    } else { s.push(chars[i]); }
                    i += 1;
                }
                if i == chars.len() { return Err("unterminated string".into()); }
                i += 1;
                out.push(Token::String(s));
            }
            '0'..='9' => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
                let n: String = chars[start..i].iter().collect();
                out.push(Token::Number(n.parse().map_err(|_| "integer out of range")?));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
                out.push(Token::Ident(chars[start..i].iter().collect()));
            }
            _ => return Err(format!("unexpected character: {c}")),
        }
    }
    out.push(Token::Eof);
    Ok(out)
}

#[derive(Clone, Debug)]
enum Value { Int(i64), Str(String), Unit }
impl Value {
    fn display(&self) -> String {
        match self { Value::Int(n) => n.to_string(), Value::Str(s) => s.clone(), Value::Unit => "unit".into() }
    }
}

struct Parser { tokens: Vec<Token>, pos: usize, vars: HashMap<String, Value>, output: Vec<String> }
impl Parser {
    fn current(&self) -> &Token { &self.tokens[self.pos] }
    fn advance(&mut self) -> Token { let t = self.tokens[self.pos].clone(); if !matches!(t, Token::Eof) { self.pos += 1; } t }
    fn eat_newlines(&mut self) { while matches!(self.current(), Token::Newline) { self.advance(); } }
    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if *self.current() == expected { self.advance(); Ok(()) }
        else { Err(format!("expected {:?}, found {:?}", expected, self.current())) }
    }
    fn run(&mut self) -> Result<(), String> {
        self.eat_newlines();
        while !matches!(self.current(), Token::Eof) {
            self.statement()?;
            self.eat_newlines();
        }
        Ok(())
    }
    fn statement(&mut self) -> Result<(), String> {
        let keyword = match self.current() { Token::Ident(s) => s.clone(), _ => String::new() };
        if keyword == "let" || keyword == "mut" {
            self.advance();
            let name = match self.advance() { Token::Ident(s) => s, t => return Err(format!("expected variable name, found {:?}", t)) };
            self.expect(Token::Equal)?;
            let value = self.expression()?;
            self.vars.insert(name, value);
            Ok(())
        } else if keyword == "print" {
            self.advance();
            self.expect(Token::LParen)?;
            let value = self.expression()?;
            self.expect(Token::RParen)?;
            self.output.push(value.display());
            Ok(())
        } else {
            let value = self.expression()?;
            self.output.push(value.display());
            Ok(())
        }
    }
    fn expression(&mut self) -> Result<Value, String> { self.additive() }
    fn additive(&mut self) -> Result<Value, String> {
        let mut left = self.multiplicative()?;
        loop {
            match self.current() {
                Token::Plus => { self.advance(); let right = self.multiplicative()?; left = match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Value::Int(a.checked_add(b).ok_or("integer overflow")?),
                    (a, b) => Value::Str(a.display() + &b.display()),
                }; }
                Token::Minus => { self.advance(); let right = self.multiplicative()?; left = Value::Int(as_int(left)?.checked_sub(as_int(right)?).ok_or("integer overflow")?); }
                _ => break,
            }
        }
        Ok(left)
    }
    fn multiplicative(&mut self) -> Result<Value, String> {
        let mut left = self.unary()?;
        loop {
            match self.current() {
                Token::Star => { self.advance(); let right = self.unary()?; left = Value::Int(as_int(left)?.checked_mul(as_int(right)?).ok_or("integer overflow")?); }
                Token::Slash => { self.advance(); let right = as_int(self.unary()?)?; if right == 0 { return Err("division by zero".into()); } left = Value::Int(as_int(left)? / right); }
                _ => break,
            }
        }
        Ok(left)
    }
    fn unary(&mut self) -> Result<Value, String> {
        if matches!(self.current(), Token::Minus) { self.advance(); return Ok(Value::Int(-as_int(self.unary()?)?)); }
        self.primary()
    }
    fn primary(&mut self) -> Result<Value, String> {
        match self.advance() {
            Token::Number(n) => Ok(Value::Int(n)),
            Token::String(s) => Ok(Value::Str(s)),
            Token::Ident(name) => self.vars.get(&name).cloned().ok_or_else(|| format!("undefined variable: {name}")),
            Token::LParen => { let v = self.expression()?; self.expect(Token::RParen)?; Ok(v) }
            t => Err(format!("expected expression, found {:?}", t)),
        }
    }
}
fn as_int(v: Value) -> Result<i64, String> { if let Value::Int(n) = v { Ok(n) } else { Err("expected integer".into()) } }

fn execute(path: &str) -> Result<(), String> {
    let source = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let tokens = lex(&source)?;
    let mut parser = Parser { tokens, pos: 0, vars: HashMap::new(), output: Vec::new() };
    parser.run()?;
    for line in parser.output { println!("{line}"); }
    Ok(())
}
fn usage() {
    println!("VYRON 0.1.0 — compact programming language\n\nUSAGE:\n  vyron run <file.vy>\n  vyron check <file.vy>\n  vyron version\n  vyron help");
}
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [cmd, file] if cmd == "run" => execute(file),
        [cmd, file] if cmd == "check" => fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|s| lex(&s).map(|_| println!("Syntax check passed: {file}"))),
        [cmd] if cmd == "version" => { println!("VYRON 0.1.0"); Ok(()) },
        [] => { usage(); Ok(()) },
        [cmd] if cmd == "help" => { usage(); Ok(()) },
        _ => { usage(); Err("invalid command".into()) },
    };
    if let Err(e) = result { eprintln!("error: {e}"); process::exit(1); }
}
