use std::{cell::RefCell, collections::{HashMap,HashSet}, env, fs, path::{Path,PathBuf}, process, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(i64), String(String), Ident(String),
    Plus, Minus, Star, Slash, Percent,
    Equal, Colon, Arrow, FatArrow, EqEq, Bang, BangEq, Less, LessEq, Greater, GreaterEq,
    AndAnd, OrOr, LParen, RParen, LBrace, RBrace, LBracket, RBracket, Comma, Dot, Newline, Eof,
}

fn lex(src: &str) -> Result<Vec<Token>, String> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < c.len() {
        let x = c[i];
        match x {
            ' ' | '\t' | '\r' => i += 1,
            '\n' | ';' => { out.push(Token::Newline); i += 1; }
            '/' if c.get(i + 1) == Some(&'/') => { while i < c.len() && c[i] != '\n' { i += 1; } }
            '+' => { out.push(Token::Plus); i += 1; }
            '-' if c.get(i + 1) == Some(&'>') => { out.push(Token::Arrow); i += 2; }
            '-' => { out.push(Token::Minus); i += 1; }
            '*' => { out.push(Token::Star); i += 1; }
            '%' => { out.push(Token::Percent); i += 1; }
            '/' => { out.push(Token::Slash); i += 1; }
            '(' => { out.push(Token::LParen); i += 1; }
            ')' => { out.push(Token::RParen); i += 1; }
            '{' => { out.push(Token::LBrace); i += 1; }
            '[' => { out.push(Token::LBracket); i += 1; }
            ']' => { out.push(Token::RBracket); i += 1; }
            '}' => { out.push(Token::RBrace); i += 1; }
            ',' => { out.push(Token::Comma); i += 1; }
            '.' => { out.push(Token::Dot); i += 1; }
            ':' => { out.push(Token::Colon); i += 1; }
            '=' if c.get(i + 1) == Some(&'>') => { out.push(Token::FatArrow); i += 2; }
            '=' if c.get(i + 1) == Some(&'=') => { out.push(Token::EqEq); i += 2; }
            '=' => { out.push(Token::Equal); i += 1; }
            '!' if c.get(i + 1) == Some(&'=') => { out.push(Token::BangEq); i += 2; }
            '!' => { out.push(Token::Bang); i += 1; }
            '<' if c.get(i + 1) == Some(&'=') => { out.push(Token::LessEq); i += 2; }
            '<' => { out.push(Token::Less); i += 1; }
            '>' if c.get(i + 1) == Some(&'=') => { out.push(Token::GreaterEq); i += 2; }
            '>' => { out.push(Token::Greater); i += 1; }
            '&' if c.get(i + 1) == Some(&'&') => { out.push(Token::AndAnd); i += 2; }
            '|' if c.get(i + 1) == Some(&'|') => { out.push(Token::OrOr); i += 2; }
            '"' => {
                i += 1; let mut s = String::new();
                while i < c.len() && c[i] != '"' {
                    if c[i] == '\\' {
                        i += 1; if i >= c.len() { return Err("unterminated escape".into()); }
                        s.push(match c[i] { 'n' => '\n', 't' => '\t', '"' => '"', '\\' => '\\', a => a });
                    } else { s.push(c[i]); }
                    i += 1;
                }
                if i == c.len() { return Err("unterminated string".into()); }
                i += 1; out.push(Token::String(s));
            }
            '0'..='9' => {
                let start = i; while i < c.len() && c[i].is_ascii_digit() { i += 1; }
                let n: String = c[start..i].iter().collect();
                out.push(Token::Number(n.parse().map_err(|_| "integer literal out of range")?));
            }
            a if a.is_ascii_alphabetic() || a == '_' => {
                let start = i; while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') { i += 1; }
                out.push(Token::Ident(c[start..i].iter().collect()));
            }
            _ => return Err(format!("unexpected character '{x}'")),
        }
    }
    out.push(Token::Eof); Ok(out)
}

#[derive(Clone, Debug)]
enum Expr {
    Int(i64), Str(String), Bool(bool), Var(String),
    Unary(Token, Box<Expr>), Binary(Box<Expr>, Token, Box<Expr>),
    Call(String, Vec<Expr>), Array(Vec<Expr>), Index(Box<Expr>, Box<Expr>), Field(Box<Expr>, String),
}
#[derive(Clone, Debug)]
enum Pattern { Wildcard, Variant(String,String) }
#[derive(Clone, Debug)]
enum Stmt {
    Let(String, Expr, bool, Option<String>), Assign(String, Expr), IndexAssign(Expr, Expr, Expr), Expr(Expr),
    Function(String, Vec<(String,Option<String>)>, Option<String>, Vec<Stmt>), Struct(String, Vec<(String,Option<String>)>), Enum(String, Vec<String>), Import(String), Match(Expr, Vec<(Pattern,Vec<Stmt>)>), FieldAssign(Expr, String, Expr), Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>), While(Expr, Vec<Stmt>), For(String, Expr, Vec<Stmt>), Break, Continue,
}

struct Parser { t: Vec<Token>, p: usize }
impl Parser {
    fn cur(&self) -> &Token { &self.t[self.p] }
    fn take(&mut self) -> Token { let v = self.t[self.p].clone(); if v != Token::Eof { self.p += 1; } v }
    fn eat(&mut self, x: &Token) -> bool { if self.cur() == x { self.take(); true } else { false } }
    fn ident(&mut self) -> Result<String, String> {
        match self.take() { Token::Ident(s) => Ok(s), t => Err(format!("expected identifier, found {t:?}")) }
    }
    fn lines(&mut self) { while self.eat(&Token::Newline) {} }
    fn expect(&mut self, x: Token) -> Result<(), String> {
        if self.eat(&x) { Ok(()) } else { Err(format!("expected {x:?}, found {:?}", self.cur())) }
    }
    fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut v = Vec::new(); self.lines();
        while self.cur() != &Token::Eof { v.push(self.statement()?); self.lines(); }
        Ok(v)
    }
    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(Token::LBrace)?; self.lines(); let mut v = Vec::new();
        while self.cur() != &Token::RBrace && self.cur() != &Token::Eof {
            v.push(self.statement()?); self.lines();
        }
        self.expect(Token::RBrace)?; Ok(v)
    }
    fn statement(&mut self) -> Result<Stmt, String> {
        let kw = match self.cur() { Token::Ident(s) => s.as_str(), _ => "" };
        match kw {
            "let" | "mut" => { let is_mut = kw == "mut"; self.take(); let n = self.ident()?; let annotation = if self.eat(&Token::Colon) { Some(self.ident()?) } else { None }; if let Some(t) = &annotation { if !["int","string","bool","array","unit"].contains(&t.as_str()) { return Err(format!("unknown type '{t}'; expected int, string, bool, array or unit")); } } self.expect(Token::Equal)?; Ok(Stmt::Let(n, self.expr()?, is_mut, annotation)) }
            "import" => { self.take(); match self.take(){Token::String(path)=>Ok(Stmt::Import(path)),other=>Err(format!("import expects a quoted relative path, found {other:?}"))} }
            "enum" => { self.take(); let name=self.ident()?; self.expect(Token::LBrace)?; self.lines(); let mut variants=Vec::new(); while self.cur()!=&Token::RBrace && self.cur()!=&Token::Eof { let v=self.ident()?; if variants.contains(&v){return Err(format!("duplicate enum variant '{v}'"));} variants.push(v); if !self.eat(&Token::Comma){self.lines();} } self.expect(Token::RBrace)?; if variants.is_empty(){return Err(format!("enum '{name}' must declare at least one variant"));} Ok(Stmt::Enum(name,variants)) }
            "match" => { self.take(); let value=self.expr()?; self.lines(); self.expect(Token::LBrace)?; self.lines(); let mut arms=Vec::new(); while self.cur()!=&Token::RBrace && self.cur()!=&Token::Eof { let pattern=if matches!(self.cur(),Token::Ident(s) if s=="_"){self.take();Pattern::Wildcard}else{let ty=self.ident()?;self.expect(Token::Dot)?;let variant=self.ident()?;Pattern::Variant(ty,variant)}; self.expect(Token::FatArrow)?; self.lines(); let body=self.block()?; arms.push((pattern,body)); self.lines(); self.eat(&Token::Comma); self.lines(); } self.expect(Token::RBrace)?; if arms.is_empty(){return Err("match requires at least one arm".into());} Ok(Stmt::Match(value,arms)) }
            "struct" => { self.take(); let name=self.ident()?; self.expect(Token::LBrace)?; self.lines(); let mut fields=Vec::new(); while self.cur()!=&Token::RBrace && self.cur()!=&Token::Eof { let field=self.ident()?; self.expect(Token::Colon)?; let ty=self.ident()?; if !["int","string","bool","array","unit"].contains(&ty.as_str()) { return Err(format!("unknown struct field type '{ty}'")); } if fields.iter().any(|(existing,_)| existing==&field) { return Err(format!("duplicate field '{field}' in struct '{name}'")); } fields.push((field,Some(ty))); if !self.eat(&Token::Comma) { self.lines(); } } self.expect(Token::RBrace)?; Ok(Stmt::Struct(name,fields)) }
            "fn" => {
                self.take(); let name = self.ident()?; self.expect(Token::LParen)?;
                let mut params = Vec::new();
                if self.cur() != &Token::RParen { loop { let p=self.ident()?; let ty=if self.eat(&Token::Colon){Some(self.ident()?)}else{None}; if let Some(t)=&ty { if !["int","string","bool","array","unit"].contains(&t.as_str()) { return Err(format!("unknown parameter type '{t}'")); } } params.push((p,ty)); if !self.eat(&Token::Comma) { break; } } }
                self.expect(Token::RParen)?; let return_type=if self.eat(&Token::Arrow){let t=self.ident()?;if !["int","string","bool","array","unit"].contains(&t.as_str()){return Err(format!("unknown return type '{t}'"));}Some(t)}else{None}; self.lines();
                Ok(Stmt::Function(name, params, return_type, self.block()?))
            }
            "return" => {
                self.take();
                if self.cur() == &Token::Newline || self.cur() == &Token::RBrace || self.cur() == &Token::Eof { Ok(Stmt::Return(None)) }
                else { Ok(Stmt::Return(Some(self.expr()?))) }
            }
            "if" => {
                self.take(); let cond = self.expr()?; self.lines(); let yes = self.block()?; self.lines();
                let no = if matches!(self.cur(), Token::Ident(s) if s == "else") { self.take(); self.lines(); self.block()? } else { Vec::new() };
                Ok(Stmt::If(cond, yes, no))
            }
            "while" => { self.take(); let cond = self.expr()?; self.lines(); Ok(Stmt::While(cond, self.block()?)) }
            "for" => { self.take(); let name = self.ident()?; if !matches!(self.cur(), Token::Ident(s) if s == "in") { return Err("expected 'in' after for variable".into()); } self.take(); let iter = self.expr()?; self.lines(); Ok(Stmt::For(name, iter, self.block()?)) }
            "break" => { self.take(); Ok(Stmt::Break) }
            "continue" => { self.take(); Ok(Stmt::Continue) }
            _ => {
                if let Token::Ident(name) = self.cur().clone() {
                    if self.t.get(self.p + 1) == Some(&Token::Equal) {
                        self.take(); self.take(); return Ok(Stmt::Assign(name, self.expr()?));
                    }
                }
                let target = self.expr()?;
                if self.eat(&Token::Equal) {
                    let value = self.expr()?;
                    match target { Expr::Index(array,index)=>Ok(Stmt::IndexAssign(*array,*index,value)), Expr::Field(object,field)=>Ok(Stmt::FieldAssign(*object,field,value)), _=>Err("assignment target must be a variable, array index or struct field".into()) }
                } else { Ok(Stmt::Expr(target)) }
            }
        }
    }
    fn expr(&mut self) -> Result<Expr, String> { self.or() }
    fn binary(&mut self, sub: fn(&mut Self) -> Result<Expr,String>, ops: &[Token]) -> Result<Expr,String> {
        let mut e = sub(self)?;
        while ops.contains(self.cur()) { let op = self.take(); let r = sub(self)?; e = Expr::Binary(Box::new(e), op, Box::new(r)); }
        Ok(e)
    }
    fn or(&mut self) -> Result<Expr,String> { self.binary(Self::and, &[Token::OrOr]) }
    fn and(&mut self) -> Result<Expr,String> { self.binary(Self::equality, &[Token::AndAnd]) }
    fn equality(&mut self) -> Result<Expr,String> { self.binary(Self::compare, &[Token::EqEq,Token::BangEq]) }
    fn compare(&mut self) -> Result<Expr,String> { self.binary(Self::term, &[Token::Less,Token::LessEq,Token::Greater,Token::GreaterEq]) }
    fn term(&mut self) -> Result<Expr,String> { self.binary(Self::factor, &[Token::Plus,Token::Minus]) }
    fn factor(&mut self) -> Result<Expr,String> { self.binary(Self::unary, &[Token::Star,Token::Slash,Token::Percent]) }
    fn unary(&mut self) -> Result<Expr,String> {
        if self.cur() == &Token::Bang || self.cur() == &Token::Minus { let op = self.take(); return Ok(Expr::Unary(op,Box::new(self.unary()?))); }
        self.primary()
    }
    fn primary(&mut self) -> Result<Expr,String> {
        let mut e = match self.take() {
            Token::Number(n) => Expr::Int(n), Token::String(s) => Expr::Str(s),
            Token::Ident(s) if s == "true" => Expr::Bool(true),
            Token::Ident(s) if s == "false" => Expr::Bool(false),
            Token::Ident(s) if self.eat(&Token::LParen) => {
                let mut a = Vec::new();
                if self.cur() != &Token::RParen { loop { a.push(self.expr()?); if !self.eat(&Token::Comma) { break; } } }
                self.expect(Token::RParen)?; Expr::Call(s,a)
            }
            Token::Ident(s) => Expr::Var(s),
            Token::LParen => { let x = self.expr()?; self.expect(Token::RParen)?; x }
            Token::LBracket => {
                let mut items = Vec::new();
                if self.cur() != &Token::RBracket { loop { items.push(self.expr()?); if !self.eat(&Token::Comma) { break; } } }
                self.expect(Token::RBracket)?; Expr::Array(items)
            }
            t => return Err(format!("expected expression, found {t:?}")),
        };
        loop { if self.eat(&Token::LBracket) { let index=self.expr()?; self.expect(Token::RBracket)?; e=Expr::Index(Box::new(e),Box::new(index)); } else if self.eat(&Token::Dot) { let field=self.ident()?; e=Expr::Field(Box::new(e),field); } else { break; } }
        Ok(e)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Value { Int(i64), Str(String), Bool(bool), Array(Rc<RefCell<Vec<Value>>>), Struct(String,Rc<RefCell<HashMap<String,Value>>>), Enum(String,String), Unit }
impl Value {
    fn show(&self) -> String { match self { Self::Int(n)=>n.to_string(), Self::Str(s)=>s.clone(), Self::Bool(b)=>b.to_string(), Self::Array(a)=>format!("[{}]", a.borrow().iter().map(Value::show).collect::<Vec<_>>().join(", ")), Self::Struct(name,fields)=>format!("{} {{ {} }}",name,fields.borrow().iter().map(|(k,v)|format!("{k}: {}",v.show())).collect::<Vec<_>>().join(", ")), Self::Enum(name,variant)=>format!("{name}.{variant}"), Self::Unit=>"unit".into() } }
    fn truthy(&self) -> Result<bool,String> { if let Self::Bool(b)=self { Ok(*b) } else { Err("condition must be bool".into()) } }
    fn type_name(&self) -> &'static str { match self { Self::Int(_)=>"int",Self::Str(_)=>"string",Self::Bool(_)=>"bool",Self::Array(_)=>"array",Self::Struct(_,_)=>"struct",Self::Enum(_,_)=>"enum",Self::Unit=>"unit" } }
}
#[derive(Clone)]
struct Function { params: Vec<(String,Option<String>)>, return_type: Option<String>, body: Vec<Stmt> }
enum Flow { Next, Return(Value), Break, Continue }

struct Vm {
    scopes: Vec<HashMap<String,Value>>,
    mutable: Vec<HashMap<String,bool>>,
    types: Vec<HashMap<String,String>>,
    functions: HashMap<String,Function>,
    structs: HashMap<String,Vec<(String,Option<String>)>>,
    enums: HashMap<String,Vec<String>>,
    output: Vec<String>,
    steps: u64,
}
impl Vm {
    fn new() -> Self { Self { scopes: vec![HashMap::new()], mutable: vec![HashMap::new()], types: vec![HashMap::new()], functions: HashMap::new(), structs: HashMap::new(), enums: HashMap::new(), output: Vec::new(), steps: 0 } }
    fn get(&self,n:&str)->Result<Value,String> {
        for s in self.scopes.iter().rev() { if let Some(v)=s.get(n) { return Ok(v.clone()); } }
        Err(format!("undefined variable '{n}'"))
    }
    fn define(&mut self,n:String,v:Value,is_mut:bool,annotation:Option<String>) -> Result<(),String> { let actual=v.type_name(); if let Some(expected)=&annotation { if expected!=actual { return Err(format!("type mismatch for '{n}': expected {expected}, found {actual}")); } } self.scopes.last_mut().unwrap().insert(n.clone(),v); self.mutable.last_mut().unwrap().insert(n.clone(),is_mut); self.types.last_mut().unwrap().insert(n,annotation.unwrap_or_else(||actual.into())); Ok(()) }
    fn assign(&mut self,n:&str,v:Value)->Result<(),String> {
        for i in (0..self.scopes.len()).rev() { if self.scopes[i].contains_key(n) { if !self.mutable[i].get(n).copied().unwrap_or(false) { return Err(format!("cannot assign immutable variable '{n}'; declare it with mut")); } let expected=self.types[i].get(n).map(String::as_str).unwrap_or("unit"); if expected!=v.type_name() { return Err(format!("type mismatch assigning '{n}': expected {expected}, found {}",v.type_name())); } self.scopes[i].insert(n.into(),v); return Ok(()); } }
        Err(format!("cannot assign undefined variable '{n}'"))
    }
    fn push_scope(&mut self) { self.scopes.push(HashMap::new()); self.mutable.push(HashMap::new()); self.types.push(HashMap::new()); }
    fn pop_scope(&mut self) { self.scopes.pop(); self.mutable.pop(); self.types.pop(); }
    fn tick(&mut self)->Result<(),String> { self.steps+=1; if self.steps>1_000_000 { Err("execution step limit exceeded".into()) } else { Ok(()) } }
    fn exec(&mut self, ss:&[Stmt])->Result<Flow,String> {
        for s in ss { self.tick()?; match s {
            Stmt::Let(n,e,is_mut,annotation)=>{let v=self.eval(e)?;self.define(n.clone(),v,*is_mut,annotation.clone())?;}
            Stmt::Assign(n,e)=>{let v=self.eval(e)?;self.assign(n,v)?;}
            Stmt::IndexAssign(array,index,value)=>{
                let target=self.eval(array)?;let idx=self.eval(index)?;
                let i=match idx{Value::Int(n) if n>=0=>n as usize,Value::Int(_)=>return Err("array index cannot be negative".into()),_=>return Err("array index must be an integer".into())};
                let v=self.eval(value)?;
                if let Value::Array(items)=target {let len=items.borrow().len();if i>=len{return Err(format!("array index {i} out of bounds (length {len})"));}items.borrow_mut()[i]=v;}
                else{return Err("indexed assignment requires an array".into());}
            }
            Stmt::Expr(e)=>{self.eval(e)?;}
            Stmt::Struct(n,fields)=>{if self.structs.contains_key(n)||self.enums.contains_key(n){return Err(format!("type '{n}' is already defined"));}self.structs.insert(n.clone(),fields.clone());}
            Stmt::Enum(n,variants)=>{if self.structs.contains_key(n)||self.enums.contains_key(n){return Err(format!("type '{n}' is already defined"));}self.enums.insert(n.clone(),variants.clone());}
            Stmt::Import(_)=>return Err("unresolved import; imports are only valid when loading a source file".into()),
            Stmt::Match(value,arms)=>{let v=self.eval(value)?;let mut selected=None;let mut fallback=None;for (pattern,body) in arms{match pattern{Pattern::Wildcard=>fallback=Some(body),Pattern::Variant(name,variant)=>{if let Value::Enum(actual,tag)=&v{if actual==name&&tag==variant{selected=Some(body);break;}}else{return Err("enum match requires an enum value".into());}}}}let body=selected.or(fallback).ok_or_else(||format!("non-exhaustive match for {}",v.show()))?;self.push_scope();let flow=self.exec(body);self.pop_scope();match flow?{Flow::Next=>{},Flow::Return(x)=>return Ok(Flow::Return(x)),Flow::Break=>return Ok(Flow::Break),Flow::Continue=>return Ok(Flow::Continue)}}
            Stmt::FieldAssign(object,field,value)=>{let target=self.eval(object)?;let v=self.eval(value)?;if let Value::Struct(_,fields)=target{if !fields.borrow().contains_key(field){return Err(format!("unknown struct field '{field}'"));}let expected=fields.borrow()[field].type_name();if expected!=v.type_name(){return Err(format!("field '{field}' expects {expected}, found {}",v.type_name()));}fields.borrow_mut().insert(field.clone(),v);}else{return Err("field assignment requires a struct instance".into());}}
            Stmt::Function(n,p,r,b)=>{self.functions.insert(n.clone(),Function{params:p.clone(),return_type:r.clone(),body:b.clone()});}
            Stmt::Return(e)=>return Ok(Flow::Return(if let Some(x)=e {self.eval(x)?} else {Value::Unit})),
            Stmt::If(c,a,b)=>{let branch=if self.eval(c)?.truthy()? {a} else {b};self.push_scope();let f=self.exec(branch);self.pop_scope();match f? {Flow::Return(v)=>return Ok(Flow::Return(v)),Flow::Break=>return Ok(Flow::Break),Flow::Continue=>return Ok(Flow::Continue),Flow::Next=>{}}}
            Stmt::While(c,b)=>{let mut guard=0;while self.eval(c)?.truthy()? {guard+=1;if guard>100_000{return Err("loop iteration limit exceeded".into());}self.push_scope();let f=self.exec(b);self.pop_scope();match f? {Flow::Return(v)=>return Ok(Flow::Return(v)),Flow::Break=>break,Flow::Continue|Flow::Next=>{}}}}
            Stmt::For(name,iter,body)=>{let value=self.eval(iter)?;let items=match value {Value::Array(a)=>a.borrow().clone(),_=>return Err("for loop requires an array; use range() for numeric iteration".into())};if items.len()>100_000{return Err("for loop exceeds 100000 iterations".into());}for item in items {self.push_scope();self.define(name.clone(),item,false,None)?;let f=self.exec(body);self.pop_scope();match f? {Flow::Return(v)=>return Ok(Flow::Return(v)),Flow::Break=>break,Flow::Continue|Flow::Next=>{}}}}
            Stmt::Break=>return Ok(Flow::Break), Stmt::Continue=>return Ok(Flow::Continue),
        }}
        Ok(Flow::Next)
    }
    fn eval(&mut self,e:&Expr)->Result<Value,String>{
        self.tick()?;
        match e {
            Expr::Int(n)=>Ok(Value::Int(*n)),Expr::Str(s)=>Ok(Value::Str(s.clone())),Expr::Bool(b)=>Ok(Value::Bool(*b)),Expr::Var(n)=>self.get(n),
            Expr::Array(items)=>Ok(Value::Array(Rc::new(RefCell::new(items.iter().map(|x|self.eval(x)).collect::<Result<Vec<_>,_>>()?)))),
            Expr::Field(target,field)=>{if let Expr::Var(type_name)=target.as_ref(){if let Some(variants)=self.enums.get(type_name){if variants.contains(field){return Ok(Value::Enum(type_name.clone(),field.clone()));}return Err(format!("unknown variant '{field}' for enum '{type_name}'"));}}let value=self.eval(target)?;if let Value::Struct(_,fields)=value{fields.borrow().get(field).cloned().ok_or_else(||format!("unknown struct field '{field}'"))}else{Err("field access requires a struct instance".into())}},
            Expr::Index(target,index)=>{
                let value=self.eval(target)?;let idx=self.eval(index)?;
                let i=match idx{Value::Int(n) if n>=0=>n as usize,Value::Int(_)=>return Err("array index cannot be negative".into()),_=>return Err("array index must be an integer".into())};
                if let Value::Array(a)=value{let len=a.borrow().len();a.borrow().get(i).cloned().ok_or_else(||format!("array index {i} out of bounds (length {len})"))}else{Err("indexing requires an array".into())}
            },
            Expr::Unary(op,x)=>{let v=self.eval(x)?;match (op,v){(Token::Minus,Value::Int(n))=>n.checked_neg().map(Value::Int).ok_or("integer overflow".into()),(Token::Bang,Value::Bool(b))=>Ok(Value::Bool(!b)),_=>Err("invalid unary operation".into())}}
            Expr::Binary(a,Token::AndAnd,b)=>{let x=self.eval(a)?.truthy()?;if !x {Ok(Value::Bool(false))}else{Ok(Value::Bool(self.eval(b)?.truthy()?))}}
            Expr::Binary(a,Token::OrOr,b)=>{let x=self.eval(a)?.truthy()?;if x {Ok(Value::Bool(true))}else{Ok(Value::Bool(self.eval(b)?.truthy()?))}}
            Expr::Binary(a,op,b)=>{let x=self.eval(a)?;let y=self.eval(b)?;self.binary(x,op,y)}
            Expr::Call(name,args)=>{
                let vals=args.iter().map(|a|self.eval(a)).collect::<Result<Vec<_>,_>>()?;
                if let Some(def)=self.structs.get(name).cloned(){if vals.len()!=def.len(){return Err(format!("struct '{name}' expects {} fields",def.len()));}let mut fields=HashMap::new();for ((field,ty),value) in def.iter().zip(vals){if let Some(expected)=ty{if value.type_name()!=expected{return Err(format!("field '{field}' expects {expected}, found {}",value.type_name()));}}fields.insert(field.clone(),value);}return Ok(Value::Struct(name.clone(),Rc::new(RefCell::new(fields))));}
                match name.as_str(){
                    "print"=>{if vals.len()!=1{return Err("print expects one argument".into());}self.output.push(vals[0].show());Ok(Value::Unit)}
                    "str"=>{if vals.len()!=1{return Err("str expects one argument".into());}Ok(Value::Str(vals[0].show()))},
                    "upper"|"lower"|"trim"|"reverse"|"is_empty"=>{if vals.len()!=1{return Err(format!("{name} expects one argument"));}match &vals[0]{Value::Str(v)=>Ok(match name.as_str(){"upper"=>Value::Str(v.to_uppercase()),"lower"=>Value::Str(v.to_lowercase()),"trim"=>Value::Str(v.trim().to_string()),"reverse"=>Value::Str(v.chars().rev().collect()),"is_empty"=>Value::Bool(v.is_empty()),_=>Value::Unit}),Value::Array(v) if name=="is_empty"=>Ok(Value::Bool(v.borrow().is_empty())),_=>Err(format!("{name} expects a string{}",if name=="is_empty"{ " or array" }else{ "" }))}},
                    "starts_with"|"ends_with"=>{if vals.len()!=2{return Err(format!("{name} expects two strings"));}if let (Value::Str(value),Value::Str(prefix))=(&vals[0],&vals[1]){Ok(Value::Bool(if name=="starts_with"{value.starts_with(prefix)}else{value.ends_with(prefix)}))}else{Err(format!("{name} expects two strings"))}},
                    "replace"=>{if vals.len()!=3{return Err("replace expects a string, search text and replacement text".into());}if let (Value::Str(value),Value::Str(from),Value::Str(to))=(&vals[0],&vals[1],&vals[2]){Ok(Value::Str(value.replace(from,to)))}else{Err("replace expects three strings".into())}},
                    "split"=>{if vals.len()!=2{return Err("split expects a string and separator".into());}if let (Value::Str(value),Value::Str(separator))=(&vals[0],&vals[1]){if separator.is_empty(){return Err("split separator cannot be empty".into());}Ok(Value::Array(Rc::new(RefCell::new(value.split(separator).map(|x|Value::Str(x.to_string())).collect()))))}else{Err("split expects two strings".into())}},
                    "join"=>{if vals.len()!=2{return Err("join expects an array and separator string".into());}if let (Value::Array(items),Value::Str(separator))=(&vals[0],&vals[1]){let borrowed=items.borrow();let mut parts=Vec::new();for item in borrowed.iter(){if let Value::Str(value)=item{parts.push(value.clone());}else{return Err("join array must contain only strings".into());}}Ok(Value::Str(parts.join(separator)))}else{Err("join expects an array and separator string".into())}},
                    "assert"=>{if vals.len()!=1&&vals.len()!=2{return Err("assert expects a condition and optional message".into());}match &vals[0]{Value::Bool(true)=>Ok(Value::Unit),Value::Bool(false)=>Err(if vals.len()==2{vals[1].show()}else{"assertion failed".into()}),_=>Err("assert condition must be bool".into())}},
                    "abs"=>{if vals.len()!=1{return Err("abs expects one integer".into());}if let Value::Int(n)=&vals[0]{n.checked_abs().map(Value::Int).ok_or("integer overflow".into())}else{Err("abs expects an integer".into())}},
                    "min"|"max"=>{if vals.len()!=2{return Err(format!("{name} expects two integers"));}if let (Value::Int(a),Value::Int(b))=(&vals[0],&vals[1]){Ok(Value::Int(if name=="min"{(*a).min(*b)}else{(*a).max(*b)}))}else{Err(format!("{name} expects two integers"))}}
                    "len"=>{if vals.len()!=1{return Err("len expects one argument".into());}match &vals[0]{Value::Str(s)=>Ok(Value::Int(s.chars().count() as i64)),Value::Array(a)=>Ok(Value::Int(a.borrow().len() as i64)),_=>Err("len expects a string or array".into())}},
                    "push"=>{if vals.len()!=2{return Err("push expects an array and a value".into());}if let Value::Array(a)=&vals[0]{a.borrow_mut().push(vals[1].clone());Ok(Value::Unit)}else{Err("push expects an array as its first argument".into())}},
                    "pop"=>{if vals.len()!=1{return Err("pop expects one array".into());}if let Value::Array(a)=&vals[0]{Ok(a.borrow_mut().pop().unwrap_or(Value::Unit))}else{Err("pop expects an array".into())}},
                    "range"=>{if vals.len()!=1&&vals.len()!=2{return Err("range expects one or two integer arguments".into());}
                        let (start,end)=if vals.len()==1{(0,match &vals[0]{Value::Int(n)=>*n,_=>return Err("range arguments must be integers".into())})}else{(match vals[0]{Value::Int(n)=>n,_=>return Err("range arguments must be integers".into())},match &vals[1]{Value::Int(n)=>*n,_=>return Err("range arguments must be integers".into())})};
                        if end<start{return Err("range end must be greater than or equal to start".into());}
                        if end.checked_sub(start).ok_or("range size overflow")?>100_000{return Err("range exceeds 100000 elements".into());}
                        Ok(Value::Array(Rc::new(RefCell::new((start..end).map(Value::Int).collect()))))},
                    "type_of"=>{if vals.len()!=1{return Err("type_of expects one argument".into());}
                        Ok(Value::Str(match &vals[0]{Value::Int(_)=>"int",Value::Str(_)=>"string",Value::Bool(_)=>"bool",Value::Array(_)=>"array",Value::Struct(_,_)=>"struct",Value::Enum(_,_)=>"enum",Value::Unit=>"unit"}.into()))},
                    "contains"=>{if vals.len()!=2{return Err("contains expects an array and a value".into());}
                        if let Value::Array(a)=&vals[0]{Ok(Value::Bool(a.borrow().contains(&vals[1])))}else{Err("contains expects an array as its first argument".into())}},
                    _=>{let f=self.functions.get(name).cloned().ok_or_else(||format!("unknown function '{name}'"))?;if vals.len()!=f.params.len(){return Err(format!("function '{name}' expects {} arguments",f.params.len()));}
                        self.push_scope();
                        for ((p,ty),v) in f.params.iter().zip(vals){
                            if let Err(error)=self.define(p.clone(),v,false,ty.clone()){self.pop_scope();return Err(error);}
                        }
                        let r=self.exec(&f.body);self.pop_scope();
                        let result=match r?{Flow::Return(v)=>v,Flow::Next=>Value::Unit,Flow::Break=>return Err("break used outside a loop".into()),Flow::Continue=>return Err("continue used outside a loop".into())};
                        if let Some(expected)=&f.return_type {if result.type_name()!=expected{return Err(format!("return type mismatch in '{name}': expected {expected}, found {}",result.type_name()));}}Ok(result)
                    }
                }
            }
        }
    }
    fn binary(&self,a:Value,op:&Token,b:Value)->Result<Value,String>{
        use Token::*;
        match op {
            Plus=>match (a,b){(Value::Int(x),Value::Int(y))=>x.checked_add(y).map(Value::Int).ok_or("integer overflow".into()),(x,y)=>Ok(Value::Str(x.show()+&y.show()))},
            Minus|Star|Slash|Percent=>{let (x,y)=match(a,b){(Value::Int(x),Value::Int(y))=>(x,y),_=>return Err("arithmetic requires integers".into())};
                if (op==&Slash||op==&Percent)&&y==0{return Err("division by zero".into());}
                let n=match op{Minus=>x.checked_sub(y),Star=>x.checked_mul(y),Slash=>x.checked_div(y),Percent=>x.checked_rem(y),_=>None}.ok_or("integer overflow".to_string())?;Ok(Value::Int(n))}
            EqEq=>Ok(Value::Bool(a==b)),BangEq=>Ok(Value::Bool(a!=b)),
            Less|LessEq|Greater|GreaterEq=>{let ord=match(&a,&b){(Value::Int(x),Value::Int(y))=>x.partial_cmp(y),(Value::Str(x),Value::Str(y))=>x.partial_cmp(y),_=>return Err("comparison requires matching integer or string values".into())}.unwrap();
                Ok(Value::Bool(match op{Less=>ord.is_lt(),LessEq=>!ord.is_gt(),Greater=>ord.is_gt(),GreaterEq=>!ord.is_lt(),_=>false}))}
            _=>Err("unsupported operator".into())
        }
    }
}

fn token_text(token:&Token)->String {
    match token {
        Token::Number(n)=>n.to_string(), Token::String(s)=>format!("\"{}\"",s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n").replace('\t',"\\t")),
        Token::Ident(s)=>s.clone(), Token::Plus=>"+".into(),Token::Minus=>"-".into(),Token::Star=>"*".into(),Token::Slash=>"/".into(),Token::Percent=>"%".into(),
        Token::Equal=>"=".into(),Token::Colon=>":".into(),Token::Arrow=>"->".into(),Token::FatArrow=>"=>".into(),Token::EqEq=>"==".into(),Token::Bang=>"!".into(),Token::BangEq=>"!=".into(),
        Token::Less=>"<".into(),Token::LessEq=>"<=".into(),Token::Greater=>">".into(),Token::GreaterEq=>">=".into(),Token::AndAnd=>"&&".into(),Token::OrOr=>"||".into(),
        Token::LParen=>"(".into(),Token::RParen=>")".into(),Token::LBrace=>"{".into(),Token::RBrace=>"}".into(),Token::LBracket=>"[".into(),Token::RBracket=>"]".into(),
        Token::Comma=>",".into(),Token::Dot=>".".into(),Token::Newline=>"\n".into(),Token::Eof=>String::new()
    }
}
fn contains_line_comment(source:&str)->bool{
    let mut quoted=false; let mut escaped=false; let chars:Vec<char>=source.chars().collect(); let mut i=0;
    while i<chars.len(){
        let ch=chars[i];
        if quoted {
            if escaped { escaped=false; }
            else if ch=='\\' { escaped=true; }
            else if ch=='"' { quoted=false; }
        } else if ch=='"' { quoted=true; }
        else if ch=='/' && chars.get(i+1)==Some(&'/') { return true; }
        i+=1;
    }
    false
}
fn format_source(source:&str)->Result<String,String>{
    if contains_line_comment(source){return Err("formatter refuses files containing // comments because comment-preserving formatting is not yet supported; source was not changed".into());}
    let tokens=lex(source)?; let mut out=String::new(); let mut indent=0usize; let mut line_start=true;
    let mut previous:Option<Token>=None;
    fn write_indent(out:&mut String,indent:usize,line_start:&mut bool){if *line_start{out.push_str(&"    ".repeat(indent));*line_start=false;}}
    fn space(out:&mut String){if !out.ends_with(' ') && !out.ends_with('\n'){out.push(' ');}}
    for token in tokens {
        if token==Token::Eof {break;}
        match &token {
            Token::Newline=>{while out.ends_with(' '){out.pop();}if !out.ends_with('\n'){out.push('\n');}line_start=true;}
            Token::LBrace=>{space(&mut out);write_indent(&mut out,indent,&mut line_start);out.push('{');out.push('\n');indent+=1;line_start=true;}
            Token::RBrace=>{while out.ends_with(' '){out.pop();}if !line_start&&!out.ends_with('\n'){out.push('\n');}indent=indent.saturating_sub(1);write_indent(&mut out,indent,&mut line_start);out.push('}');out.push('\n');line_start=true;}
            Token::Comma=>{write_indent(&mut out,indent,&mut line_start);out.push(',');out.push(' ');}
            Token::Dot=>{write_indent(&mut out,indent,&mut line_start);while out.ends_with(' '){out.pop();}out.push('.');}
            Token::RParen|Token::RBracket=>{while out.ends_with(' '){out.pop();}write_indent(&mut out,indent,&mut line_start);out.push_str(&token_text(&token));}
            Token::LParen|Token::LBracket=>{write_indent(&mut out,indent,&mut line_start);out.push_str(&token_text(&token));}
            Token::Colon=>{while out.ends_with(' '){out.pop();}write_indent(&mut out,indent,&mut line_start);out.push_str(": ");}
            Token::FatArrow|Token::Arrow|Token::Equal|Token::EqEq|Token::BangEq|Token::Less|Token::LessEq|Token::Greater|Token::GreaterEq|Token::Plus|Token::Minus|Token::Star|Token::Slash|Token::Percent|Token::AndAnd|Token::OrOr=>{
                space(&mut out);write_indent(&mut out,indent,&mut line_start);out.push_str(&token_text(&token));out.push(' ');
            }
            _=>{let needs_space=matches!(previous.as_ref(),Some(Token::Ident(_)|Token::Number(_)|Token::String(_)|Token::RParen|Token::RBracket)) && matches!(&token,Token::Ident(_)|Token::Number(_)|Token::String(_));
                if needs_space{space(&mut out);}write_indent(&mut out,indent,&mut line_start);out.push_str(&token_text(&token));}
        }
        previous=Some(token);
    }
    while out.ends_with(' ') || out.ends_with('\n'){out.pop();}
    out.push('\n'); Ok(out)
}
fn format_file(path:&str,check:bool)->Result<(),String>{
    let source=fs::read_to_string(path).map_err(|e|format!("cannot read {path}: {e}"))?;
    let formatted=format_source(&source)?;
    if check {if source==formatted{println!("Formatted: {path}");Ok(())}else{Err(format!("{path} is not formatted; run vyron fmt {path}"))}}
    else {fs::write(path,formatted).map_err(|e|format!("cannot write {path}: {e}"))?;println!("Formatted: {path}");Ok(())}
}

fn run_source(src:&str)->Result<Vec<String>,String>{
    let tokens=lex(src)?;let mut p=Parser{t:tokens,p:0};let ast=p.program()?;
    let mut vm=Vm::new();match vm.exec(&ast)? { Flow::Next|Flow::Return(_)=>{},Flow::Break=>return Err("break used outside a loop".into()),Flow::Continue=>return Err("continue used outside a loop".into()) } if vm.functions.contains_key("main"){vm.eval(&Expr::Call("main".into(),Vec::new()))?;}Ok(vm.output)
}
fn load_project(path:&Path,visited:&mut HashSet<PathBuf>,stack:&mut Vec<PathBuf>)->Result<Vec<Stmt>,String>{
    let full=fs::canonicalize(path).map_err(|e|format!("cannot resolve module {}: {e}",path.display()))?;
    if stack.contains(&full){return Err(format!("module import cycle detected at {}",full.display()));}
    if visited.contains(&full){return Ok(Vec::new());}
    stack.push(full.clone());
    let source=fs::read_to_string(&full).map_err(|e|format!("cannot read module {}: {e}",full.display()))?;
    let tokens=lex(&source).map_err(|e|format!("{}: {e}",full.display()))?;
    let mut parser=Parser{t:tokens,p:0};let statements=parser.program().map_err(|e|format!("{}: {e}",full.display()))?;
    let mut output=Vec::new();
    for statement in statements{if let Stmt::Import(relative)=statement{let child=full.parent().unwrap_or(Path::new(".")).join(relative);output.extend(load_project(&child,visited,stack)?);}else{output.push(statement);}}
    stack.pop();visited.insert(full);Ok(output)
}
fn run_file(path:&str)->Result<(),String>{
    let ast=load_project(Path::new(path),&mut HashSet::new(),&mut Vec::new())?;
    static_check(&ast)?;
    let mut vm=Vm::new();match vm.exec(&ast)?{Flow::Next|Flow::Return(_)=>{},Flow::Break=>return Err("break used outside a loop".into()),Flow::Continue=>return Err("continue used outside a loop".into())}
    if vm.functions.contains_key("main"){vm.eval(&Expr::Call("main".into(),Vec::new()))?;}
    for line in vm.output{println!("{line}");}Ok(())
}

type StaticFunction = (Vec<Option<String>>, Option<String>);
fn static_expr_type(e:&Expr, env:&HashMap<String,String>, returns:&HashMap<String,String>)->Option<String>{
    match e {
        Expr::Int(_)=>Some("int".into()), Expr::Str(_)=>Some("string".into()), Expr::Bool(_)=>Some("bool".into()),
        Expr::Var(n)=>env.get(n).filter(|t|t.as_str()!="unknown").cloned(),
        Expr::Array(_)=>Some("array".into()),
        Expr::Unary(Token::Minus,x)=>if static_expr_type(x,env,returns).as_deref()==Some("int"){Some("int".into())}else{None},
        Expr::Unary(Token::Bang,x)=>if static_expr_type(x,env,returns).as_deref()==Some("bool"){Some("bool".into())}else{None},
        Expr::Binary(a,op,b)=>{
            let x=static_expr_type(a,env,returns)?; let y=static_expr_type(b,env,returns)?;
            match op {
                Token::AndAnd|Token::OrOr if x=="bool"&&y=="bool"=>Some("bool".into()),
                Token::Plus if x=="int"&&y=="int"=>Some("int".into()),
                Token::Plus=>Some("string".into()),
                Token::Minus|Token::Star|Token::Slash|Token::Percent if x=="int"&&y=="int"=>Some("int".into()),
                Token::EqEq|Token::BangEq=>Some("bool".into()),
                Token::Less|Token::LessEq|Token::Greater|Token::GreaterEq if x==y&&(x=="int"||x=="string")=>Some("bool".into()),
                _=>None
            }
        },
        Expr::Call(n,_)=>returns.get(n).cloned(),
        Expr::Index(_,_)=>None,
        Expr::Field(_,_)=>None,
    }
}
fn static_validate_expr(e:&Expr,env:&HashMap<String,String>,returns:&HashMap<String,String>,functions:&HashMap<String,StaticFunction>)->Result<(),String>{
    match e {
        Expr::Unary(op,x)=>{
            static_validate_expr(x,env,returns,functions)?;
            if let Some(t)=static_expr_type(x,env,returns){
                let valid=match op{Token::Minus=>t=="int",Token::Bang=>t=="bool",_=>true};
                if !valid{return Err(format!("static type error: unary operator requires {}, found {t}",if op==&Token::Minus{"int"}else{"bool"}));}
            }
        }
        Expr::Binary(a,op,b)=>{
            static_validate_expr(a,env,returns,functions)?;static_validate_expr(b,env,returns,functions)?;
            if let (Some(x),Some(y))=(static_expr_type(a,env,returns),static_expr_type(b,env,returns)){
                let valid=match op{
                    Token::AndAnd|Token::OrOr=>x=="bool"&&y=="bool",
                    Token::Minus|Token::Star|Token::Slash|Token::Percent=>x=="int"&&y=="int",
                    Token::Less|Token::LessEq|Token::Greater|Token::GreaterEq=>x==y&&(x=="int"||x=="string"),
                    _=>true
                };
                if !valid{return Err(format!("static type error: operator {op:?} does not accept {x} and {y}"));}
            }
        }
        Expr::Call(name,args)=>{
            for arg in args{static_validate_expr(arg,env,returns,functions)?;}
            if let Some((params,_))=functions.get(name){
                if args.len()!=params.len(){return Err(format!("static type error: function or constructor '{name}' expects {} arguments, found {}",params.len(),args.len()));}
                for (index,(arg,expected)) in args.iter().zip(params).enumerate(){
                    if let (Some(want),Some(got))=(expected.as_deref(),static_expr_type(arg,env,returns).as_deref()){
                        if want!=got{return Err(format!("static type error: argument {} of '{name}' expects {want}, found {got}",index+1));}
                    }
                }
            }else{
                let known=["print","str","upper","lower","trim","reverse","len","push","pop","abs","type_of","is_empty","starts_with","ends_with","split","join","min","max","contains","replace","assert","range"];
                if !known.contains(&name.as_str()){return Err(format!("static type error: unknown function or constructor '{name}'"));}
                let expected:Vec<Option<&str>>=match name.as_str(){
                    "print"|"str"|"upper"|"lower"|"trim"|"reverse"|"len"|"pop"|"abs"|"type_of"|"is_empty"=>vec![None],
                    "starts_with"|"ends_with"|"split"|"join"|"min"|"max"|"contains"|"push"=>vec![None,None],
                    "replace"=>vec![None,None,None],
                    "assert"=>if args.len()==1{vec![Some("bool")]}else if args.len()==2{vec![Some("bool"),None]}else{Vec::new()},
                    "range"=>if args.len()==1{vec![Some("int")]}else if args.len()==2{vec![Some("int"),Some("int")]}else{Vec::new()},
                    _=>Vec::new()
                };
                let valid_arity=match name.as_str(){"range"|"assert"=>args.len()==1||args.len()==2,"replace"=>args.len()==3,"starts_with"|"ends_with"|"split"|"join"|"min"|"max"|"contains"|"push"=>args.len()==2,_=>args.len()==1};
                if !valid_arity{return Err(format!("static type error: invalid argument count {} for built-in '{name}'",args.len()));}
                for (index,(arg,want)) in args.iter().zip(expected).enumerate(){
                    if let (Some(want),Some(got))=(want,static_expr_type(arg,env,returns).as_deref()){
                        if want!=got{return Err(format!("static type error: argument {} of '{name}' expects {want}, found {got}",index+1));}
                    }
                }
                let allowed_types:Vec<Vec<&str>>=match name.as_str(){
                    "upper"|"lower"|"trim"|"reverse"=>vec![vec!["string"]],
                    "starts_with"|"ends_with"|"split"=>vec![vec!["string"],vec!["string"]],
                    "replace"=>vec![vec!["string"],vec!["string"],vec!["string"]],
                    "join"=>vec![vec!["array"],vec!["string"]],
                    "min"|"max"=>vec![vec!["int"],vec!["int"]],
                    "abs"=>vec![vec!["int"]],
                    "pop"=>vec![vec!["array"]],
                    "push"=>vec![vec!["array"],vec![]],
                    "len"|"is_empty"=>vec![vec!["string","array"]],
                    "contains"=>vec![vec!["array"],vec![]],
                    _=>Vec::new()
                };
                for (index,(arg,allowed)) in args.iter().zip(allowed_types).enumerate(){
                    if let Some(got)=static_expr_type(arg,env,returns){
                        if !allowed.is_empty()&&!allowed.contains(&got.as_str()){
                            return Err(format!("static type error: argument {} of '{name}' does not accept {got}",index+1));
                        }
                    }
                }
            }
        }
        Expr::Array(items)=>for item in items{static_validate_expr(item,env,returns,functions)?;},
        Expr::Index(a,i)=>{static_validate_expr(a,env,returns,functions)?;static_validate_expr(i,env,returns,functions)?;if let Some(t)=static_expr_type(a,env,returns){if t!="array"{return Err(format!("static type error: indexing requires array, found {t}"));}}if let Some(t)=static_expr_type(i,env,returns){if t!="int"{return Err(format!("static type error: array index must be int, found {t}"));}}}
        Expr::Field(a,_)=>static_validate_expr(a,env,returns,functions)?,
        Expr::Var(name)=>{if !env.contains_key(name){return Err(format!("static type error: unknown variable '{name}'"));}},
        Expr::Int(_)|Expr::Str(_)|Expr::Bool(_)=>{},
    }
    Ok(())
}
fn static_check_stmts(stmts:&[Stmt],env:&mut HashMap<String,String>,returns:&HashMap<String,String>,functions:&HashMap<String,StaticFunction>,expected_return:Option<&str>)->Result<(),String>{
    for stmt in stmts{
        match stmt{
            Stmt::Let(n,e,_,annotation)=>{
                static_validate_expr(e,env,returns,functions)?;
                let actual=static_expr_type(e,env,returns);
                if let (Some(want),Some(got))=(annotation.as_deref(),actual.as_deref()){if want!=got{return Err(format!("static type error: binding '{n}' expects {want}, initializer is {got}"));}}
                env.insert(n.clone(),annotation.clone().or(actual).unwrap_or_else(||"unknown".into()));
            }
            Stmt::Assign(n,e)=>{
                if !env.contains_key(n){return Err(format!("static type error: assignment to unknown variable '{n}'"));}
                static_validate_expr(e,env,returns,functions)?;
                if let (Some(want),Some(got))=(env.get(n).filter(|t|t.as_str()!="unknown"),static_expr_type(e,env,returns)){if want!=&got{return Err(format!("static type error: assignment to '{n}' expects {want}, value is {got}"));}}
            }
            Stmt::If(c,a,b)=>{
                static_validate_expr(c,env,returns,functions)?;
                if let Some(t)=static_expr_type(c,env,returns){if t!="bool"{return Err(format!("static type error: condition must be bool, found {t}"));}}
                let mut left=env.clone();static_check_stmts(a,&mut left,returns,functions,expected_return)?;
                let mut right=env.clone();static_check_stmts(b,&mut right,returns,functions,expected_return)?;
            }
            Stmt::While(c,body)=>{
                static_validate_expr(c,env,returns,functions)?;
                if let Some(t)=static_expr_type(c,env,returns){if t!="bool"{return Err(format!("static type error: condition must be bool, found {t}"));}}
                let mut nested=env.clone();static_check_stmts(body,&mut nested,returns,functions,expected_return)?;
            }
            Stmt::For(name,iter,body)=>{
                static_validate_expr(iter,env,returns,functions)?;
                if let Some(t)=static_expr_type(iter,env,returns){if t!="array"{return Err(format!("static type error: for loop requires array, found {t}"));}}
                let mut nested=env.clone();nested.insert(name.clone(),"unknown".into());static_check_stmts(body,&mut nested,returns,functions,expected_return)?;
            }
            Stmt::Return(value)=>{
                let actual=match value{Some(expr)=>{static_validate_expr(expr,env,returns,functions)?;static_expr_type(expr,env,returns)},None=>Some("unit".into())};
                if let (Some(want),Some(actual))=(expected_return,actual){if want!=actual{return Err(format!("static type error: function returns {actual}, declared {want}"));}}
            }
            Stmt::Match(value,arms)=>{
                static_validate_expr(value,env,returns,functions)?;
                for (_,body) in arms{let mut nested=env.clone();static_check_stmts(body,&mut nested,returns,functions,expected_return)?;}
            }
            Stmt::Expr(e)=>static_validate_expr(e,env,returns,functions)?,
            Stmt::IndexAssign(a,i,v)=>{
                static_validate_expr(a,env,returns,functions)?;static_validate_expr(i,env,returns,functions)?;static_validate_expr(v,env,returns,functions)?;
                if let Some(t)=static_expr_type(i,env,returns){if t!="int"{return Err(format!("static type error: array index must be int, found {t}"));}}
                if let Some(t)=static_expr_type(a,env,returns){if t!="array"{return Err(format!("static type error: indexed assignment requires array, found {t}"));}}
            }
            Stmt::FieldAssign(a,_,v)=>{static_validate_expr(a,env,returns,functions)?;static_validate_expr(v,env,returns,functions)?;}
            Stmt::Function(_,_,_,_)|Stmt::Struct(_,_)|Stmt::Enum(_,_)|Stmt::Import(_)|Stmt::Break|Stmt::Continue=>{},
        }
    }
    Ok(())
}
fn static_check(program:&[Stmt])->Result<(),String>{
    let mut returns=HashMap::new();let mut functions:HashMap<String,StaticFunction>=HashMap::new();
    for (name,ret) in [("print","unit"),("push","unit"),("str","string"),("upper","string"),("lower","string"),("trim","string"),("reverse","string"),("is_empty","bool"),("starts_with","bool"),("ends_with","bool"),("replace","string"),("split","array"),("join","string"),("assert","unit"),("abs","int"),("min","int"),("max","int"),("len","int"),("range","array"),("type_of","string"),("contains","bool")]{returns.insert(name.to_string(),ret.to_string());}
    let mut declarations=HashSet::new();
    for stmt in program{
        let name=match stmt{Stmt::Function(n,_,_,_)|Stmt::Struct(n,_)|Stmt::Enum(n,_)=>Some(n),_=>None};
        if let Some(name)=name{if !declarations.insert(name.clone()){return Err(format!("static type error: duplicate top-level declaration '{name}'"));}}
        if let Stmt::Function(name,params,ret,_)=stmt{
            if params.iter().map(|(n,_)|n).collect::<HashSet<_>>().len()!=params.len(){return Err(format!("static type error: function '{name}' has duplicate parameter names"));}
            functions.insert(name.clone(),(params.iter().map(|(_,t)|t.clone()).collect(),ret.clone()));
            if let Some(t)=ret{returns.insert(name.clone(),t.clone());}
        } else if let Stmt::Struct(name,fields)=stmt {
            functions.insert(name.clone(),(fields.iter().map(|(_,t)|t.clone()).collect(),Some("struct".into())));
            returns.insert(name.clone(),"struct".into());
        }
    }
    let mut globals=HashMap::new();
    static_check_stmts(program,&mut globals,&returns,&functions,None)?;
    for stmt in program{
        if let Stmt::Function(name,params,ret,body)=stmt{
            let mut local=globals.clone();
            for (param,ty) in params{local.insert(param.clone(),ty.clone().unwrap_or_else(||"unknown".into()));}
            static_check_stmts(body,&mut local,&returns,&functions,ret.as_deref()).map_err(|e|format!("in function '{name}': {e}"))?;
        }
    }
    Ok(())
}

fn check_file(path:&str)->Result<(),String>{let ast=load_project(Path::new(path),&mut HashSet::new(),&mut Vec::new())?;static_check(&ast)?;println!("Syntax, imports and statically decidable types validated: {path}");Ok(())}

fn c_ident(name:&str)->String{format!("vyron_fn_{}",name)}
fn c_expr(e:&Expr)->Result<String,String>{
    Ok(match e{
        Expr::Int(n)=>n.to_string(),Expr::Bool(b)=>if *b{"1".into()}else{"0".into()},
        Expr::Var(n)=>format!("v_{n}"),
        Expr::Unary(op,x)=>if op==&Token::Minus{format!("vyron_neg({})",c_expr(x)?)}else if op==&Token::Bang{format!("(!{})",c_expr(x)?)}else{return Err("native C backend: unsupported unary operator".into())},
        Expr::Binary(a,op,b)=>{
            let symbol=match op{Token::Plus=>"vyron_add",Token::Minus=>"vyron_sub",Token::Star=>"vyron_mul",Token::Slash=>"vyron_div",Token::Percent=>"vyron_mod",Token::EqEq=>"==",Token::BangEq=>"!=",Token::Less=>"<",Token::LessEq=>"<=",Token::Greater=>">",Token::GreaterEq=>">=",Token::AndAnd=>"&&",Token::OrOr=>"||",_=>return Err("native C backend: unsupported binary operator".into())};
            if matches!(op,Token::Plus|Token::Minus|Token::Star|Token::Slash|Token::Percent){format!("{symbol}({}, {})",c_expr(a)?,c_expr(b)?)}else{format!("({} {symbol} {})",c_expr(a)?,c_expr(b)?)}
        }
        Expr::Call(name,_) if name=="print"=>return Err("native C backend: print is supported only as a statement".into()),
        Expr::Call(name,args)=>{
            let args=args.iter().map(c_expr).collect::<Result<Vec<_>,_>>()?;
            format!("{}({})",c_ident(name),args.join(", "))
        }
        _=>return Err("native C backend supports only integer/boolean expressions, variables, operators and function calls".into())
    })
}
fn c_stmt(stmt:&Stmt,out:&mut String,indent:usize,env:&mut HashMap<String,String>,returns:&HashMap<String,String>)->Result<(),String>{
    let pad="    ".repeat(indent);
    match stmt{
        Stmt::Let(name,value,_,annotation)=>{
            let ty=annotation.clone().or_else(||static_expr_type(value,env,returns)).unwrap_or_else(||"unknown".into());
            if ty!="int"&&ty!="bool"{return Err(format!("native C backend: binding '{name}' has unsupported or unknown type '{ty}' (only int and bool are supported)"));}
            let expr=c_expr(value)?;
            out.push_str(&format!("{pad}int64_t v_{name} = {expr};\n"));env.insert(name.clone(),ty);
        }
        Stmt::Assign(name,value)=>{
            if !env.contains_key(name){return Err(format!("native C backend: unknown local '{name}'"));}
            out.push_str(&format!("{pad}v_{name} = {};\n",c_expr(value)?));
        }
        Stmt::Expr(Expr::Call(name,args)) if name=="print"=>{
            if args.len()!=1{return Err("native C backend: print expects one argument".into());}
            let ty=static_expr_type(&args[0],env,returns).unwrap_or_default();
            if ty=="bool"{out.push_str(&format!("{pad}printf(\"%s\\n\", ({}) ? \"true\" : \"false\");\\n",c_expr(&args[0])?));}
            else{out.push_str(&format!("{pad}printf(\"%lld\\n\", (long long)({}));\\n",c_expr(&args[0])?));}
        }
        Stmt::Expr(expr)=>{out.push_str(&format!("{pad}(void)({});\n",c_expr(expr)?));}
        Stmt::Return(value)=>{
            if let Some(value)=value{out.push_str(&format!("{pad}return {};\n",c_expr(value)?));}else{out.push_str(&format!("{pad}return 0;\n"));}
        }
        Stmt::If(cond,yes,no)=>{
            out.push_str(&format!("{pad}if ({}) {{\n",c_expr(cond)?));
            let mut yes_env=env.clone();for s in yes{c_stmt(s,out,indent+1,&mut yes_env,returns)?;}
            out.push_str(&format!("{pad}}}"));
            if !no.is_empty(){out.push_str(" else {\n");let mut no_env=env.clone();for s in no{c_stmt(s,out,indent+1,&mut no_env,returns)?;}out.push_str(&format!("{pad}}}"));}
            out.push('\n');
        }
        Stmt::While(cond,body)=>{
            out.push_str(&format!("{pad}while ({}) {{\n",c_expr(cond)?));
            let mut nested=env.clone();for s in body{c_stmt(s,out,indent+1,&mut nested,returns)?;}
            out.push_str(&format!("{pad}}}\n"));
        }
        Stmt::Break=>out.push_str(&format!("{pad}break;\n")),
        Stmt::Continue=>out.push_str(&format!("{pad}continue;\n")),
        _=>return Err("native C backend supports functions, int/bool locals, assignments, calls, print, if/else, while, break, continue and return; arrays, strings, structs, enums, imports and for-in are not supported".into())
    }
    Ok(())
}
fn generate_c(ast:&[Stmt])->Result<String,String>{
    let mut functions=Vec::new();let mut returns=HashMap::new();
    for stmt in ast{match stmt{
        Stmt::Function(name,params,ret,body)=>{
            if functions.iter().any(|entry|entry.0.as_str()==name.as_str()){return Err(format!("native C backend: duplicate function '{name}'"));}
            let ret=ret.clone().unwrap_or_else(||"unit".into());
            if ret!="unit"&&ret!="int"&&ret!="bool"{return Err(format!("native C backend: function '{name}' return type '{ret}' is unsupported"));}
            for (p,t) in params{if !matches!(t.as_deref(),Some("int")|Some("bool")){return Err(format!("native C backend: parameter '{p}' in '{name}' must have an explicit int or bool type"));}}
            returns.insert(name.clone(),ret.clone());functions.push((name.clone(),params.clone(),Some(ret),body.clone()));
        }
        Stmt::Import(_)=>return Err("native C backend: imports must be resolved before compilation".into()),
        _=>return Err("native C backend: top-level statements must be function declarations".into())
    }}
    if !functions.iter().any(|(n,_,_,_)|n=="main"){return Err("native C backend: source must define fn main()".into());}
    let mut c=String::from("#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n\nstatic void vyron_fail(void) { fputs(\"VYRON runtime arithmetic error\\n\", stderr); exit(70); }\nstatic int64_t vyron_add(int64_t a,int64_t b) { if ((b>0 && a>INT64_MAX-b)||(b<0 && a<INT64_MIN-b)) vyron_fail(); return a+b; }\nstatic int64_t vyron_sub(int64_t a,int64_t b) { if ((b<0 && a>INT64_MAX+b)||(b>0 && a<INT64_MIN+b)) vyron_fail(); return a-b; }\nstatic int64_t vyron_mul(int64_t a,int64_t b) { if (a>0 ? (b>0 ? a>INT64_MAX/b : b<INT64_MIN/a) : (a<0 ? (b>0 ? a<INT64_MIN/b : (b<0 && a<INT64_MAX/b)) : 0)) vyron_fail(); return a*b; }\nstatic int64_t vyron_div(int64_t a,int64_t b) { if (!b || (a==INT64_MIN && b==-1)) vyron_fail(); return a/b; }\nstatic int64_t vyron_mod(int64_t a,int64_t b) { if (!b || (a==INT64_MIN && b==-1)) vyron_fail(); return a%b; }\nstatic int64_t vyron_neg(int64_t a) { if (a==INT64_MIN) vyron_fail(); return -a; }\n\n");
    for (name,params,ret,_) in &functions{
        let cparams=if params.is_empty(){"void".into()}else{params.iter().map(|(n,_)|format!("int64_t v_{n}")).collect::<Vec<_>>().join(", ")};
        let r="int64_t";
        c.push_str(&format!("static {r} {}({cparams});\n",c_ident(name)));
    }
    c.push('\n');
    for (name,params,ret,body) in &functions{
        let cparams=if params.is_empty(){"void".into()}else{params.iter().map(|(n,_)|format!("int64_t v_{n}")).collect::<Vec<_>>().join(", ")};
        c.push_str(&format!("static int64_t {}({cparams}) {{\n",c_ident(name)));
        let mut env=HashMap::new();for (n,t) in params{env.insert(n.clone(),t.clone().unwrap_or_default());}
        for stmt in body{c_stmt(stmt,&mut c,1,&mut env,&returns)?;}
        c.push_str("    return 0;\n");
        c.push_str("}\n\n");
    }
    c.push_str("int main(void) { ");
    let main=functions.iter().find(|(n,_,_,_)|n=="main").unwrap();
    if !main.1.is_empty(){return Err("native C backend: fn main must not accept parameters".into());}
    c.push_str(&format!("(void){}(); ",c_ident("main")));
    c.push_str("return 0; }\n");
    Ok(c)
}
fn load_ast(path:&str)->Result<Vec<Stmt>,String>{
    let ast=load_project(Path::new(path),&mut HashSet::new(),&mut Vec::new())?;
    static_check(&ast)?;Ok(ast)
}
fn emit_c_file(source:&str,output:&str)->Result<(),String>{
    let ast=load_ast(source)?;let c=generate_c(&ast)?;
    fs::write(output,c).map_err(|e|format!("cannot write C output {output}: {e}"))?;
    println!("Generated C source: {output}");Ok(())
}
fn build_native(source:&str,output:Option<&str>)->Result<(),String>{
    let ast=load_ast(source)?;let c=generate_c(&ast)?;
    let out=PathBuf::from(output.unwrap_or(if cfg!(windows){"a.exe"}else{"a.out"}));
    let c_path=out.with_extension("vyron.c");
    fs::write(&c_path,&c).map_err(|e|format!("cannot write generated C source {}: {e}",c_path.display()))?;
    let mut candidates=if cfg!(windows){vec!["cl","clang","gcc"]}else{vec!["cc","clang","gcc"]};
    let compiler=candidates.drain(..).find(|name|{
        if cfg!(windows)&&*name=="cl"{return process::Command::new("where").arg(name).output().map(|x|x.status.success()).unwrap_or(false);}
        process::Command::new(name).arg("--version").output().map(|x|x.status.success()).unwrap_or(false)
    }).ok_or("no supported C compiler found (install MSVC cl, clang, gcc or cc)")?;
    let status=if cfg!(windows)&&compiler=="cl"{
        process::Command::new(compiler).arg("/nologo").arg("/O2").arg(format!("/Fe:{}",out.display())).arg(&c_path).status()
    }else{
        process::Command::new(compiler).arg("-std=c11").arg("-O2").arg(&c_path).arg("-o").arg(&out).status()
    }.map_err(|e|format!("cannot start C compiler '{compiler}': {e}"))?;
    if !status.success(){return Err(format!("C compiler '{compiler}' failed; generated source retained at {}",c_path.display()));}
    println!("Built native executable: {}",out.display());
    println!("Generated C source: {}",c_path.display());Ok(())
}

fn usage(){println!("VYRON 0.18.0 — native compiler foundation\n\nUSAGE:\n  vyron run <file.vy>\n  vyron build <file.vy> [-o output]\n  vyron emit-c <file.vy> [-o output.c]\n  vyron check <file.vy>\n  vyron ir <file.vy>\n  vyron ir --check <file.vy>\n  vyron ir --optimize <file.vy>\n  vyron cfg <file.vy>\n  vyron fmt <file.vy>\n  vyron fmt --check <file.vy>\n  vyron repl\n  vyron version\n  vyron help\n\nFEATURES: typed bindings and function signatures, structs, enums, pattern matching and local modules, type inference, functions, arrays, for/while, break/continue, range, if/else, booleans, arithmetic, comparisons");}
fn repl(){
    use std::io::{self,Write};let stdin=io::stdin();let mut vm=Vm::new();
    println!("VYRON 0.18.0 REPL — type :quit to exit");
    loop{print!("vy> ");let _=io::stdout().flush();let mut line=String::new();if stdin.read_line(&mut line).unwrap_or(0)==0{break;}let s=line.trim();if s==":quit"{break;}
        match lex(s).and_then(|t|{let mut p=Parser{t,p:0};let a=p.program()?;match vm.exec(&a)? { Flow::Next|Flow::Return(_)=>Ok(()),Flow::Break=>Err("break used outside a loop".into()),Flow::Continue=>Err("continue used outside a loop".into()) }}){Ok(())=>{for o in vm.output.drain(..){println!("{o}");}},Err(e)=>eprintln!("error: {e}")}}
}

#[derive(Clone, Debug, PartialEq)]
enum IrType { Unit, Int, String, Bool, Array, Struct(String), Enum(String), Unknown }
impl IrType {
    fn from_name(name: Option<&str>) -> Self { match name { Some("unit")=>Self::Unit,Some("int")=>Self::Int,Some("string")=>Self::String,Some("bool")=>Self::Bool,Some("array")=>Self::Array,_=>Self::Unknown } }
}
#[derive(Clone, Debug)]
struct IrExpr { ty: IrType, kind: IrExprKind }
#[derive(Clone, Debug)]
enum IrExprKind {
    Int(i64), String(String), Bool(bool), Variable(String),
    Unary { op: String, value: Box<IrExpr> },
    Binary { op: String, left: Box<IrExpr>, right: Box<IrExpr> },
    Call { name: String, args: Vec<IrExpr> },
    Array(Vec<IrExpr>), Index { array: Box<IrExpr>, index: Box<IrExpr> },
    Field { object: Box<IrExpr>, name: String },
}
#[derive(Clone, Debug)]
enum IrStmt {
    Let { name: String, ty: IrType, mutable: bool, value: IrExpr },
    Assign { name: String, value: IrExpr },
    IndexAssign { array: IrExpr, index: IrExpr, value: IrExpr },
    FieldAssign { object: IrExpr, field: String, value: IrExpr },
    Evaluate(IrExpr), Return(Option<IrExpr>),
    If { condition: IrExpr, then_body: Vec<IrStmt>, else_body: Vec<IrStmt> },
    While { condition: IrExpr, body: Vec<IrStmt> },
    For { name: String, iterable: IrExpr, body: Vec<IrStmt> },
    Break, Continue,
    Function { name: String, params: Vec<(String,IrType)>, return_type: IrType, body: Vec<IrStmt> },
    Struct { name: String, fields: Vec<(String,IrType)> },
    Enum { name: String, variants: Vec<String> },
    Match { value: IrExpr, arms: Vec<(String,Vec<IrStmt>)> },
}
#[derive(Clone, Debug, Default)]
struct IrModule { statements: Vec<IrStmt> }

fn ir_type_name(ty: &IrType) -> String { match ty {
    IrType::Unit=>"unit".into(),IrType::Int=>"int".into(),IrType::String=>"string".into(),
    IrType::Bool=>"bool".into(),IrType::Array=>"array".into(),IrType::Struct(n)=>format!("struct {n}"),
    IrType::Enum(n)=>format!("enum {n}"),IrType::Unknown=>"unknown".into()
}}
fn ir_expr_type(expr: &Expr, env: &HashMap<String,IrType>, returns: &HashMap<String,IrType>, structs: &HashMap<String,Vec<(String,Option<String>)>>, enums: &HashSet<String>) -> Result<IrExpr,String> {
    let (kind,ty)=match expr {
        Expr::Int(n)=>(IrExprKind::Int(*n),IrType::Int),
        Expr::Str(s)=>(IrExprKind::String(s.clone()),IrType::String),
        Expr::Bool(b)=>(IrExprKind::Bool(*b),IrType::Bool),
        Expr::Var(n)=>{
            let ty=env.get(n).cloned().ok_or_else(||format!("IR lowering: unknown variable '{n}'"))?;
            (IrExprKind::Variable(n.clone()),ty)
        }
        Expr::Unary(op,value)=>{
            let value=ir_expr_type(value,env,returns,structs,enums)?;
            let ty=match op {Token::Bang=>IrType::Bool,Token::Minus=>IrType::Int,_=>IrType::Unknown};
            (IrExprKind::Unary{op:format!("{op:?}"),value:Box::new(value)},ty)
        }
        Expr::Binary(left,op,right)=>{
            let left=ir_expr_type(left,env,returns,structs,enums)?;
            let right=ir_expr_type(right,env,returns,structs,enums)?;
            let ty=match op {
                Token::EqEq|Token::BangEq|Token::Less|Token::LessEq|Token::Greater|Token::GreaterEq|Token::AndAnd|Token::OrOr=>IrType::Bool,
                Token::Plus if left.ty==IrType::String||right.ty==IrType::String=>IrType::String,
                Token::Plus|Token::Minus|Token::Star|Token::Slash|Token::Percent=>IrType::Int,
                _=>IrType::Unknown
            };
            (IrExprKind::Binary{op:format!("{op:?}"),left:Box::new(left),right:Box::new(right)},ty)
        }
        Expr::Call(name,args)=>{
            let lowered=args.iter().map(|a|ir_expr_type(a,env,returns,structs,enums)).collect::<Result<Vec<_>,_>>()?;
            let ty=returns.get(name).cloned().or_else(||if structs.contains_key(name){Some(IrType::Struct(name.clone()))}else if enums.contains(name){Some(IrType::Enum(name.clone()))}else{None}).unwrap_or(IrType::Unknown);
            (IrExprKind::Call{name:name.clone(),args:lowered},ty)
        }
        Expr::Array(items)=>{
            let lowered=items.iter().map(|a|ir_expr_type(a,env,returns,structs,enums)).collect::<Result<Vec<_>,_>>()?;
            (IrExprKind::Array(lowered),IrType::Array)
        }
        Expr::Index(array,index)=>{
            let array=ir_expr_type(array,env,returns,structs,enums)?;
            let index=ir_expr_type(index,env,returns,structs,enums)?;
            (IrExprKind::Index{array:Box::new(array),index:Box::new(index)},IrType::Unknown)
        }
        Expr::Field(object,name)=>{
            let object=ir_expr_type(object,env,returns,structs,enums)?;
            (IrExprKind::Field{object:Box::new(object),name:name.clone()},IrType::Unknown)
        }
    };
    Ok(IrExpr{ty,kind})
}
fn lower_ir_block(body:&[Stmt], env:&mut HashMap<String,IrType>, returns:&HashMap<String,IrType>, structs:&HashMap<String,Vec<(String,Option<String>)>>, enums:&HashSet<String>) -> Result<Vec<IrStmt>,String> {
    let mut out=Vec::new();
    for stmt in body {
        match stmt {
            Stmt::Let(name,value,mutable,annotation)=>{
                let value=ir_expr_type(value,env,returns,structs,enums)?;
                let ty=if let Some(t)=annotation{IrType::from_name(Some(t))}else{value.ty.clone()};
                env.insert(name.clone(),ty.clone());
                out.push(IrStmt::Let{name:name.clone(),ty,mutable:*mutable,value});
            }
            Stmt::Assign(name,value)=>{
                let value=ir_expr_type(value,env,returns,structs,enums)?;
                if let Some(expected)=env.get(name){if *expected!=IrType::Unknown&&value.ty!=IrType::Unknown&&*expected!=value.ty{return Err(format!("IR lowering: assignment type mismatch for '{name}'"));}}
                out.push(IrStmt::Assign{name:name.clone(),value});
            }
            Stmt::IndexAssign(a,i,v)=>out.push(IrStmt::IndexAssign{array:ir_expr_type(a,env,returns,structs,enums)?,index:ir_expr_type(i,env,returns,structs,enums)?,value:ir_expr_type(v,env,returns,structs,enums)?}),
            Stmt::FieldAssign(o,n,v)=>out.push(IrStmt::FieldAssign{object:ir_expr_type(o,env,returns,structs,enums)?,field:n.clone(),value:ir_expr_type(v,env,returns,structs,enums)?}),
            Stmt::Expr(e)=>out.push(IrStmt::Evaluate(ir_expr_type(e,env,returns,structs,enums)?)),
            Stmt::Return(value)=>out.push(IrStmt::Return(value.as_ref().map(|v|ir_expr_type(v,env,returns,structs,enums)).transpose()?)),
            Stmt::If(cond,yes,no)=>{
                let condition=ir_expr_type(cond,env,returns,structs,enums)?;
                let mut yes_env=env.clone();let mut no_env=env.clone();
                out.push(IrStmt::If{condition,then_body:lower_ir_block(yes,&mut yes_env,returns,structs,enums)?,else_body:lower_ir_block(no,&mut no_env,returns,structs,enums)?});
            }
            Stmt::While(cond,body)=>{
                let condition=ir_expr_type(cond,env,returns,structs,enums)?;
                let mut nested=env.clone();
                out.push(IrStmt::While{condition,body:lower_ir_block(body,&mut nested,returns,structs,enums)?});
            }
            Stmt::For(name,iter,body)=>{
                let iterable=ir_expr_type(iter,env,returns,structs,enums)?;
                let mut nested=env.clone();nested.insert(name.clone(),IrType::Unknown);
                out.push(IrStmt::For{name:name.clone(),iterable,body:lower_ir_block(body,&mut nested,returns,structs,enums)?});
            }
            Stmt::Break=>out.push(IrStmt::Break),Stmt::Continue=>out.push(IrStmt::Continue),
            Stmt::Function(name,params,ret,body)=>{
                let mut nested=env.clone();
                let lowered_params=params.iter().map(|(n,t)|{let ty=IrType::from_name(t.as_deref());nested.insert(n.clone(),ty.clone());(n.clone(),ty)}).collect();
                let return_type=IrType::from_name(ret.as_deref());
                out.push(IrStmt::Function{name:name.clone(),params:lowered_params,return_type,body:lower_ir_block(body,&mut nested,returns,structs,enums)?});
            }
            Stmt::Struct(name,fields)=>out.push(IrStmt::Struct{name:name.clone(),fields:fields.iter().map(|(n,t)|(n.clone(),IrType::from_name(t.as_deref()))).collect()}),
            Stmt::Enum(name,variants)=>out.push(IrStmt::Enum{name:name.clone(),variants:variants.clone()}),
            Stmt::Match(value,arms)=>{
                let value=ir_expr_type(value,env,returns,structs,enums)?;
                let mut lowered=Vec::new();
                for (pattern,body) in arms{let label=match pattern{Pattern::Wildcard=>"_".into(),Pattern::Variant(t,v)=>format!("{t}.{v}")};let mut nested=env.clone();lowered.push((label,lower_ir_block(body,&mut nested,returns,structs,enums)?));}
                out.push(IrStmt::Match{value,arms:lowered});
            }
            Stmt::Import(path)=>return Err(format!("IR lowering: unresolved import '{path}'")),
        }
    }
    Ok(out)
}
fn lower_to_ir(ast:&[Stmt])->Result<IrModule,String>{
    let mut returns=HashMap::new();let mut structs=HashMap::new();let mut enums=HashSet::new();
    for stmt in ast{match stmt{
        Stmt::Function(n,_,ret,_)=>{returns.insert(n.clone(),IrType::from_name(ret.as_deref()));}
        Stmt::Struct(n,fields)=>{structs.insert(n.clone(),fields.clone());}
        Stmt::Enum(n,_)=>{enums.insert(n.clone());}
        _=>{}
    }}
    let mut env=HashMap::new();
    Ok(IrModule{statements:lower_ir_block(ast,&mut env,&returns,&structs,&enums)?})
}

fn optimize_ir_expr(expr: IrExpr) -> IrExpr {
    let IrExpr { ty, kind } = expr;
    let kind = match kind {
        IrExprKind::Unary { op, value } => {
            let value = optimize_ir_expr(*value);
            match (&*op, &value.kind) {
                ("Minus", IrExprKind::Int(n)) => n.checked_neg().map(IrExprKind::Int).unwrap_or(IrExprKind::Unary { op, value: Box::new(value) }),
                ("Bang", IrExprKind::Bool(b)) => IrExprKind::Bool(!b),
                _ => IrExprKind::Unary { op, value: Box::new(value) },
            }
        }
        IrExprKind::Binary { op, left, right } => {
            let left = optimize_ir_expr(*left); let right = optimize_ir_expr(*right);
            let folded = match (&*op, &left.kind, &right.kind) {
                ("Plus", IrExprKind::Int(a), IrExprKind::Int(b)) => a.checked_add(*b).map(IrExprKind::Int),
                ("Minus", IrExprKind::Int(a), IrExprKind::Int(b)) => a.checked_sub(*b).map(IrExprKind::Int),
                ("Star", IrExprKind::Int(a), IrExprKind::Int(b)) => a.checked_mul(*b).map(IrExprKind::Int),
                ("Slash", IrExprKind::Int(a), IrExprKind::Int(b)) if *b != 0 => a.checked_div(*b).map(IrExprKind::Int),
                ("Percent", IrExprKind::Int(a), IrExprKind::Int(b)) if *b != 0 => a.checked_rem(*b).map(IrExprKind::Int),
                ("EqEq", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a == b)),
                ("BangEq", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a != b)),
                ("Less", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a < b)),
                ("LessEq", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a <= b)),
                ("Greater", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a > b)),
                ("GreaterEq", IrExprKind::Int(a), IrExprKind::Int(b)) => Some(IrExprKind::Bool(a >= b)),
                ("EqEq", IrExprKind::Bool(a), IrExprKind::Bool(b)) => Some(IrExprKind::Bool(a == b)),
                ("BangEq", IrExprKind::Bool(a), IrExprKind::Bool(b)) => Some(IrExprKind::Bool(a != b)),
                ("AndAnd", IrExprKind::Bool(a), IrExprKind::Bool(b)) => Some(IrExprKind::Bool(*a && *b)),
                ("OrOr", IrExprKind::Bool(a), IrExprKind::Bool(b)) => Some(IrExprKind::Bool(*a || *b)),
                _ => None,
            };
            folded.unwrap_or(IrExprKind::Binary { op, left: Box::new(left), right: Box::new(right) })
        }
        IrExprKind::Call { name, args } => IrExprKind::Call { name, args: args.into_iter().map(optimize_ir_expr).collect() },
        IrExprKind::Array(items) => IrExprKind::Array(items.into_iter().map(optimize_ir_expr).collect()),
        IrExprKind::Index { array, index } => IrExprKind::Index { array: Box::new(optimize_ir_expr(*array)), index: Box::new(optimize_ir_expr(*index)) },
        IrExprKind::Field { object, name } => IrExprKind::Field { object: Box::new(optimize_ir_expr(*object)), name },
        leaf => leaf,
    };
    let ty = match &kind { IrExprKind::Int(_) => IrType::Int, IrExprKind::Bool(_) => IrType::Bool, _ => ty };
    IrExpr { ty, kind }
}
fn optimize_ir_block(statements: Vec<IrStmt>) -> Vec<IrStmt> {
    statements.into_iter().map(|stmt| match stmt {
        IrStmt::Let { name, ty, mutable, value } => IrStmt::Let { name, ty, mutable, value: optimize_ir_expr(value) },
        IrStmt::Assign { name, value } => IrStmt::Assign { name, value: optimize_ir_expr(value) },
        IrStmt::IndexAssign { array, index, value } => IrStmt::IndexAssign { array: optimize_ir_expr(array), index: optimize_ir_expr(index), value: optimize_ir_expr(value) },
        IrStmt::FieldAssign { object, field, value } => IrStmt::FieldAssign { object: optimize_ir_expr(object), field, value: optimize_ir_expr(value) },
        IrStmt::Evaluate(value) => IrStmt::Evaluate(optimize_ir_expr(value)),
        IrStmt::Return(value) => IrStmt::Return(value.map(optimize_ir_expr)),
        IrStmt::If { condition, then_body, else_body } => IrStmt::If { condition: optimize_ir_expr(condition), then_body: optimize_ir_block(then_body), else_body: optimize_ir_block(else_body) },
        IrStmt::While { condition, body } => IrStmt::While { condition: optimize_ir_expr(condition), body: optimize_ir_block(body) },
        IrStmt::For { name, iterable, body } => IrStmt::For { name, iterable: optimize_ir_expr(iterable), body: optimize_ir_block(body) },
        IrStmt::Function { name, params, return_type, body } => IrStmt::Function { name, params, return_type, body: optimize_ir_block(body) },
        IrStmt::Match { value, arms } => IrStmt::Match { value: optimize_ir_expr(value), arms: arms.into_iter().map(|(label, body)| (label, optimize_ir_block(body))).collect() },
        other => other,
    }).collect()
}
fn optimize_ir(module: IrModule) -> IrModule { IrModule { statements: optimize_ir_block(module.statements) } }

fn ir_file(path:&str,check_only:bool,optimize:bool)->Result<(),String>{
    let ast=load_project(Path::new(path),&mut HashSet::new(),&mut Vec::new())?;
    static_check(&ast)?;
    let module=lower_to_ir(&ast)?;
    let module=if optimize{optimize_ir(module)}else{module};
    if check_only{println!("IR valid: {path}");}else{println!("VYRON IR v0.17.0{}\n{module:#?}",if optimize{" (optimized)"}else{""});}
    Ok(())
}


#[derive(Clone, Debug)]
enum CfgTerminator {
    Unreachable, Jump(usize),
    Branch { condition: IrExpr, then_block: usize, else_block: usize },
    ForEach { name: String, iterable: IrExpr, body: usize, exit: usize },
    Switch { value: IrExpr, arms: Vec<(String,usize)>, fallback: usize },
    Return(Option<IrExpr>), Stop,
}
#[derive(Clone, Debug)]
struct BasicBlock { id: usize, instructions: Vec<IrStmt>, terminator: CfgTerminator }
#[derive(Clone, Debug)]
struct CfgFunction { name: String, params: Vec<(String,IrType)>, return_type: IrType, entry: usize, blocks: Vec<BasicBlock> }
#[derive(Clone, Debug, Default)]
struct CfgProgram { functions: Vec<CfgFunction> }
struct CfgBuilder { blocks: Vec<BasicBlock>, loops: Vec<(usize,usize)> }
impl CfgBuilder {
    fn new()->Self{Self{blocks:vec![BasicBlock{id:0,instructions:Vec::new(),terminator:CfgTerminator::Unreachable}],loops:Vec::new()}}
    fn new_block(&mut self)->usize{let id=self.blocks.len();self.blocks.push(BasicBlock{id,instructions:Vec::new(),terminator:CfgTerminator::Unreachable});id}
    fn terminate(&mut self,id:usize,term:CfgTerminator){self.blocks[id].terminator=term;}
    fn lower(&mut self,body:&[IrStmt],mut current:Option<usize>)->Result<Option<usize>,String>{
        for stmt in body{
            let Some(id)=current else{break};
            match stmt{
                IrStmt::If{condition,then_body,else_body}=>{
                    let yes=self.new_block();let no=self.new_block();let merge=self.new_block();
                    self.terminate(id,CfgTerminator::Branch{condition:condition.clone(),then_block:yes,else_block:no});
                    if let Some(end)=self.lower(then_body,Some(yes))?{self.terminate(end,CfgTerminator::Jump(merge));}
                    if let Some(end)=self.lower(else_body,Some(no))?{self.terminate(end,CfgTerminator::Jump(merge));}
                    current=Some(merge);
                }
                IrStmt::While{condition,body}=>{
                    let cond=self.new_block();let loop_body=self.new_block();let exit=self.new_block();
                    self.terminate(id,CfgTerminator::Jump(cond));
                    self.terminate(cond,CfgTerminator::Branch{condition:condition.clone(),then_block:loop_body,else_block:exit});
                    self.loops.push((cond,exit));let end=self.lower(body,Some(loop_body))?;self.loops.pop();
                    if let Some(end)=end{self.terminate(end,CfgTerminator::Jump(cond));}current=Some(exit);
                }
                IrStmt::For{name,iterable,body}=>{
                    let loop_body=self.new_block();let exit=self.new_block();
                    self.terminate(id,CfgTerminator::ForEach{name:name.clone(),iterable:iterable.clone(),body:loop_body,exit});
                    self.loops.push((id,exit));let end=self.lower(body,Some(loop_body))?;self.loops.pop();
                    if let Some(end)=end{self.terminate(end,CfgTerminator::Jump(id));}current=Some(exit);
                }
                IrStmt::Match{value,arms}=>{
                    let merge=self.new_block();let mut targets=Vec::new();let mut arm_blocks=Vec::new();let mut fallback=merge;
                    for (label,_) in arms{let target=self.new_block();if label=="_"{fallback=target;}targets.push((label.clone(),target));arm_blocks.push(target);}
                    self.terminate(id,CfgTerminator::Switch{value:value.clone(),arms:targets,fallback});
                    for ((_,body),target) in arms.iter().zip(arm_blocks){if let Some(end)=self.lower(body,Some(target))?{self.terminate(end,CfgTerminator::Jump(merge));}}
                    current=Some(merge);
                }
                IrStmt::Return(value)=>{self.terminate(id,CfgTerminator::Return(value.clone()));current=None;}
                IrStmt::Break=>{let (_,exit)=self.loops.last().copied().ok_or("CFG lowering: break outside loop")?;self.terminate(id,CfgTerminator::Jump(exit));current=None;}
                IrStmt::Continue=>{let (head,_)=self.loops.last().copied().ok_or("CFG lowering: continue outside loop")?;self.terminate(id,CfgTerminator::Jump(head));current=None;}
                _=>{self.blocks[id].instructions.push(stmt.clone());}
            }
        }
        Ok(current)
    }
}
fn validate_cfg_function(function:&CfgFunction)->Result<(),String>{
    let count=function.blocks.len();
    if count==0||function.entry>=count{return Err(format!("CFG '{}': invalid entry block",function.name));}
    for (index,block) in function.blocks.iter().enumerate(){
        if block.id!=index{return Err(format!("CFG '{}': block IDs must be dense and ordered",function.name));}
        let targets:Vec<usize>=match &block.terminator{
            CfgTerminator::Jump(n)=>vec![*n],
            CfgTerminator::Branch{then_block,else_block,..}=>vec![*then_block,*else_block],
            CfgTerminator::ForEach{body,exit,..}=>vec![*body,*exit],
            CfgTerminator::Switch{arms,fallback,..}=>arms.iter().map(|(_,n)|*n).chain(std::iter::once(*fallback)).collect(),
            _=>Vec::new(),
        };
        for target in targets{if target>=count{return Err(format!("CFG '{}': block {} references missing block {target}",function.name,block.id));}}
    }
    Ok(())
}
fn cfg_from_ir(module:&IrModule)->Result<CfgProgram,String>{
    let mut result=CfgProgram::default();let mut top=Vec::new();
    for stmt in &module.statements{
        match stmt{
            IrStmt::Function{name,params,return_type,body}=>{
                let mut b=CfgBuilder::new();let end=b.lower(body,Some(0))?;if let Some(id)=end{b.terminate(id,CfgTerminator::Stop);}
                let f=CfgFunction{name:name.clone(),params:params.clone(),return_type:return_type.clone(),entry:0,blocks:b.blocks};validate_cfg_function(&f)?;result.functions.push(f);
            }
            IrStmt::Struct{..}|IrStmt::Enum{..}=>{},
            other=>top.push(other.clone()),
        }
    }
    if !top.is_empty(){let mut b=CfgBuilder::new();let end=b.lower(&top,Some(0))?;if let Some(id)=end{b.terminate(id,CfgTerminator::Stop);}
        let f=CfgFunction{name:"__vyron_module_init".into(),params:Vec::new(),return_type:IrType::Unit,entry:0,blocks:b.blocks};validate_cfg_function(&f)?;result.functions.insert(0,f);}
    if result.functions.is_empty(){result.functions.push(CfgFunction{name:"main".into(),params:Vec::new(),return_type:IrType::Unit,entry:0,blocks:vec![BasicBlock{id:0,instructions:Vec::new(),terminator:CfgTerminator::Stop}]});}
    let mut names=HashSet::new();for f in &result.functions{if !names.insert(f.name.clone()){return Err(format!("CFG: duplicate function '{}'",f.name));}}
    Ok(result)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum BackendTarget{Native,Wasm}
trait CodegenBackend{
    fn target(&self)->BackendTarget;
    fn emit(&self,program:&CfgProgram)->Result<Vec<u8>,String>;
}
fn cfg_file(path:&str)->Result<(),String>{
    let ast=load_project(Path::new(path),&mut HashSet::new(),&mut Vec::new())?;static_check(&ast)?;
    let ir=lower_to_ir(&ast)?;let cfg=cfg_from_ir(&ir)?;
    println!("VYRON CFG v0.17.0\n{cfg:#?}");Ok(())
}

fn main(){
    let a:Vec<String>=env::args().skip(1).collect();
    let r=match a.as_slice(){
        [c,f] if c=="run"=>run_file(f),\n        [c,f] if c=="build"=>build_native(f,None),\n        [c,f,o,out] if c=="build"&&o=="-o"=>build_native(f,Some(out)),\n        [c,f] if c=="emit-c"=>emit_c_file(f,&format!("{}.c",Path::new(f).file_stem().and_then(|x|x.to_str()).unwrap_or("out"))),\n        [c,f,o,out] if c=="emit-c"&&o=="-o"=>emit_c_file(f,out),
        [c,f] if c=="check"=>check_file(f),
        [c,f] if c=="ir"=>ir_file(f,false,false),
        [c,f] if c=="cfg"=>cfg_file(f),
        [c,flag,f] if c=="ir"&&flag=="--check"=>ir_file(f,true,false),
        [c,flag,f] if c=="ir"&&flag=="--optimize"=>ir_file(f,false,true),
        [c,f] if c=="fmt"=>format_file(f,false),
        [c,flag,f] if c=="fmt"&&flag=="--check"=>format_file(f,true),
        [c] if c=="version"=>{println!("VYRON 0.18.0");Ok(())},
        [c] if c=="repl"=>{repl();Ok(())},
        []=>{usage();Ok(())},[c] if c=="help"=>{usage();Ok(())},
        _=>{usage();Err("invalid command".into())}
    };
    if let Err(e)=r{eprintln!("error: {e}");process::exit(1);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn native_backend_emits_c_for_integer_program(){
        let t=lex("fn add(a: int, b: int) -> int { return a + b }\nfn main() { let answer: int = add(19, 23)\nprint(answer) }").unwrap();
        let mut p=Parser{t,p:0};let ast=p.program().unwrap();static_check(&ast).unwrap();
        let c=generate_c(&ast).unwrap();
        assert!(c.contains("vyron_fn_add"));
        assert!(c.contains("printf"));
        assert!(c.contains("return vyron_add(v_a, v_b)"));
    }
    #[test] fn native_backend_rejects_unsupported_string_program(){
        let t=lex("fn main() { print(\"hello\") }").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();
        assert!(generate_c(&ast).unwrap_err().contains("supports only integer/boolean"));
    }
    #[test] fn failed_function_parameter_binding_restores_scope(){let t=lex("fn typed(value: int) -> int { return value }\nfn good() -> int { return 9 }").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let mut vm=Vm::new();vm.exec(&ast).unwrap();assert!(vm.eval(&Expr::Call("typed".into(),vec![Expr::Str("bad".into())])).is_err());assert_eq!(vm.scopes.len(),1);assert_eq!(vm.eval(&Expr::Call("good".into(),Vec::new())).unwrap(),Value::Int(9));}
    #[test] fn static_checker_rejects_unknown_variable(){let ast={let t=lex("print(missing_value)").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("unknown variable 'missing_value'"));}
    #[test] fn static_checker_allows_untyped_function_parameters(){let ast={let t=lex("fn identity(value) { return value }\nprint(identity(3))").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).is_ok());}
    #[test] fn static_checker_tracks_unknown_expression_bindings(){let ast={let t=lex("let values = [1]\nlet first = values[0]\nprint(first)").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).is_ok());}
    #[test] fn static_checker_rejects_string_indexing(){let ast={let t=lex("let text = \"abc\"\nprint(text[0])").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("indexing requires array"));}
    #[test] fn static_checker_rejects_wrong_builtin_argument(){let ast={let t=lex("abs(\"bad\")").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("does not accept string"));}
    #[test] fn static_checker_validates_struct_constructor(){let ast={let t=lex("struct Point { x: int }\nlet p = Point(\"bad\")").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("argument 1 of 'Point' expects int"));}
    #[test] fn static_checker_rejects_zero_argument_range(){let ast={let t=lex("range()").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("expected one or two"));}
    #[test] fn static_checker_rejects_function_argument_type(){let ast={let t=lex("fn take(x: int) -> int { return x }\ntake(\"wrong\")").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("argument 1 of 'take' expects int"));}
    #[test] fn static_checker_rejects_function_arity(){let ast={let t=lex("fn take(x: int) { print(x) }\ntake()").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("expects 1 arguments"));}
    #[test] fn static_checker_rejects_bad_boolean_operator(){let ast={let t=lex("let x = 1 && true").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("does not accept int and bool"));}
    #[test] fn static_checker_rejects_duplicate_declaration(){let ast={let t=lex("fn same() {}\nfn same() {}").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("duplicate top-level declaration"));}
    #[test] fn static_checker_accepts_string_concatenation(){let ast={let t=lex("let x = \"a\" + 2").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).is_ok());}
    #[test] fn static_checker_rejects_obvious_binding_mismatch(){let ast={let t=lex("let x: int = \"bad\"").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("static type error"));}
    #[test] fn static_checker_rejects_non_boolean_condition(){let ast={let t=lex("if 7 { print(1) }").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("condition must be bool"));}
    #[test] fn static_checker_checks_known_return_expression_type(){let ast={let t=lex("fn external() -> int { return 4 }\nfn value() -> int { return external() }").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).is_ok());}
    #[test] fn static_checker_rejects_unknown_function(){let ast={let t=lex("missing()").unwrap();let mut p=Parser{t,p:0};p.program().unwrap()};assert!(static_check(&ast).unwrap_err().contains("unknown function or constructor"));}
    #[test] fn formatter_refuses_to_discard_comments(){assert!(format_source("let x = 1 // keep this comment").unwrap_err().contains("source was not changed"));assert!(format_source("let url = \"https://example.com\"").is_ok());}
    #[test] fn formatter_is_deterministic_and_parseable(){let source="fn main(){\nlet x=1+2\nprint(x)\n}";let formatted=format_source(source).unwrap();assert_eq!(format_source(&formatted).unwrap(),formatted);let tokens=lex(&formatted).unwrap();let mut parser=Parser{t:tokens,p:0};assert!(parser.program().is_ok());}
    #[test] fn arithmetic_and_precedence(){assert_eq!(run_source("print(2 + 3 * 4)").unwrap(),vec!["14"]);}
    #[test] fn assert_builtin_success(){assert!(run_source("assert(2 < 3)").is_ok());}
    #[test] fn assert_builtin_failure(){assert!(run_source("assert(false, \"bad condition\")").unwrap_err().contains("bad condition"));}
    #[test] fn integer_math_builtins(){assert_eq!(run_source("print(abs(-8))\nprint(min(4, 9))\nprint(max(4, 9))").unwrap(),vec!["8","4","9"]);}
    #[test] fn abs_overflow_is_rejected(){assert!(run_source("print(abs(-9223372036854775808))").is_err());}
    #[test] fn string_case_trim_and_reverse(){assert_eq!(run_source("print(upper(\"vyron\"))\nprint(lower(\"RUST\"))\nprint(trim(\"  hi  \"))\nprint(reverse(\"abc\"))").unwrap(),vec!["VYRON","rust","hi","cba"]);}
    #[test] fn string_search_replace_and_split_join(){assert_eq!(run_source("print(starts_with(\"vyron language\", \"vy\"))\nprint(ends_with(\"vyron language\", \"age\"))\nprint(replace(\"a-b-c\", \"-\", \"+\"))\nlet parts = split(\"a,b,c\", \",\")\nprint(join(parts, \"|\"))").unwrap(),vec!["true","true","a+b+c","a|b|c"]);}
    #[test] fn is_empty_for_string_and_array(){assert_eq!(run_source("print(is_empty(\"\"))\nprint(is_empty([]))").unwrap(),vec!["true","true"]);}
    #[test] fn split_rejects_empty_separator(){assert!(run_source("split(\"abc\", \"\")").is_err());}
    #[test] fn variables_and_strings(){assert_eq!(run_source("let x = 5\nprint(\"n=\" + x)").unwrap(),vec!["n=5"]);}
    #[test] fn functions_and_return(){assert_eq!(run_source("fn add(a,b) { return a+b }\nprint(add(7,8))").unwrap(),vec!["15"]);}
    #[test] fn conditionals(){assert_eq!(run_source("if 3 > 2 { print(\"yes\") } else { print(\"no\") }").unwrap(),vec!["yes"]);}
    #[test] fn loops(){assert_eq!(run_source("mut i = 0\nwhile i < 3 { print(i)\ni = i + 1 }").unwrap(),vec!["0","1","2"]);}
    #[test] fn booleans(){assert_eq!(run_source("print(true && !false)").unwrap(),vec!["true"]);}
    #[test] fn arrays_and_indexing(){assert_eq!(run_source("print([10, 20, 30][1])").unwrap(),vec!["20"]);}
    #[test] fn array_builtins(){assert_eq!(run_source("mut a = [1, 2]\npush(a, 3)\nprint(len(a))\nprint(pop(a))\nprint(a)").unwrap(),vec!["3","3","[1, 2]"]);}
    #[test] fn array_bounds(){assert!(run_source("let a = [1]\nprint(a[2])").is_err());}
    #[test] fn division_by_zero(){assert!(run_source("print(1 / 0)").is_err());}
    #[test] fn immutable_binding(){assert!(run_source("let x = 1\nx = 2").is_err());}
    #[test] fn mutable_binding(){assert_eq!(run_source("mut x = 1\nx = 2\nprint(x)").unwrap(),vec!["2"]);}
    #[test] fn for_loop(){assert_eq!(run_source("for n in range(4) { print(n) }").unwrap(),vec!["0","1","2","3"]);}
    #[test] fn break_and_continue(){assert_eq!(run_source("for n in range(6) { if n == 2 { continue } if n == 4 { break } print(n) }").unwrap(),vec!["0","1","3"]);}
    #[test] fn loop_variable_is_immutable(){assert!(run_source("for n in range(2) { n = 9 }").is_err());}
    #[test] fn break_outside_loop(){assert!(run_source("break").is_err());}
    #[test] fn explicit_type_annotation(){assert_eq!(run_source("let count: int = 8\nprint(count)").unwrap(),vec!["8"]);}
    #[test] fn annotation_mismatch(){assert!(run_source("let count: string = 8").is_err());}
    #[test] fn inferred_type_rejects_reassignment(){assert!(run_source("mut count = 8\ncount = \"eight\"").is_err());}
    #[test] fn annotated_mutable_assignment(){assert_eq!(run_source("mut label: string = \"a\"\nlabel = \"b\"\nprint(label)").unwrap(),vec!["b"]);}
    #[test] fn unknown_type_rejected(){assert!(run_source("let x: number = 1").is_err());}
    #[test] fn typed_function_parameters(){assert_eq!(run_source("fn twice(x: int) -> int { return x * 2 }\nprint(twice(6))").unwrap(),vec!["12"]);}
    #[test] fn typed_function_rejects_argument(){assert!(run_source("fn twice(x: int) -> int { return x * 2 }\nprint(twice(\"six\"))").is_err());}
    #[test] fn typed_function_rejects_return(){assert!(run_source("fn wrong() -> int { return \"bad\" }\nprint(wrong())").is_err());}
    #[test] fn typed_function_unit_return(){assert!(run_source("fn nothing() -> unit { print(\"ok\") }\nnothing()").is_ok());}
    #[test] fn function_local_mutability_scope(){assert_eq!(run_source("fn work() { mut x: int = 1\nx = 3\nprint(x) }\nwork()").unwrap(),vec!["3"]);}
    #[test] fn function_scopes_do_not_leak_types(){assert!(run_source("fn work() { mut x: int = 1 }\nwork()\nx = 2").is_err());}
    #[test] fn struct_constructor_and_field_access(){assert_eq!(run_source("struct Point { x: int, y: int }\nfn main() { let p = Point(3, 4)\nprint(p.x)\nprint(p.y) }").unwrap(),vec!["3","4"]);}
    #[test] fn struct_field_mutation(){assert_eq!(run_source("struct Point { x: int }\nfn main() { let p = Point(1)\np.x = 9\nprint(p.x) }").unwrap(),vec!["9"]);}
    #[test] fn struct_constructor_type_check(){assert!(run_source("struct Point { x: int }\nlet p = Point(\"bad\")").is_err());}
    #[test] fn unknown_struct_field(){assert!(run_source("struct Point { x: int }\nlet p = Point(1)\nprint(p.z)").is_err());}
    #[test] fn enum_variant_and_match(){assert_eq!(run_source("enum Color { Red, Green, Blue }\nfn main() { let c = Color.Green\nmatch c { Color.Red => { print(\"red\") } Color.Green => { print(\"green\") } _ => { print(\"other\") } } }").unwrap(),vec!["green"]);}
    #[test] fn enum_unknown_variant(){assert!(run_source("enum Color { Red, Blue }\nlet c = Color.Green").is_err());}
    #[test] fn enum_duplicate_variant(){assert!(run_source("enum Color { Red, Red }").is_err());}
    #[test] fn enum_match_requires_enum(){assert!(run_source("match 1 { Color.Red => { print(1) } _ => { print(0) } }").is_err());}
    #[test] fn enum_non_exhaustive_match(){assert!(run_source("enum Color { Red, Blue }\nlet c = Color.Red\nmatch c { Color.Blue => { print(0) } }").is_err());}
    #[test] fn import_parser_requires_string(){assert!(run_source("import math").is_err());}
    #[test] fn local_module_import_executes(){let root=env::temp_dir().join(format!("vyron-module-{}",process::id()));fs::create_dir_all(&root).unwrap();fs::write(root.join("math.vy"),"fn square(x: int) -> int { return x * x }").unwrap();fs::write(root.join("main.vy"),"import \"math.vy\"\nfn main() { print(square(6)) }").unwrap();let ast=load_project(&root.join("main.vy"),&mut HashSet::new(),&mut Vec::new()).unwrap();let mut vm=Vm::new();vm.exec(&ast).unwrap();vm.eval(&Expr::Call("main".into(),Vec::new())).unwrap();assert_eq!(vm.output,vec!["36"]);let _=fs::remove_dir_all(root);}
    #[test] fn module_import_cycle_is_rejected(){let root=env::temp_dir().join(format!("vyron-cycle-{}",process::id()));fs::create_dir_all(&root).unwrap();fs::write(root.join("a.vy"),"import \"b.vy\"").unwrap();fs::write(root.join("b.vy"),"import \"a.vy\"").unwrap();assert!(load_project(&root.join("a.vy"),&mut HashSet::new(),&mut Vec::new()).is_err());let _=fs::remove_dir_all(root);}
    #[test] fn ir_optimizer_folds_constant_integer_and_boolean_expressions(){
        let t=lex("let total: int = (2 + 3) * 4\nlet ready = true && !false").unwrap();
        let mut p=Parser{t,p:0};let ast=p.program().unwrap();let optimized=optimize_ir(lower_to_ir(&ast).unwrap());
        match &optimized.statements[0] { IrStmt::Let{value,..}=>assert!(matches!(value.kind,IrExprKind::Int(20))), _=>panic!("expected let") }
        match &optimized.statements[1] { IrStmt::Let{value,..}=>assert!(matches!(value.kind,IrExprKind::Bool(true))), _=>panic!("expected let") }
    }
    #[test] fn ir_optimizer_preserves_division_by_zero(){
        let t=lex("let x = 10 / 0").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let optimized=optimize_ir(lower_to_ir(&ast).unwrap());
        match &optimized.statements[0] { IrStmt::Let{value,..}=>assert!(matches!(value.kind,IrExprKind::Binary{..})), _=>panic!("expected let") }
    }
    #[test] fn typed_ir_lowers_literals_and_binary_ops(){let t=lex("let total: int = 2 + 3").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let ir=lower_to_ir(&ast).unwrap();assert_eq!(ir.statements.len(),1);if let IrStmt::Let{ty,value,..}=&ir.statements[0]{assert_eq!(*ty,IrType::Int);assert_eq!(value.ty,IrType::Int);}else{panic!("expected let IR");}}
    #[test] fn typed_ir_lowers_functions_and_control_flow(){let t=lex("fn twice(x: int) -> int { if x > 0 { return x * 2 } else { return 0 } }").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let ir=lower_to_ir(&ast).unwrap();assert!(matches!(ir.statements.first(),Some(IrStmt::Function{..})));}
    #[test] fn typed_ir_rejects_unknown_variable(){let t=lex("print(missing)").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();assert!(lower_to_ir(&ast).is_err());}
    #[test] fn typed_ir_preserves_array_index_and_struct_field_nodes(){let t=lex("struct Point { x: int }\nlet p = Point(1)\nprint(p.x)\nlet a = [1]\nprint(a[0])").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let ir=lower_to_ir(&ast).unwrap();assert_eq!(ir.statements.len(),5);}

    #[test] fn cfg_builds_valid_branch_and_loop_graph(){
        let t=lex("let x = 1\nif x > 0 { print(x) } else { print(0) }\nwhile x > 0 { break }").unwrap();
        let mut p=Parser{t,p:0};let ast=p.program().unwrap();let ir=lower_to_ir(&ast).unwrap();let cfg=cfg_from_ir(&ir).unwrap();
        validate_cfg_function(&cfg.functions[0]).unwrap();assert!(cfg.functions[0].blocks.len()>=7);
    }
    #[test] fn cfg_rejects_break_outside_loop(){
        let t=lex("break").unwrap();let mut p=Parser{t,p:0};let ast=p.program().unwrap();let ir=lower_to_ir(&ast).unwrap();
        assert!(cfg_from_ir(&ir).unwrap_err().contains("break outside loop"));
    }

}
