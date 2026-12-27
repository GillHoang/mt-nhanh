//! Doc XML thanh cay chi gom vi tri trong chuoi goc. Sua bang cach thay tung doan, phan khong dung toi giu nguyen tung byte.
use crate::loi::{Loi, Ma};
pub struct Nut {
    pub ten: (usize, usize),
    pub dau: usize,
    pub mo_het: usize,
    pub dong: usize,
    pub cuoi: usize,
    pub cha: usize,
    pub con: Vec<usize>,
}

pub struct Cay<'a> {
    pub s: &'a str,
    pub n: Vec<Nut>,
}

fn hong(s: impl Into<String>) -> Loi { Loi::moi(Ma::FileHong, s) }
/// Tran so nut: file XML la khong lam can bo nho
const TOI_DA_NUT: usize = if cfg!(test) { 100_000 } else { 1_000_000 };
fn bo_qua_dac(s: &str, a: usize) -> Result<Option<usize>, Loi> {
    let het = |m: &str| s[a..].find(m).map(|x| a + x + m.len()).ok_or_else(|| hong("XML cụt"));
    for (mo, dong) in [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>"), ("<!", ">")] {
        if s[a..].starts_with(mo) { return het(dong).map(Some); }
    }
    Ok(None)
}
fn cuoi_the(s: &str, a: usize) -> Option<usize> {
    let b = s.as_bytes(); let (mut j, mut nhay) = (a + 1, 0u8);
    while j < b.len() && (nhay != 0 || b[j] != b'>') {
        if nhay != 0 { if b[j] == nhay { nhay = 0 } } else if b[j] == b'"' || b[j] == b'\'' { nhay = b[j] }
        j += 1;
    }
    (j < b.len()).then_some(j)
}
impl<'a> Cay<'a> {
    pub fn doc(s: &'a str) -> Result<Self, Loi> {
        let b = s.as_bytes();
        let mut n = vec![Nut { ten: (0, 0), dau: 0, mo_het: 0, dong: s.len(), cuoi: s.len(), cha: 0, con: vec![] }];
        let (mut i, mut nay) = (0, 0);
        while let Some(k) = s[i..].find('<') {
            let a = i + k;
            if let Some(j) = bo_qua_dac(s, a)? { i = j; continue; }
            let j = cuoi_the(s, a).ok_or_else(|| hong("XML cụt"))?;
            i = j + 1;
            if b[a + 1] == b'/' {
                if nay == 0 { return Err(hong("XML thừa thẻ đóng")); }
                if s[a + 2..j].trim_end() != &s[n[nay].ten.0..n[nay].ten.1] { return Err(hong(format!("XML đóng sai thẻ {}", &s[n[nay].ten.0..n[nay].ten.1]))); }
                n[nay].dong = a; n[nay].cuoi = i; nay = n[nay].cha;
                continue;
            }
            let t = (a + 1..j).find(|&k| b[k].is_ascii_whitespace() || b[k] == b'/').unwrap_or(j);
            if n.len() >= TOI_DA_NUT { return Err(hong("XML quá nhiều thẻ")); }
            let id = n.len();
            n.push(Nut { ten: (a + 1, t), dau: a, mo_het: i, dong: i, cuoi: i, cha: nay, con: vec![] });
            n[nay].con.push(id);
            if b[j - 1] != b'/' { nay = id }
        }
        if nay != 0 { return Err(hong("XML thiếu thẻ đóng")); }
        Ok(Cay { s, n })
    }
    pub fn ten(&self, i: usize) -> &'a str { &self.s[self.n[i].ten.0..self.n[i].ten.1] }
    pub fn tho(&self, i: usize) -> &'a str { &self.s[self.n[i].dau..self.n[i].cuoi] }
    pub fn con(&self, i: usize, ten: &str) -> Option<usize> { self.n[i].con.iter().copied().find(|&c| self.ten(c) == ten) }
    /// Vi tri gia tri thuoc tinh trong chuoi goc
    pub fn vt(&self, i: usize, k: &str) -> Option<(usize, usize)> {
        let n = &self.n[i];
        thuoc_tinh(self.s, n.ten.1, n.mo_het, k)
    }
    pub fn tt(&self, i: usize, k: &str) -> Option<String> { self.vt(i, k).map(|(a, b)| giai(&self.s[a..b])) }
    pub fn chau(&self, i: usize) -> Vec<usize> {
        let mut o = vec![]; let mut st: Vec<usize> = self.n[i].con.iter().rev().copied().collect();
        while let Some(x) = st.pop() { o.push(x); st.extend(self.n[x].con.iter().rev()); }
        o
    }
    pub fn to_tien(&self, mut i: usize, ten: &str) -> Option<usize> {
        while i != 0 { i = self.n[i].cha; if i != 0 && self.ten(i) == ten { return Some(i); } }
        None
    }
}

fn thuoc_tinh(s: &str, mut i: usize, het: usize, k: &str) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    while i < het {
        while i < het && (b[i].is_ascii_whitespace() || b[i] == b'/' || b[i] == b'>') { i += 1 }
        let a = i;
        while i < het && b[i] != b'=' { i += 1 }
        if i >= het { return None; }
        let ten = s[a..i].trim();
        while i < het && b[i] != b'"' && b[i] != b'\'' { i += 1 }
        if i >= het { return None; }
        let q = b[i]; let v = i + 1; i = v;
        while i < het && b[i] != q { i += 1 }
        if ten == k { return Some((v, i)); }
        i += 1;
    }
    None
}

/// Mot ky tu trong noi dung XML: (ky tu, so byte trong chuoi goc)
pub fn ky_tu(s: &str) -> (char, usize) {
    if s.starts_with('&') {
        if let Some(e) = s.bytes().take(12).position(|b| b == b';') {
            let m = &s[1..e];
            let c = match m {
                "lt" => Some('<'), "gt" => Some('>'), "amp" => Some('&'), "quot" => Some('"'), "apos" => Some('\''),
                _ if m.starts_with("#x") => u32::from_str_radix(&m[2..], 16).ok().and_then(char::from_u32),
                _ if m.starts_with('#') => m[1..].parse().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = c { return (c, e + 1); }
        }
    }
    let c = s.chars().next().unwrap();
    (c, c.len_utf8())
}

pub fn giai(s: &str) -> String {
    let (mut i, mut o) = (0, String::new());
    while i < s.len() { let (c, n) = ky_tu(&s[i..]); o.push(c); i += n; }
    o
}

pub fn thoat(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

pub type Sua = (usize, usize, String);

pub fn ap_dung(s: &str, mut v: Vec<Sua>) -> Result<String, Loi> {
    v.sort_by_key(|x| (x.0, x.1));
    let (mut o, mut i) = (String::with_capacity(s.len()), 0);
    for (a, b, t) in v {
        if a > b || b > s.len() || !s.is_char_boundary(a) || !s.is_char_boundary(b) { return Err(hong("chỗ sửa nằm ngoài văn bản")); }
        if a < i { return Err(hong("Hai chỗ sửa chồng nhau")); }
        o.push_str(&s[i..a]); o.push_str(&t); i = b;
    }
    o.push_str(&s[i..]);
    Ok(o)
}

#[cfg(test)]
mod thu {
    use super::Cay;
    #[test] fn long_nhau() {
        for x in ["<a><b></b></a>", "<w:p a='>'><w:r/></w:p >", "<?xml version=\"1.0\"?><a><!-- </b> --></a>"] { assert!(Cay::doc(x).is_ok(), "{x}") }
        for x in ["<a><b></a></b>", "<a></A>", "<a><b></a>", "</a>", "<a>"] { assert!(Cay::doc(x).is_err(), "{x}") }
    }
    #[test] fn gioi_han_va_bien() {
        let nhieu = "<a/>".repeat(super::TOI_DA_NUT + 1); assert!(Cay::doc(&nhieu).is_err());
        assert_eq!(super::ap_dung("abc", vec![(1, 2, "x".into())]).unwrap(), "axc");
        assert!(super::ap_dung("abc", vec![(1, 9, "x".into())]).is_err());
        assert!(super::ap_dung("abc", vec![(2, 1, "x".into())]).is_err());
        assert!(super::ap_dung("abc", vec![(0, 2, "x".into()), (1, 2, "y".into())]).is_err());
        assert!(super::ap_dung("é", vec![(0, 1, "x".into())]).is_err());       // cat giua ky tu UTF-8
    }
}
