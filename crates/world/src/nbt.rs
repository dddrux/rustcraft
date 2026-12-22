//! NBT (big-endian, como no Minecraft Java 1.12.2): leitura e escrita.
use std::io::{self, Error, ErrorKind};

#[derive(Clone, Debug, PartialEq)]
pub enum Tag { Byte(i8), Short(i16), Int(i32), Long(i64), Float(f32), Double(f64), Bytes(Vec<u8>), Str(String),
    /// (id do tipo dos elementos, elementos)
    List(u8, Vec<Tag>), Compound(Vec<(String, Tag)>), Ints(Vec<i32>), Longs(Vec<i64>) }

fn bad(m: &str) -> Error { Error::new(ErrorKind::InvalidData, format!("NBT: {m}")) }

impl Tag {
    pub fn id(&self) -> u8 { match self { Tag::Byte(_) => 1, Tag::Short(_) => 2, Tag::Int(_) => 3, Tag::Long(_) => 4, Tag::Float(_) => 5, Tag::Double(_) => 6,
        Tag::Bytes(_) => 7, Tag::Str(_) => 8, Tag::List(..) => 9, Tag::Compound(_) => 10, Tag::Ints(_) => 11, Tag::Longs(_) => 12 } }
    pub fn get(&self, k: &str) -> Option<&Tag> { if let Tag::Compound(v) = self { v.iter().find(|(n, _)| n == k).map(|(_, t)| t) } else { None } }
    pub fn int(&self) -> Option<i64> { match *self { Tag::Byte(v) => Some(v as i64), Tag::Short(v) => Some(v as i64), Tag::Int(v) => Some(v as i64), Tag::Long(v) => Some(v), _ => None } }
    pub fn num(&self) -> Option<f64> { match *self { Tag::Float(v) => Some(v as f64), Tag::Double(v) => Some(v), _ => self.int().map(|v| v as f64) } }
    pub fn bytes(&self) -> Option<&[u8]> { if let Tag::Bytes(b) = self { Some(b) } else { None } }
    pub fn list(&self) -> &[Tag] { if let Tag::List(_, v) = self { v } else { &[] } }

    fn put(&self, o: &mut Vec<u8>) {
        match self {
            Tag::Byte(v) => o.push(*v as u8), Tag::Short(v) => o.extend(v.to_be_bytes()), Tag::Int(v) => o.extend(v.to_be_bytes()),
            Tag::Long(v) => o.extend(v.to_be_bytes()), Tag::Float(v) => o.extend(v.to_be_bytes()), Tag::Double(v) => o.extend(v.to_be_bytes()),
            Tag::Bytes(b) => { o.extend((b.len() as i32).to_be_bytes()); o.extend(b) }
            Tag::Str(s) => { o.extend((s.len() as u16).to_be_bytes()); o.extend(s.as_bytes()) }
            Tag::List(t, v) => { o.push(*t); o.extend((v.len() as i32).to_be_bytes()); for e in v { e.put(o) } }
            Tag::Compound(v) => { for (n, t) in v { o.push(t.id()); Tag::Str(n.clone()).put(o); t.put(o) } o.push(0) }
            Tag::Ints(v) => { o.extend((v.len() as i32).to_be_bytes()); for e in v { o.extend(e.to_be_bytes()) } }
            Tag::Longs(v) => { o.extend((v.len() as i32).to_be_bytes()); for e in v { o.extend(e.to_be_bytes()) } }
        }
    }
    /// Documento NBT: tag raiz (compound) com nome.
    pub fn to_bytes(&self, name: &str) -> Vec<u8> { let mut o = vec![self.id()]; Tag::Str(name.into()).put(&mut o); self.put(&mut o); o }
    pub fn from_bytes(b: &[u8]) -> io::Result<(String, Tag)> {
        let b = &mut &b[..];
        let id = take(b, 1)?[0]; if id != 10 { return Err(bad("raiz não é compound")) }
        let n = read(8, b, 0)?; let t = read(id, b, 0)?;
        Ok((if let Tag::Str(s) = n { s } else { unreachable!() }, t))
    }
}
fn take<'a>(b: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    if b.len() < n { return Err(bad("truncado")) } let (a, r) = b.split_at(n); *b = r; Ok(a)
}
fn len(b: &mut &[u8]) -> io::Result<usize> { let n = i32::from_be_bytes(take(b, 4)?.try_into().unwrap()); if n < 0 { Err(bad("tamanho negativo")) } else { Ok(n as usize) } }
fn read(id: u8, b: &mut &[u8], depth: u32) -> io::Result<Tag> {
    if depth > 64 { return Err(bad("aninhamento demais")) }
    Ok(match id {
        1 => Tag::Byte(take(b, 1)?[0] as i8),
        2 => Tag::Short(i16::from_be_bytes(take(b, 2)?.try_into().unwrap())),
        3 => Tag::Int(i32::from_be_bytes(take(b, 4)?.try_into().unwrap())),
        4 => Tag::Long(i64::from_be_bytes(take(b, 8)?.try_into().unwrap())),
        5 => Tag::Float(f32::from_be_bytes(take(b, 4)?.try_into().unwrap())),
        6 => Tag::Double(f64::from_be_bytes(take(b, 8)?.try_into().unwrap())),
        7 => { let n = len(b)?; Tag::Bytes(take(b, n)?.to_vec()) }
        8 => { let n = u16::from_be_bytes(take(b, 2)?.try_into().unwrap()) as usize; Tag::Str(String::from_utf8_lossy(take(b, n)?).into_owned()) }
        9 => { let t = take(b, 1)?[0]; let n = len(b)?; if n > b.len() { return Err(bad("lista maior que o arquivo")) }
            let mut v = Vec::with_capacity(n.min(4096)); for _ in 0..n { v.push(read(t, b, depth + 1)?) } Tag::List(t, v) }
        10 => { let mut v = vec![]; loop {
            let t = take(b, 1)?[0]; if t == 0 { break }
            let Tag::Str(n) = read(8, b, 0)? else { unreachable!() }; v.push((n, read(t, b, depth + 1)?)) } Tag::Compound(v) }
        11 => { let n = len(b)?; if n * 4 > b.len() { return Err(bad("truncado")) } Tag::Ints((0..n).map(|_| i32::from_be_bytes(take(b, 4).unwrap().try_into().unwrap())).collect()) }
        12 => { let n = len(b)?; if n * 8 > b.len() { return Err(bad("truncado")) } Tag::Longs((0..n).map(|_| i64::from_be_bytes(take(b, 8).unwrap().try_into().unwrap())).collect()) }
        _ => return Err(bad("tipo desconhecido")),
    })
}
/// Atalho: compound a partir de pares.
pub fn compound<const N: usize>(v: [(&str, Tag); N]) -> Tag { Tag::Compound(v.into_iter().map(|(k, t)| (k.to_string(), t)).collect()) }

#[cfg(test)] mod t { use super::*;
    #[test] fn roundtrip() {
        let t = compound([("a", Tag::Int(-5)), ("b", Tag::Bytes(vec![1, 2, 3])), ("c", Tag::List(10, vec![compound([("x", Tag::Double(1.5))])])), ("d", Tag::Str("olá".into())), ("e", Tag::Ints(vec![7; 4])), ("f", Tag::List(0, vec![]))]);
        let (n, r) = Tag::from_bytes(&t.to_bytes("Data")).unwrap(); assert_eq!((n.as_str(), r), ("Data", t));
        assert!(Tag::from_bytes(&[10, 0, 0, 1]).is_err());
    }
}
