//! Dich TeX (kieu Toggle TeX) va Equation cua Word (OMML) sang MTEF 5.
use crate::{kyhieu::{chu_toan, DONG_NGHIA as THEM, FRAK, KHAC, LENH_NGOAC, M1, M2, NGOAC, PHU, WING}, mt::PHAN_DAU, xml::{giai, Cay}};
use regex::Regex;
use std::sync::OnceLock;

type B = Vec<u8>;
type R<T> = Result<T, String>;

const SYM: &[(&str, u16, u8)] = &[
    ("\\pm", 0xb1, 0xb1), ("\\cdot", 0x22c5, 0xd7), ("\\times", 0xd7, 0xb4), ("\\in", 0x2208, 0xce), ("\\notin", 0x2209, 0xcf), ("\\infty", 0x221e, 0xa5),
    ("\\ge", 0x2265, 0xb3), ("\\le", 0x2264, 0xa3), ("\\ne", 0x2260, 0xb9), ("\\approx", 0x2248, 0xbb), ("\\equiv", 0x2261, 0xba), ("\\subset", 0x2282, 0xcc),
    ("\\cap", 0x2229, 0xc7), ("\\cup", 0x222a, 0xc8), ("\\varnothing", 0x2205, 0xc6), ("\\Leftrightarrow", 0x21d4, 0xdb), ("\\Rightarrow", 0x21d2, 0xde),
    ("\\to", 0x2192, 0xae), ("\\ldots", 0x2026, 0xbc), ("\\perp", 0x22a5, 0x5e), ("\\angle", 0x2220, 0xd0), ("\\forall", 0x2200, 0x22), ("\\exists", 0x2203, 0x24),
    ("\\prime", 0x2032, 0xa2), ("+", 0x2b, 0x2b), ("-", 0x2212, 0x2d), ("=", 0x3d, 0x3d), ("<", 0x3c, 0x3c), (">", 0x3e, 0x3e), ("°", 0xb0, 0xb0), ("|", 0x7c, 0x7c),
    (":", 0x3a, 0x3a), ("*", 0x2217, 0x2a), ("\\supset", 0x2283, 0xc9), ("\\supseteq", 0x2287, 0xca), ("\\subseteq", 0x2286, 0xcd), ("\\partial", 0x2202, 0xb6),
    ("\\nabla", 0x2207, 0xd1), ("\\propto", 0x221d, 0xb5), ("\\div", 0xf7, 0xb8), ("\\cong", 0x2245, 0x40), ("\\wedge", 0x2227, 0xd9), ("\\vee", 0x2228, 0xda),
    ("\\neg", 0xac, 0xd8), ("\\leftarrow", 0x2190, 0xac), ("\\uparrow", 0x2191, 0xad), ("\\downarrow", 0x2193, 0xaf), ("\\leftrightarrow", 0x2194, 0xab),
    ("\\Leftarrow", 0x21d0, 0xdc), ("\\therefore", 0x2234, 0x5c), ("\\circ", 0x2218, 0xb0), ("\\oplus", 0x2295, 0xc5), ("\\otimes", 0x2297, 0xc4)];
/// Ky hieu o font Euclid Extra (kieu MTExtra cua MathType)
const EX: &[(&str, u16, u8)] = &[
    ("\\vdots", 0x22ee, 0x4d), ("\\cdots", 0x22ef, 0x4c), ("\\ddots", 0x22f1, 0x4f), ("\\nearrow", 0x2197, 0x5a), ("\\searrow", 0x2198, 0x5d), ("\\nwarrow", 0x2196, 0x5e), ("\\swarrow", 0x2199, 0x5b),
    ("\\mp", 0x2213, 0x6d), ("\\ell", 0x2113, 0x6c), ("\\ll", 0x226a, 0x3d), ("\\gg", 0x226b, 0x3f), ("\\prec", 0x227a, 0x70), ("\\succ", 0x227b, 0x66), ("\\mapsto", 0x21a6, 0x61), ("\\because", 0x2235, 0x51),
    ("\\square", 0x25a1, 0x57)];
const DONG_NGHIA: &[(&str, &str)] = &[
    ("\\leq", "\\le"), ("\\geq", "\\ge"), ("\\leqslant", "\\le"), ("\\geqslant", "\\ge"), ("\\neq", "\\ne"), ("\\mid", "|"), ("\\vert", "|"), ("\\backslash", "\\setminus"), ("\\bot", "\\perp"),
    ("\\bar", "\\overline"), ("\\emptyset", "\\varnothing"), ("\\dfrac", "\\frac"), ("\\tfrac", "\\frac"), ("\\rightarrow", "\\to"), ("\\longrightarrow", "\\to"), ("\\dots", "\\ldots"),
    ("\\hat", "\\widehat"), ("\\triangle", "\\Delta"), ("\\iff", "\\Leftrightarrow"), ("\\implies", "\\Rightarrow"), ("\\land", "\\wedge"), ("\\lor", "\\vee"),
    ("\\lbrack", "["), ("\\rbrack", "]"), ("\\lbrace", "\\{"), ("\\rbrace", "\\}"), ("\\operatorname", "\\mathrm"), ("\\textrm", "\\text"), ("\\rm", " "), ("\\displaystyle", " "),
    ("\\textstyle", " "), ("\\textbf", "\\text"), ("\\textit", "\\text"), ("\\textnormal", "\\text"), ("\\mbox", "\\text"), ("\\operatorname*", "\\mathrm"), ("\\tilde", "\\widetilde"), ("\\backsim", "\\sim"), ("\\Box", "\\square"), ("\\mathscr", "\\mathcal"), ("\\wideparen", "\\overparen"), ("\\overarc", "\\overparen"), ("\\stackrel", "\\overset"), ("\\dbinom", "\\binom"), ("\\tbinom", "\\binom"), ("\\longmapsto", "\\mapsto"),
    ("\\;", "\\,"), ("\\:", "\\,"), ("\\ ", "\\,"), ("~", "\\,"), ("\\quad", "\\,"), ("\\qquad", "\\,"), ("\\!", " ")];
const GR: &[(&str, char, u8)] = &[
    ("alpha", 'α', 0x61), ("beta", 'β', 0x62), ("gamma", 'γ', 0x67), ("delta", 'δ', 0x64), ("varepsilon", 'ε', 0x65), ("epsilon", 'ε', 0x65), ("theta", 'θ', 0x71), ("lambda", 'λ', 0x6c),
    ("mu", 'μ', 0x6d), ("pi", 'π', 0x70), ("rho", 'ρ', 0x72), ("sigma", 'σ', 0x73), ("varphi", 'φ', 0x6a), ("phi", 'ϕ', 0x66), ("omega", 'ω', 0x77), ("eta", 'η', 0x68), ("tau", 'τ', 0x74),
    ("xi", 'ξ', 0x78), ("psi", 'ψ', 0x79), ("nu", 'ν', 0x6e), ("kappa", 'κ', 0x6b), ("zeta", 'ζ', 0x7a), ("chi", 'χ', 0x63),
    ("iota", 'ι', 0x69), ("upsilon", 'υ', 0x75), ("omicron", 'ο', 0x6f), ("vartheta", 'ϑ', 0x4a), ("varsigma", 'ς', 0x56), ("varpi", 'ϖ', 0x76)];
const GRH: &[(&str, char, u8)] = &[
    ("Delta", 'Δ', 0x44), ("Omega", 'Ω', 0x57), ("Gamma", 'Γ', 0x47), ("Theta", 'Θ', 0x51), ("Lambda", 'Λ', 0x4c), ("Xi", 'Ξ', 0x58), ("Pi", 'Π', 0x50), ("Sigma", 'Σ', 0x53), ("Phi", 'Φ', 0x46), ("Psi", 'Ψ', 0x59), ("Upsilon", 'Υ', 0x55)];
const HAM: &[&str] = &["arcsin", "arccos", "arctan", "sin", "cos", "tan", "cot", "lim", "log", "ln", "max", "min", "Max", "Min", "exp", "sinh", "cosh", "tanh", "coth", "lg", "tg", "cotg", "sec", "csc", "cosec"];
/// Ten ham chi nhan khi dung rieng ca tu: trong Equation cua Word chung de trung voi tich cac chu (dimx, supp)
const HAM2: &[&str] = &["sup", "inf", "gcd", "det", "dim", "ker", "deg", "arg", "hom", "Pr", "arccot", "arctg", "arccotg", "arcsec", "arccsc", "arsinh", "arcosh", "artanh"];
fn la_ham(t: &str) -> bool { HAM.contains(&t) || HAM2.contains(&t) }
fn ten_khac(k: &str) -> &str { DONG_NGHIA.iter().chain(THEM).find(|x| x.0 == k).map_or(k, |x| x.1) }
const NUL: &[u8] = &[1, 1];
const CACH: &[u8] = &[2, 0, 0x98, 2, 0xef];

fn ch(tf: u8, mt: u16, pos: u8, opt: u8, emb: &[u8]) -> B {
    let m = mt.to_le_bytes();
    let mut o = vec![2, 4 | opt | !emb.is_empty() as u8, tf, m[0], m[1], pos]; o.extend(emb); o
}
fn dong(b: &[u8]) -> B { [&[1, 0], b, &[0]].concat() }
fn fc(c: u16) -> B { let m = c.to_le_bytes(); vec![2, 0, 0x96, m[0], m[1]] }
fn tm(sel: u8, var: u8, b: &[u8]) -> B { [&[3, 0, sel, var, 0], b, &[0]].concat() }
fn sym(k: &str) -> Option<B> { SYM.iter().find(|x| x.0 == k).map(|x| ch(0x86, x.1, x.2, 0, &[])).or_else(|| EX.iter().find(|x| x.0 == k).map(|x| ch(0x8b, x.1, x.2, 0, &[]))) }
fn ham(t: &str) -> B { t.chars().enumerate().flat_map(|(i, c)| ch(0x82, c as u16, c as u8, if i == 0 { 2 } else { 0 }, &[])).collect() }
/// Dat dau len mot ky tu dung mot minh: 2 cham, 3 hai cham, 4 ba cham, 10 gach cheo phu dinh
fn gan(b: &[u8], dau: u8) -> Option<B> { if b.len() == 6 && b[0] == 2 && b[1] & 1 == 0 { let mut o = b.to_vec(); o[1] |= 1; o.extend([6, 0, dau, 0]); Some(o) } else { None } }

enum Muc { B(B), Mo(char), Dong(char) }
/// Ky tu ngoac; None: khong phai ngoac. ‖ mo va dong nhu nhau nen khong tinh o day
fn ngoac(c: char) -> Option<Muc> {
    let c = match c { '〈' | '\u{2329}' => '⟨', '〉' | '\u{232a}' => '⟩', _ => c };
    if "([{⟨⌊⌈".contains(c) { Some(Muc::Mo(c)) } else if ")]}⟩⌋⌉".contains(c) { Some(Muc::Dong(c)) } else { None }
}

fn le(c: char) -> B { ch(0x82, c as u16, c as u8, 0, &[]) }
// dung le: ⟨ ‖ co khuon mot ben; ⌊ ⌈ khong co (MathType sap), lay hinh goc ngoac vuong cua Euclid Symbol
fn goc(c: char) -> Option<B> { match c { '⌊' => Some(ch(0x86, 0xf8f0, 0xeb, 0, &[])), '⌋' => Some(ch(0x86, 0xf8fb, 0xfb, 0, &[])), '⌈' => Some(ch(0x86, 0xf8ee, 0xe9, 0, &[])), '⌉' => Some(ch(0x86, 0xf8f9, 0xf9, 0, &[])), _ => None } }
fn mo_le(o: char, b: B) -> B { if let Some(k) = goc(o) { [k, b].concat() } else { match NGOAC.iter().find(|x| x.0 == o) { Some(x) => tm(x.2, 1, &[dong(&b), fc(x.3)].concat()), None => [le(o), b].concat() } } }
fn dong_le(b: B, c: char) -> B { if let Some(k) = goc(c) { [b, k].concat() } else { match NGOAC.iter().find(|x| x.1 == c) { Some(x) => tm(x.2, 2, &[dong(&b), fc(x.4)].concat()), None => [b, le(c)].concat() } } }
/// Cap ngoac khop thanh khuon ngoac tu co gian; ngoac le giu thanh ky tu
fn ghep(v: Vec<Muc>) -> B {
    let mut st: Vec<(Option<char>, B)> = vec![(None, vec![])];
    for m in v {
        match m {
            Muc::B(b) => st.last_mut().unwrap().1.extend(b),
            Muc::Mo(c) => st.push((Some(c), vec![])),
            Muc::Dong(c) => {
                if st.len() == 1 { let b = std::mem::take(&mut st[0].1); st[0].1 = dong_le(b, c); continue; }
                let (o, b) = st.pop().unwrap(); let o = o.unwrap(); let t = &mut st.last_mut().unwrap().1;
                if let Some(x) = NGOAC.iter().find(|x| x.0 == o && x.1 == c) { t.extend(tm(x.2, 3, &[dong(&b), fc(x.3), fc(x.4)].concat())); continue; }
                let k = match (o, c) { ('(', ')') => Some((1, 3)), ('{', '}') => Some((2, 3)), ('[', ']') => Some((3, 3)), ('[', ')') => Some((9, 0x12)), ('(', ']') => Some((9, 0x30)), _ => None };
                match k { Some((s, v)) => t.extend(tm(s, v, &[dong(&b), fc(o as u16), fc(c as u16)].concat())), None => t.extend(dong_le(mo_le(o, b), c)) }
            }
        }
    }
    while st.len() > 1 { let (o, b) = st.pop().unwrap(); let t = &mut st.last_mut().unwrap().1; t.extend(mo_le(o.unwrap(), b)); }
    st.pop().unwrap().1
}

/// Trang thai chung: co chu theo tang chi so, kieu font rieng da khai
#[derive(Default)]
struct Bo { cap: u8, kieu: Vec<(u8, u8)>, mau: Vec<[u8; 3]>, dang: u8, khai: B }
impl Bo {
    fn co(&self, them: u8) -> B { vec![[0x0a, 0x0b, 0x0c][(self.cap + them).min(2) as usize]] }
    fn ext(&mut self, font: u8, kieu: u8, mt: u16, pos: u8) -> B {
        // khai bao dat het o dau cong thuc: chu thich, chi so duoc doc truoc nhung ghi sau than, khai tai cho thi than dung font chua khai
        if !self.kieu.contains(&(font, kieu)) {
            let mut i = font;
            if font > 5 {
                let mut f: Vec<u8> = self.kieu.iter().map(|x| x.0).filter(|&x| x > 5).collect(); f.dedup(); i = 6 + f.len() as u8;
                let bang = |x: u8| match x { M2 => Some("EuclidMath2"), M1 => Some("EuclidMath1"), FRAK => Some("EuclidFraktur"), _ => None };
                let ten = match font { 8 => "MTNhanhViet", 9 => "MTNhanhHoa", M1 => "Euclid Math One", M2 => "Euclid Math Two", FRAK => "Euclid Fraktur", WING => "Wingdings", _ => "Cambria" };
                let ma = match bang(font) { Some(t) => { self.khai.push(19); self.khai.extend(t.as_bytes()); self.khai.push(0); 7 + f.iter().filter(|&&x| bang(x).is_some()).count() as u8 } None => 5 };
                self.khai.extend([17, ma]); self.khai.extend(ten.as_bytes()); self.khai.push(0);
            }
            self.kieu.push((font, kieu)); self.khai.extend([8, i, kieu]);
        }
        let k = self.kieu.iter().position(|x| *x == (font, kieu)).unwrap() as u8;
        ch(0x7f - k, mt, pos, 0, &[])
    }
    /// Ky hieu theo ten lenh, ke ca loai nam o font phai khai rieng
    fn ten(&mut self, k: &str) -> Option<B> { sym(k).or_else(|| KHAC.iter().find(|x| x.0 == k).map(|x| self.o(x))) }
    fn o(&mut self, x: &(&str, u16, u8, u8)) -> B { if x.2 >= 0x80 { ch(x.2, x.1, x.3, 0, &[]) } else { self.ext(x.2, 0, x.1, x.3) } }
    /// Dong goi ca cong thuc, khai bao font va mau dung truoc
    fn xong(&mut self, b: B) -> B { goi([std::mem::take(&mut self.khai), b].concat()) }
    fn chi_so(&self, a: Option<B>, b: Option<B>) -> B {
        let x = match (a, b) {
            (Some(a), Some(b)) => tm(29, 0, &[self.co(1), dong(&a), dong(&b)].concat()),
            (Some(a), None) => tm(27, 0, &[self.co(1), dong(&a), NUL.into()].concat()),
            (None, Some(b)) => tm(28, 0, &[self.co(1), NUL.into(), dong(&b)].concat()),
            _ => return vec![],
        };
        [x, self.co(0)].concat()
    }
    fn duoi(&self, main: &[u8], dk: &[u8]) -> B { [tm(23, 0x10, &[dong(main), self.co(1), dong(dk), NUL.into()].concat()), self.co(0)].concat() }
    fn can(&self, than: &[u8], n: Option<B>) -> B {
        [match n { Some(n) => tm(10, 1, &[dong(than), self.co(1), dong(&n)].concat()), None => tm(10, 0, &[dong(than), self.co(1), NUL.into()].concat()) }, self.co(0)].concat()
    }
    fn lon(&self, k: char, lo: Option<B>, up: Option<B>, than: &[u8]) -> R<B> {
        let (sel, var, mt, pos) = match k { '∫' => (15, 1, 0x222b, 0xf2), '∑' => (16, 0x40, 0x2211, 0xe5), '∏' => (17, 0x40, 0x220f, 0xd5), '⋃' => (19, 0x40, 0x22c3, 0x55), '⋂' => (20, 0x40, 0x22c2, 0x49), '∐' => (18, 0x40, 0x2210, 0x43), _ => return Err(format!("chưa hỗ trợ ký hiệu lớn {k}")) };
        let v = var | if lo.is_some() { 0x10 } else { 0 } | if up.is_some() { 0x20 } else { 0 };
        let d = |x: Option<B>| x.map_or(NUL.to_vec(), |b| dong(&b));
        Ok([tm(sel, v, &[dong(than), self.co(1), d(lo), d(up), vec![if self.cap > 0 { 0x0e } else { 0x0d }], ch(if sel > 17 { 0x8b } else { 0x86 }, mt, pos, 0, &[])].concat()), self.co(0)].concat())
    }
    /// Ngoac nhon nam ngang co chu thich
    fn ngoac_ngang(&self, tren: bool, than: &[u8], n: Option<B>) -> B { [tm(24, tren as u8, &[dong(than), self.co(1), n.map_or(NUL.to_vec(), |b| dong(&b)), fc(if tren { 0xfe37 } else { 0xfe38 })].concat()), self.co(0)].concat() }
    fn tren(&self, main: &[u8], dk: &[u8]) -> B { [tm(23, 0x20, &[dong(main), self.co(1), NUL.into(), dong(dk)].concat()), self.co(0)].concat() }
    /// Mui ten dai co chu tren, duoi. c: → ← ↔ ⇌ ⇄ ⇒ ⇐ ⇔ =
    fn mui_ten(&self, c: char, tren: &[u8], duoi: Option<B>) -> B {
        // khuon mui ten chi co net don va cap ⇄ ⇌; ⇒ ⇐ ⇔ thi dat chu len tren ky hieu
        if let Some(k) = match c { '⇒' => Some("\\Rightarrow"), '⇐' => Some("\\Leftarrow"), '⇔' => Some("\\Leftrightarrow"), '=' => Some("="), _ => None } { let b = self.tren(&sym(k).unwrap(), tren); return match duoi { Some(d) => self.duoi(&b, &d), None => b }; }
        let (v, m) = match c { '←' => (0x10, fc(0x2190)), '↔' => (0x30, fc(0x2194)), '⇌' => (2, [fc(0x21c0), fc(0x21bd)].concat()), '⇄' => (1, [fc(0x2192), fc(0x2190)].concat()), _ => (0x20, fc(0x2192)) };
        let v = v | 4 | if duoi.is_some() { 8 } else { 0 };
        [tm(14, v, &[self.co(1), dong(tren), duoi.map_or(NUL.to_vec(), |b| dong(&b)), self.co(0), m].concat()), self.co(0)].concat()
    }
    fn viet_tay(&mut self, c: char) -> B { self.ext(10, 0, 0xf100 + c as u16 - 0x41, c as u8) }
    /// Bat mau, tra ve (ma bat, ma tra lai mau cu)
    fn mau(&mut self, c: [u8; 3]) -> B {
        if c == [0; 3] { self.dang = 0; return vec![15, 0]; }
        let mut o = vec![]; let k = match self.mau.iter().position(|x| *x == c) { Some(k) => k, None => { self.khai.extend([16, 0]); for x in c { self.khai.extend(&((x as u32 * 1000 + 127) / 255).to_le_bytes()[..2]) } self.mau.push(c); self.mau.len() - 1 } };
        self.dang = k as u8 + 1; o.extend([15, self.dang]); o
    }
    fn so_tap(&mut self, c: char) -> R<B> {
        let u = match c { 'Z' => 0x2124, 'R' => 0x211d, 'N' => 0x2115, 'Q' => 0x211a, 'C' => 0x2102, 'H' => 0x210d, 'P' => 0x2119, 'A'..='Y' => 0xf080 + c as u16 - 0x41, 'k' => 0xf0a4, _ => return Err(format!("chưa hỗ trợ \\mathbb{{{c}}}")) };
        Ok(self.ext(M2, 0, u, c as u8))
    }
    fn fraktur(&mut self, c: char) -> R<B> {
        let u = match c { 'C' => 0x212d, 'H' => 0x210c, 'I' => 0x2111, 'R' => 0x211c, 'Z' => 0x2128, 'A'..='Y' => 0xf000 + c as u16 - 0x41, 'a'..='z' => 0xf01a + c as u16 - 0x61, _ => return Err(format!("chưa hỗ trợ \\mathfrak{{{c}}}")) };
        Ok(self.ext(FRAK, 0, u, c as u8))
    }
    /// Mot ky tu Unicode; None: khong biet
    fn ky(&mut self, c: char) -> Option<B> {
        if c.is_ascii_alphabetic() { return Some(ch(0x83, c as u16, c as u8, 0, &[])); }
        if c.is_ascii_digit() { return Some(ch(0x88, c as u16, c as u8, 0, &[])); }
        if ";,.%/!?()[]{}'\"&#@".contains(c) { return Some(ch(0x82, c as u16, c as u8, 0, &[])); }
        let c = match c { '−' | '–' | '\u{2010}' | '\u{2011}' => '-', '∆' | '△' | '▵' => 'Δ', 'Ω' => 'Ω', 'µ' => 'μ', '·' | '∙' | '•' => '⋅', '∗' => '*', '∣' => '|', '⩾' | '≧' => '≥', '⩽' | '≦' => '≤', '⟶' => '→', '⟹' => '⇒', '⟺' => '⇔', '\u{ba}' => '°', 'ε' | 'ϵ' => 'ε', '∅' | 'Ø' | 'ø' => '∅', '⟂' => '⊥', '¬' => '¬', '∶' => ':', _ => c };
        if let Some(x) = EX.iter().find(|x| x.1 as u32 == c as u32) { return Some(ch(0x8b, x.1, x.2, 0, &[])); }
        match c {
            '⊄' => return Some(ch(0x86, 0x2284, 0xcb, 0, &[])), '≢' | '≉' | '⊅' | '∌' | '≄' => return self.ky(match c { '≢' => '≡', '≉' => '≈', '⊅' => '⊃', '∌' => '∋', _ => '≃' }).and_then(|b| gan(&b, 10)),
            'ℓ' => return sym("\\ell"), '∽' => return self.ky('~'), 'ℝ' => return self.so_tap('R').ok(), 'ℤ' => return self.so_tap('Z').ok(), 'ℕ' => return self.so_tap('N').ok(), 'ℚ' => return self.so_tap('Q').ok(), 'ℂ' => return self.so_tap('C').ok(),
            '\\' | '∖' => return Some(ch(0x81, 0x5c, 0x5c, 0, &[])), '~' | '∼' => return Some(ch(0x82, 0x7e, 0x7e, 0, &[])),
            '∥' | '‖' => return Some(self.song_song()), '’' => return Some(ch(0x86, 0x2032, 0xa2, 0, &[])), 'ℎ' => return self.ky('h'),
            '\u{2061}'..='\u{2064}' | '\u{200b}'..='\u{200f}' | '\u{feff}' | '\n' | '\t' => return Some(vec![]),
            ' ' | '\u{a0}' | '\u{2002}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => return Some(vec![]), _ => {}
        }
        if c.is_ascii() { if let Some(b) = sym(c.encode_utf8(&mut [0; 4])) { return Some(b); } }
        if let Some(x) = GR.iter().find(|x| x.1 == c) { return Some(ch(0x84, c as u16, x.2, 0, &[])); }
        if let Some(x) = GRH.iter().find(|x| x.1 == c) { return Some(ch(0x85, c as u16, x.2, 0, &[])); }
        if let Some(x) = SYM.iter().find(|x| x.1 as u32 == c as u32) { return Some(ch(0x86, x.1, x.2, 0, &[])); }
        if let Some(x) = KHAC.iter().find(|x| x.1 as u32 == c as u32) { return Some(self.o(x)); }
        match chu_toan(c) { Some(('b', k)) => return self.so_tap(k).ok(), Some(('c', k)) => return k.is_ascii_uppercase().then(|| self.viet_tay(k)), Some(('f', k)) => return self.fraktur(k).ok(), Some((_, k)) => return self.ky(k), None => {} }
        let u = c as u32;
        if (0x1d434..0x1d434 + 52).contains(&u) || (0x1d400..0x1d400 + 52).contains(&u) || (0x1d468..0x1d468 + 52).contains(&u) {
            let k = ((u - if u < 0x1d434 { 0x1d400 } else if u < 0x1d468 { 0x1d434 } else { 0x1d468 }) % 52) as u8;
            return self.ky(if k < 26 { b'A' + k } else { b'a' + k - 26 } as char);
        }
        None
    }
    fn song_song(&mut self) -> B { let a = self.ext(7, 2, 0x7c, 0x7c); let b = self.ext(7, 2, 0x7c, 0x7c); [CACH, &a, &b, CACH].concat() }
    /// Chu thuong trong cong thuc, ke ca tieng Viet
    fn chu(&mut self, t: &str) -> R<B> {
        let mut o = vec![]; let t = &crate::viet::ghep(t);
        let viet = crate::viet::co_viet(t); if viet && !crate::viet::co_font() { return Err("có chữ tiếng Việt trong công thức nhưng máy chưa cài phần tiếng Việt: chạy lại bộ cài TDE Tools và để dấu tích \"Cài tiếng Việt cho MathType\"".into()) }
        for c in t.chars() {
            if let (true, Some((f, k))) = (viet, crate::viet::o_chu(if c == '\u{a0}' || c.is_ascii_control() { ' ' } else { c })) { o.extend(self.ext(8 + f as u8, 0, c as u16, k)); continue; }
            if c.is_ascii() && !c.is_ascii_control() { o.extend(ch(0x81, c as u16, c as u8, 0, &[])) }
            else if c == '\u{a0}' || c.is_ascii_control() { o.extend(ch(0x81, 0x20, 0x20, 0, &[])) }
            else if tieng_viet(c) { return Err(format!("chưa hỗ trợ chữ \"{c}\"")) }
            else if c.is_alphabetic() && !('\u{370}'..='\u{3ff}').contains(&c) && (c as u32) < 0x1f00 && !('\u{300}'..='\u{36f}').contains(&c) { let m = (c as u16).to_le_bytes(); o.extend([2, 0, 0x81, m[0], m[1]]) }
            else { o.extend(self.ky(c).ok_or(format!("chưa hỗ trợ ký hiệu \"{c}\""))?) }
        }
        Ok(o)
    }
}
/// Chu ma font Euclid khong co
pub fn tieng_viet(c: char) -> bool { matches!(c, '\u{100}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}' | '\u{300}'..='\u{304}' | '\u{306}'..='\u{36f}') }
fn bang(h: &[Vec<B>]) -> B { bang_ke(h, &[], &[]) }
/// ngang, doc: duong ke nam truoc hang / cot thu may
fn bang_ke(h: &[Vec<B>], ngang: &[usize], doc: &[usize]) -> B {
    let (n, m) = (h.len(), h.iter().map(Vec::len).max().unwrap_or(1));
    let vien = |k: usize, v: &[usize]| { let mut o = vec![0u8; (2 * (k + 1) + 7) / 8]; for &x in v { if x <= k { o[x / 4] |= 1 << (2 * (x % 4)) } } o };
    let mut b = [vec![5, 0, 1, 0, 1, n as u8, m as u8], vien(n, ngang), vien(m, doc)].concat();
    for r in h { for j in 0..m { match r.get(j) { Some(x) => b.extend(dong(x)), None => b.extend(NUL) } } }
    b.push(0); b
}
fn chong(h: &[B]) -> B { [vec![4, 0, 1, 1], h.iter().flat_map(|x| dong(x)).collect(), vec![0]].concat() }
fn hang(h: &[Vec<B>]) -> B { if h.iter().all(|r| r.len() == 1) { chong(&h.iter().map(|r| r[0].clone()).collect::<Vec<_>>()) } else { bang(h) } }
fn mot_ben(c: char, b: &[u8]) -> B { tm(if c == '{' { 2 } else { 3 }, 1, &[dong(b), fc(c as u16)].concat()) }

pub fn goi(than: B) -> B { [PHAN_DAU, &dong(&than), &[0]].concat() }

// ------------------------------------------------------------------ TeX
fn rx(k: usize) -> &'static Regex {
    static R: OnceLock<Vec<Regex>> = OnceLock::new();
    &R.get_or_init(|| [
        r"\s*/\s?/\s*", r"\\(?:left|right)\s*\|", r"(\\(?:left|right)\s*\|)|\|\|", r"\|([^|]{1,40})\|", r"\\(?:left|right)(\s*)(\\?.)", r"\\[lr]([^a-zA-Z]|$)",
        r"(\{\})?\^(\{\s*\\(?:circ|degree)\s*\}|\\(?:circ|degree)\b)", r"\\[a-zA-Z]+\*?|\\.|\d+(?:,\d+)*|(?s:.)",
        r"\\begin\s*\{(align\*?|aligned|gathered|gather\*?|split|multline\*?|equation\*?|matrix|smallmatrix|cases|dcases|rcases|array|[pbvBV]matrix|eqnarray\*?)\}(\s*\{[lcr| ]+\})?", r"\\left\s*\|", r"\\right\s*\|"].iter().map(|x| Regex::new(x).unwrap()).collect())[k]
}

/// Co \\\\ nam ngoai moi cap { }
fn xuong_dong(t: &str) -> bool { let mut sau = 0; for m in rx(7).find_iter(t) { match m.as_str() { "{" => sau += 1, "}" => sau -= 1, "\\\\" if sau == 0 => return true, _ => {} } } false }
/// \| hay \Vert: cap bao quanh mot bieu thuc la do dai (\chuan{..}), con lai la dau song song
fn do_dai(t: &str) -> String {
    static R: OnceLock<Regex> = OnceLock::new(); let r = R.get_or_init(|| Regex::new(r"\\\\|\\left\s*(?:\\\||\\[lr]?Vert\b)|\\right\s*(?:\\\||\\[lr]?Vert\b)|\\[lr]?Vert\b|\\\|").unwrap());
    const MO: char = '\u{2}'; const DONG: char = '\u{3}'; const RIENG: char = '\u{4}';
    let mut t = r.replace_all(t, |m: &regex::Captures| { let x = &m[0]; if x == "\\\\" { x.to_string() } else if x.starts_with("\\left") || x == "\\lVert" { MO.into() } else if x.starts_with("\\right") || x == "\\rVert" { DONG.into() } else { RIENG.into() } }).into_owned();
    if !t.contains([MO, DONG, RIENG]) { return t; }
    let v: Vec<usize> = t.match_indices(RIENG).map(|x| x.0).collect();
    let cap = v.len() % 2 == 0 && v.chunks(2).all(|c| {
        let trong = &t[c[0] + 1..c[1]]; let mut sau = 0; let phay = trong.chars().any(|x| { match x { '(' | '{' | '[' => sau += 1, ')' | '}' | ']' => sau -= 1, _ => {} } sau == 0 && matches!(x, ',' | ';') });
        let (truoc, sau) = (t[..c[0]].trim_end().chars().last(), t[c[1] + 1..].trim_start().chars().next());
        !trong.trim().is_empty() && !phay && !(truoc.is_some_and(char::is_alphanumeric) && sau.is_some_and(char::is_alphanumeric))
    });
    if cap { for (k, &i) in v.iter().enumerate() { t.replace_range(i..i + 1, if k % 2 == 0 { "\u{2}" } else { "\u{3}" }) } } else { t = t.replace(RIENG, "\\parallel ") }
    if t.matches(MO).count() == t.matches(DONG).count() { t.replace(MO, "\\chuan{").replace(DONG, "}") } else { t.replace([MO, DONG], "\\parallel ") }
}

fn moi_truong(t: &str) -> R<String> {
    let mut t = t.to_string();
    while let Some(m) = rx(8).captures_iter(&t).last() {                // moi truong trong cung truoc
        let (a, b, ten) = (m.get(0).unwrap().start(), m.get(0).unwrap().end(), m[1].to_string());
        let dongs = format!("\\end{{{ten}}}");
        let e = t[b..].find(&dongs).ok_or(format!("thiếu {dongs}"))? + b;
        let mut th = t[b..e].trim().to_string(); if th.ends_with("\\\\") { th.truncate(th.len() - 2) }
        if ten.starts_with("align") || ten.starts_with("gather") || ten.starts_with("eqn") || ten == "split" || ten.starts_with("multline") { th = th.replace('&', "") }
        let (truoc, sau) = (&t[..a], &t[e + dongs.len()..]);
        let sr = sau.trim_start().strip_prefix("\\right").map(str::trim_start);
        let bo = |m: &str| truoc.trim_end().strip_suffix(m).map(str::trim_end).and_then(|x| x.strip_suffix("\\left")).map(ToString::to_string);
        if ten.starts_with("equation") && !xuong_dong(&th) { t = format!("{truoc}{th}{sau}"); continue; }
        t = match (sr.and_then(|x| x.strip_prefix('.')), bo("\\{"), bo("[")) {
            (Some(s), Some(p), _) => format!("{p}\\he{{{th}}}{s}"),
            (Some(s), _, Some(p)) => format!("{p}\\hoac{{{th}}}{s}"),
            _ if m.get(2).is_some_and(|x| x.as_str().contains('|')) || (!ten.ends_with("cases") && th.contains("\\hline")) => {
                let (mut ke, mut c) = (String::new(), 0); for x in m.get(2).map_or("", |x| x.as_str()).chars() { match x { '|' => if !ke.ends_with(&format!("{c},")) { ke += &format!("{c},") }, 'l' | 'c' | 'r' => c += 1, _ => {} } }
                format!("{truoc}\\khung{{{ke}}}{{{th}}}{sau}")
            }
            _ => { let (x, y) = match ten.as_str() { "cases" | "dcases" => ("\\he{", "}"), "rcases" => ("\\motphia{>r}{\\bang{", "}}"), "Vmatrix" => ("\\chuan{\\bang{", "}}"), "Bmatrix" => ("\\{\\bang{", "}\\}"), "pmatrix" => ("(\\bang{", "})"), "bmatrix" => ("[\\bang{", "}]"), "vmatrix" => ("\\tri{\\bang{", "}}"), _ => ("\\bang{", "}") }; format!("{truoc}{x}{th}{y}{sau}") }
        };
    }
    Ok(t)
}

/// \left. x \right| va \left\{ x \right. (khong phai moi truong): khuon ngoac mot ben
fn mot_phia(t: &str) -> String {
    static R: OnceLock<Regex> = OnceLock::new(); let r = R.get_or_init(|| Regex::new(r"\\(left|right)\s*(\\[a-zA-Z]+|\\.|[^\sa-zA-Z])").unwrap());
    let mut t = t.to_string();
    for _ in 0..50 {
        let mut st: Vec<(std::ops::Range<usize>, String)> = vec![]; let mut thay = None;
        for c in r.captures_iter(&t) {
            let (g, d) = (c.get(0).unwrap().range(), c[2].to_string());
            if &c[1] == "left" { st.push((g, d)); continue; }
            let Some((a, m)) = st.pop() else { break };
            if m != "." && d != "." { continue; }
            let k = match (m.as_str(), d.as_str()) { (".", ".") => Some(""), (".", "|") => Some("\\motphia{>g}"), (".", "\\}") => Some("\\motphia{>r}"), (".", ")") => Some("\\motphia{>)}"), (".", "]") => Some("\\motphia{>]}"), ("|", ".") => Some("\\motphia{<g}"), ("\\{", ".") => Some("\\motphia{<l}"), ("(", ".") => Some("\\motphia{<(}"), ("[", ".") => Some("\\motphia{<[}"), _ => None };
            if let Some(k) = k { thay = Some(format!("{}{k}{{{}}}{}", &t[..a.start], &t[a.end..g.start], &t[g.end..])); break; }
        }
        match thay { Some(x) => t = x, None => break }
    }
    t
}

/// Chu Viet go tran trong $..$ thi tu dua vao \text{..}: x=1 hoặc x=2. Tu khong dau dung canh ("không gian mẫu") di theo; chu mot ky tu, chu hoa (SA), ten ham van la toan
fn boc_viet(t: &str) -> String {
    let t = crate::viet::ghep(t); if !crate::viet::co_viet(&t) { return t; }
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"\\(?:text|textrm|textbf|textit|mbox|mathrm|operatorname)\s*\{[^}]*\}|\\[a-zA-Z]+|\p{L}+(?:[ \u{a0}]+\p{L}+)*").unwrap());
    let (mut o, mut j) = (String::new(), 0);
    for m in r.find_iter(&t) {
        o += &t[j..m.start()]; j = m.end(); let x = m.as_str();
        if x.starts_with('\\') || !crate::viet::co_viet(x) { o += x; continue; }
        let tu: Vec<&str> = x.split([' ', '\u{a0}']).filter(|x| !x.is_empty()).collect();
        let la = |w: &str| crate::viet::co_viet(w) || (w.len() > 1 && w.chars().all(|c| c.is_ascii_lowercase()) && !HAM.contains(&w));
        let (mut k, mut ra) = (0, vec![]);
        while k < tu.len() {
            let mut e = k; while e < tu.len() && la(tu[e]) { e += 1 }
            if e > k && tu[k..e].iter().any(|w| crate::viet::co_viet(w)) { ra.push((tu[k..e].join(" "), true)); k = e } else { ra.push((tu[k].to_string(), false)); k += 1 }
        }
        let (n, dau, cuoi) = (ra.len(), t[..m.start()].ends_with([' ', '\u{a0}']), t[m.end()..].starts_with([' ', '\u{a0}']));
        for (i, (w, v)) in ra.into_iter().enumerate() {
            if v { o += &format!("\\text{{{}{w}{}}}", if i > 0 || dau { " " } else { "" }, if i + 1 < n || cuoi { " " } else { "" }) } else { if i > 0 { o.push(' ') } o += &w }
        }
    }
    o += &t[j..]; o
}

fn chuan_hoa(t: &str) -> R<String> {
    let mut t = boc_viet(t).replace(['–', '−'], "-").replace("\\limits", "").replace("\\nolimits", "");
    static R: OnceLock<[Regex; 6]> = OnceLock::new();
    let r = R.get_or_init(|| [r"\\(?:big|Big|bigg|Bigg)[lrm]?([^a-zA-Z])", r"\\[lr]vert\b ?", r"\\(?:overset|stackrel)\s*(?:\{\s*\\(?:small)?frown\s*\}|\\(?:small)?frown\b)", r"\\(?:overset|stackrel)\s*(?:\{\s*\\(?:to|rightarrow|longrightarrow)\s*\}|\\(?:to|rightarrow|longrightarrow)\b)", r"\\middle\s*", r"\\mathbb\s*\{\s*([A-Z])\s*([\^_][^{}]+)\}"].map(|x| Regex::new(x).unwrap()));
    t = r[0].replace_all(&t, "$1").into_owned(); t = r[1].replace_all(&t, "|").into_owned(); t = r[2].replace_all(&t, "\\overparen ").into_owned(); t = r[3].replace_all(&t, "\\vec ").into_owned();
    t = r[4].replace_all(&t, "").into_owned(); t = r[5].replace_all(&t, "\\mathbb{$1}$2").into_owned(); t = do_dai(&t);
    t = rx(0).replace_all(&t, "\\parallel ").into_owned();
    let x = rx(1).replace_all(&t, "").into_owned();
    if x.contains("||") && !x.replace("||", "").contains('|') { t = rx(2).replace_all(&t, |m: &regex::Captures| m.get(1).map_or("\\parallel ".into(), |g| g.as_str().to_string())).into_owned() }
    t = mot_phia(&moi_truong(&t)?);
    t = rx(9).replace_all(&t, "\\tri{").into_owned(); t = rx(10).replace_all(&t, "}").into_owned();
    t = rx(3).replace_all(&t, "\\tri{$1}").into_owned();
    t = rx(4).replace_all(&t, |m: &regex::Captures| if &m[2] == "." { String::new() } else if m[1].is_empty() && m[2].starts_with(|c: char| c.is_ascii_alphabetic()) { m[0].to_string() } else { m[2].to_string() }).into_owned();
    t = rx(5).replace_all(&t, "$1").into_owned();
    Ok(rx(6).replace_all(&t, "°").into_owned())
}

/// red, blue, #FF0000...
fn mau_ten(t: &str) -> Option<[u8; 3]> {
    let t = t.trim().trim_start_matches('#').to_lowercase(); let h = |k: usize| u8::from_str_radix(t.get(k..k + 2)?, 16).ok();
    Some(match t.as_str() { "red" | "đỏ" => [255, 0, 0], "blue" => [0, 0, 255], "green" => [0, 128, 0], "black" => [0; 3], "magenta" => [255, 0, 255], "cyan" => [0, 255, 255], "orange" => [255, 128, 0], "violet" | "purple" => [128, 0, 128], "brown" => [128, 64, 0], "gray" | "grey" => [128; 3], _ if t.len() == 6 => [h(0)?, h(2)?, h(4)?], _ => return None })
}
/// Long qua chung nay tang thi thoi, khong thi het ngan xep va sap ca chuong trinh
const SAU: usize = 100;
const QUA_SAU: &str = "công thức lồng nhau quá nhiều tầng";
fn mot(cu: &mut Option<B>, moi: B, ten: &str) -> R<()> { if cu.is_some() { return Err(format!("hai {ten} liền nhau")); } *cu = Some(moi); Ok(()) }
struct Tex { k: Vec<String>, i: usize, b: Bo, sau: usize }
impl Tex {
    fn peek(&self) -> Option<&str> { self.k.get(self.i).map(String::as_str) }
    fn la(&self, x: &str) -> bool { self.peek() == Some(x) }
    fn trong(&mut self) { while self.peek().is_some_and(|x| x.trim().is_empty()) { self.i += 1 } }
    fn lay(&mut self) -> R<String> { self.i += 1; self.k.get(self.i - 1).cloned().ok_or("thiếu phần cuối".into()) }
    fn grp(&mut self) -> R<B> {
        self.trong();
        if self.la("{") {
            self.i += 1; let r = self.seq(&["}"])?;
            if !self.la("}") { return Err("thiếu }".into()); }
            self.i += 1; return Ok(r);
        }
        let m = self.atom()?; Ok(ghep(vec![m]))
    }
    /// Doi so khong ngoac cua \\frac, \\binom chi la mot chu so: \\frac12
    fn doi_so(&mut self) -> R<B> { self.trong(); if let Some(x) = self.peek().filter(|x| x.len() > 1 && x.as_bytes()[0].is_ascii_digit()).map(ToString::to_string) { self.k[self.i] = x[..1].into(); self.k.insert(self.i + 1, x[1..].into()) } self.grp() }
    /// Chu tho cua {ABC} hay cua mot chu dung ngay sau lenh
    fn mot_ten(&mut self) -> R<String> { self.trong(); if self.la("{") { self.tho() } else { self.lay() } }
    /// Ten ham co dieu kien viet ngay duoi: lim, max, sup
    fn duoi_ham(&mut self, f: B) -> R<B> { let s = self.i; self.trong(); if self.la("_") { self.i += 1; let g = self.nho()?; return Ok(self.b.duoi(&f, &g)); } self.i = s; Ok(f) }
    fn nho(&mut self) -> R<B> { self.b.cap += 1; let r = self.grp(); self.b.cap -= 1; r }
    fn tho(&mut self) -> R<String> {
        self.trong();
        if self.lay()? != "{" { return Err("thiếu {".into()); }
        let (mut o, mut sau) = (String::new(), 0);
        loop {
            let x = self.lay()?;
            if x == "{" { sau += 1; continue; }
            if x == "}" { if sau == 0 { return Ok(o); } sau -= 1; continue; }
            o += &x;
        }
    }
    fn rows(&mut self) -> R<Vec<Vec<B>>> { Ok(self.rows_ke()?.0) }
    /// Cac hang, va cac duong ke ngang \hline
    fn rows_ke(&mut self) -> R<(Vec<Vec<B>>, Vec<usize>)> {
        self.trong();
        if self.lay()? != "{" { return Err("thiếu {".into()); }
        let mut h: Vec<Vec<B>> = vec![vec![]]; let mut ke = vec![];
        loop {
            if h.last().unwrap().is_empty() { loop { let s = self.i; self.trong(); if self.la("\\hline") { self.i += 1; ke.push(h.len() - 1) } else { self.i = s; break } } }
            let c = self.seq(&["\\\\", "}", "&"])?; h.last_mut().unwrap().push(c);
            match self.lay()?.as_str() { "}" => { if h.len() > 1 && ke.contains(&(h.len() - 1)) && h.last().unwrap().iter().all(Vec::is_empty) { h.pop(); } return Ok((h, ke)) } "&" => {} _ => h.push(vec![]) }
        }
    }
    fn seq(&mut self, het: &[&str]) -> R<B> {
        let mut o = vec![]; let mau = self.b.dang;
        while let Some(truoc) = self.peek().map(ToString::to_string) {
            if het.contains(&truoc.as_str()) { break; }
            let mut a = self.atom()?; let mut n = 0u8;
            while self.la("'") || self.la("’") { self.i += 1; n += 1 }
            let chu = truoc.len() == 1 && truoc.as_bytes()[0].is_ascii_alphabetic();
            let mut them = vec![];
            if n > 0 && n < 3 && chu { let c = truoc.as_bytes()[0]; a = Muc::B(ch(0x83, c as u16, c, 0, &[6, 0, 4 + n, 0])) }
            else if n > 0 { let p: B = (0..n).flat_map(|_| sym("\\prime").unwrap()).collect(); them = self.b.chi_so(None, Some(p)) }
            let (mut sub, mut sup, s) = (None, None, self.i);
            self.trong();
            if !self.la("_") && !self.la("^") { self.i = s }
            while self.la("_") || self.la("^") { let c = self.lay()?; let g = self.nho()?; if c == "_" { mot(&mut sub, g, "chỉ số dưới")? } else { mot(&mut sup, g, "số mũ")? } }
            o.push(a); them.extend(self.b.chi_so(sub, sup)); if !them.is_empty() { o.push(Muc::B(them)) }
        }
        if self.b.dang != mau { self.b.dang = mau; o.push(Muc::B(vec![15, mau])) }
        Ok(ghep(o))
    }
    fn can_tren_duoi(&mut self) -> R<(Option<B>, Option<B>)> {
        let (mut lo, mut up) = (None, None);
        loop { self.trong(); if self.la("_") { self.i += 1; let g = self.nho()?; mot(&mut lo, g, "chỉ số dưới")? } else if self.la("^") { self.i += 1; let g = self.nho()?; mot(&mut up, g, "số mũ")? } else { return Ok((lo, up)); } }
    }
    fn atom(&mut self) -> R<Muc> { if self.sau >= SAU { return Err(QUA_SAU.into()); } self.sau += 1; let r = self.atom_(); self.sau -= 1; r }
    fn atom_(&mut self) -> R<Muc> {
        let k = self.lay()?; let k = ten_khac(&k);
        if let Some(x) = LENH_NGOAC.iter().find(|x| x.0 == k) { return Ok(if x.2 { Muc::Mo(x.1) } else { Muc::Dong(x.1) }); }
        match k {
            "(" => return Ok(Muc::Mo('(')), "[" => return Ok(Muc::Mo('[')), "\\{" => return Ok(Muc::Mo('{')),
            ")" => return Ok(Muc::Dong(')')), "]" => return Ok(Muc::Dong(']')), "\\}" => return Ok(Muc::Dong('}')),
            "}" => return Err("thừa }".into()),
            "{" => { self.i -= 1; return Ok(Muc::B(self.grp()?)); }
            _ => {}
        }
        if let Some(b) = self.atom_lenh1(&k)? { return Ok(Muc::B(b)); }
        if let Some(b) = self.atom_lenh2(&k)? { return Ok(Muc::B(b)); }
        Ok(Muc::B(self.atom_khac(&k)?))
    }
    fn atom_lenh1(&mut self, k: &str) -> R<Option<B>> {
        let b = match k {
            "\\tri" => { let g = self.grp()?; tm(4, 3, &[dong(&g), fc(0xec07), fc(0xec08)].concat()) }
            "\\he" => { let h = self.rows()?; mot_ben('{', &hang(&h)) }
            "\\hoac" => { let h = self.rows()?; mot_ben('[', &hang(&h)) }
            "\\bang" => { let h = self.rows()?; hang(&h) }
            "\\khung" => { let d: Vec<usize> = self.tho()?.split(',').filter_map(|x| x.trim().parse().ok()).collect(); let (h, n) = self.rows_ke()?; bang_ke(&h, &n, &d) }
            "\\motphia" => {
                let k = self.tho()?; let g = self.grp()?; let v = if k.starts_with('<') { 1 } else { 2 };
                let (s, c) = match &k[1..] { "g" => (4, if v == 1 { 0xec07 } else { 0xec08 }), "l" => (2, 0x7b), "r" => (2, 0x7d), "(" => (1, 0x28), ")" => (1, 0x29), "[" => (3, 0x5b), _ => (3, 0x5d) };
                tm(s, v, &[dong(&g), fc(c)].concat())
            }
            "\\binom" => { let a = self.doi_so()?; let c = self.doi_so()?; tm(1, 3, &[dong(&chong(&[a, c])), fc(0x28), fc(0x29)].concat()) }
            "\\underline" => { let g = self.grp()?; tm(12, 0, &dong(&g)) }
            "\\overparen" => { let g = self.grp()?; tm(34, 0, &[dong(&g), fc(0x2322)].concat()) }
            "\\widetilde" => { let g = self.grp()?; tm(32, 0, &[dong(&g), fc(0x303)].concat()) }
            "\\overleftarrow" => { let g = self.grp()?; tm(31, 1, &[dong(&g), fc(0x20d6)].concat()) }
            "\\overleftrightarrow" => { let g = self.grp()?; tm(31, 3, &[dong(&g), fc(0x20e1)].concat()) }
            "\\boxed" | "\\fbox" => { let g = self.grp()?; tm(37, 0x1e, &dong(&g)) }
            "\\cancel" | "\\bcancel" | "\\xcancel" => { let g = self.grp()?; tm(36, match k { "\\cancel" => 2, "\\bcancel" => 4, _ => 6 }, &dong(&g)) }
            "\\overset" => { let dk = self.nho()?; let g = self.grp()?; self.b.tren(&g, &dk) }
            "\\overbrace" | "\\underbrace" => { let g = self.grp()?; let (lo, up) = self.can_tren_duoi()?; self.b.ngoac_ngang(k == "\\overbrace", &g, up.or(lo)) }
            "\\underset" => { let dk = self.nho()?; let g = self.grp()?; self.b.duoi(&g, &dk) }
            _ => return Ok(None),
        };
        Ok(Some(b))
    }
    fn atom_lenh2(&mut self, k: &str) -> R<Option<B>> {
        let b = match k {
            "\\textcolor" | "\\color" => {
                let c = self.tho()?; let c = mau_ten(&c).ok_or(format!("chưa hỗ trợ màu {c}"))?; self.trong();
                if k == "\\color" && !self.la("{") { return Ok(Some(self.b.mau(c))); }
                let cu = self.b.dang; let a = self.b.mau(c); let g = self.grp()?; self.b.dang = cu; [a, g, vec![15, cu]].concat()
            }
            "\\hspace" | "\\hspace*" => { self.tho()?; CACH.to_vec() }
            "\\bmod" => [CACH.to_vec(), ham("mod"), CACH.to_vec()].concat(),
            "\\frac" => { let a = self.doi_so()?; let c = self.doi_so()?; tm(11, 0, &[dong(&a), dong(&c)].concat()) }
            "\\sqrt" => {
                self.trong(); let mut n = None;
                if self.la("[") { self.i += 1; self.b.cap += 1; let r = self.seq(&["]"]); self.b.cap -= 1; n = Some(r?); self.lay()?; }
                let g = self.grp()?; self.b.can(&g, n)
            }
            "\\overline" => { let g = self.grp()?; tm(13, 0, &dong(&g)) }
            "\\overrightarrow" | "\\vec" => { let g = self.grp()?; tm(31, 2, &[dong(&g), fc(0x20d7)].concat()) }
            "\\widehat" => { let g = self.grp()?; tm(33, 0, &[dong(&g), fc(0x302)].concat()) }
            "\\int" | "\\sum" | "\\prod" | "\\coprod" | "\\bigcup" | "\\bigcap" => { let (lo, up) = self.can_tren_duoi()?; let g = if self.la("{") { self.grp()? } else { vec![] };
                if (k.starts_with("\\big") || k == "\\coprod") && lo.is_none() && up.is_none() { let (m, o) = match k { "\\bigcup" => (0x22c3, 0x55), "\\bigcap" => (0x22c2, 0x49), _ => (0x2210, 0x43) }; return Ok(Some([ch(0x8b, m, o, 0, &[]), g].concat())); }        // khuon khong can lam MathType sap
                self.b.lon(match k { "\\int" => '∫', "\\sum" => '∑', "\\prod" => '∏', "\\coprod" => '∐', "\\bigcup" => '⋃', _ => '⋂' }, lo, up, &g)? }
            "\\mathop" | "\\mathrel" | "\\mathbin" | "\\mathord" | "\\mathopen" | "\\mathclose" | "\\mathinner" | "\\smash" | "\\mathbf" | "\\boldsymbol" | "\\mathit" => self.grp()?,
            "\\text" => { let t = self.tho()?; self.b.chu(&t)? }
            "\\mathrm" => { let t = self.tho()?; if la_ham(t.trim()) { ham(t.trim()) } else { self.b.chu(&t)? } }
            "\\parallel" => self.b.song_song(),
            "\\," => CACH.to_vec(),
            "\\setminus" => ch(0x81, 0x5c, 0x5c, 0, &[]),
            "\\sim" => ch(0x82, 0x7e, 0x7e, 0, &[]),
            "\\%" => ch(0x82, 0x25, 0x25, 0, &[]),
            _ => return Ok(None),
        };
        Ok(Some(b))
    }
    fn atom_khac(&mut self, k: &str) -> R<B> {
        if let Some(b) = self.them(k)? { return Ok(b); }
        let Some(t) = k.strip_prefix('\\') else {
            if let Some(x) = sym(k) { return Ok(x); }
            if k.chars().any(tieng_viet) || crate::viet::co_viet(k) { return Err("chữ tiếng Việt trong $...$ phải nằm trong \\text{...}".into()); }
            let mut o = vec![]; for c in k.chars() { o.extend(self.b.ky(c).ok_or(format!("chưa hỗ trợ ký hiệu \"{c}\""))?) } return Ok(o);
        };
        if la_ham(t) {
            let f = ham(t); if ["lim", "max", "min", "Max", "Min", "sup", "inf", "gcd", "det", "Pr"].contains(&t) { self.duoi_ham(f) } else { Ok(f) }
        } else if let Some(x) = GR.iter().find(|x| x.0 == t) { Ok(ch(0x84, x.1 as u16, x.2, 0, &[])) }
        else if let Some(x) = GRH.iter().find(|x| x.0 == t) { Ok(ch(0x85, x.1 as u16, x.2, 0, &[])) }
        else { self.b.ten(k).ok_or(format!("chưa hỗ trợ lệnh {k}").into()) }
    }
    /// Cac lenh it gap. De rieng, khong gop vao atom_: khung ham do ma phinh len thi cong thuc long nhau tran ngan xep
    #[inline(never)] fn them(&mut self, k: &str) -> R<Option<B>> {
        Ok(Some(match k {
            // khuon mui ten cung so voi mui ten tren dau, them 4 la nam duoi
            "\\underleftarrow" | "\\underrightarrow" | "\\underleftrightarrow" => { let g = self.grp()?; let (v, c) = match k { "\\underleftarrow" => (5, 0x20d6), "\\underrightarrow" => (6, 0x20d7), _ => (7, 0x20e1) }; tm(31, v, &[dong(&g), fc(c)].concat()) }
            "\\xrightarrow" | "\\xleftarrow" | "\\xleftrightarrow" | "\\xRightarrow" | "\\xLeftarrow" | "\\xLeftrightarrow" | "\\xlongequal" | "\\xrightleftharpoons" | "\\xrightleftarrows" => {
                self.trong(); let mut d = None; if self.la("[") { self.i += 1; self.b.cap += 1; let r = self.seq(&["]"]); self.b.cap -= 1; d = Some(r?); self.lay()?; } let g = self.nho()?;
                let c = match k { "\\xleftarrow" => '←', "\\xleftrightarrow" => '↔', "\\xrightleftharpoons" => '⇌', "\\xrightleftarrows" => '⇄', "\\xRightarrow" => '⇒', "\\xLeftarrow" => '⇐', "\\xLeftrightarrow" => '⇔', "\\xlongequal" => '=', _ => '→' };
                self.b.mui_ten(c, &g, d)
            }
            "\\dot" | "\\ddot" | "\\dddot" => { let g = self.grp()?; gan(&g, match k { "\\dot" => 2, "\\ddot" => 3, _ => 4 }).ok_or(format!("chưa hỗ trợ lệnh {k}"))? }
            "\\mathfrak" => { let t = self.mot_ten()?; let mut o = vec![]; for c in t.chars().filter(|c| *c != ' ') { o.extend(self.b.fraktur(c)?) } o }
            // MathType khong co cho trong rong bang mot bieu thuc
            "\\phantom" | "\\hphantom" => { self.mot_ten()?; CACH.to_vec() }
            "\\vphantom" | "\\label" => { self.mot_ten()?; vec![] }
            "\\tag" => { let t = self.tho()?; [CACH.to_vec(), CACH.to_vec(), self.b.chu(&format!("({t})"))?].concat() }
            "\\pmod" => { let g = self.grp()?; [CACH.to_vec(), CACH.to_vec(), tm(1, 3, &[dong(&[ham("mod"), CACH.to_vec(), g].concat()), fc(0x28), fc(0x29)].concat())].concat() }
            "\\limsup" | "\\liminf" => { let f = [ham("lim"), CACH.to_vec(), ham(&k[4..])].concat(); self.duoi_ham(f)? }
            "\\mathcal" => { let t = self.mot_ten()?; let mut o = vec![]; for c in t.trim().chars().filter(|c| *c != ' ') { if !c.is_ascii_uppercase() { return Err(format!("chưa hỗ trợ \\mathcal{{{t}}}")); } o.extend(self.b.viet_tay(c)) } o }
            "\\mathbb" => { let t = self.mot_ten()?; let mut o = vec![]; for c in t.chars().filter(|c| *c != ' ') { o.extend(self.b.so_tap(c)?) } if o.is_empty() { return Err(format!("\\mathbb{{{t}}} lạ")); } o }
            "\\not" => { self.trong(); let x = self.lay()?; let x = ten_khac(&x);
                if x == "\\subset" { ch(0x86, 0x2284, 0xcb, 0, &[]) } else if let Some(p) = PHU.iter().find(|p| p.0 == x) { self.b.ten(p.1).ok_or(format!("\\not{x} chưa hỗ trợ"))? } else { self.b.ten(x).and_then(|b| gan(&b, 10)).ok_or(format!("\\not{x} chưa hỗ trợ"))? } }
            "\\chuan" => { let g = self.grp()?; tm(5, 3, &[dong(&g), fc(NGOAC[1].3), fc(NGOAC[1].4)].concat()) }
            _ => return Ok(None),
        }))
    }
}

pub fn tu_tex(t: &str) -> R<B> {
    let k = rx(7).find_iter(&chuan_hoa(t)?).map(|x| x.as_str().to_string()).collect();
    let mut p = Tex { k, i: 0, b: Bo::default(), sau: 0 };
    let b = p.seq(&[])?;
    if b.is_empty() { return Err("công thức rỗng".into()); }
    Ok(p.b.xong(b))
}

// ------------------------------------------------------------------ OMML
struct Om<'a> { c: &'a Cay<'a>, b: Bo, sau: usize }
impl<'a> Om<'a> {
    fn t(&mut self, i: usize, ten: &str) -> R<B> { match self.c.con(i, ten) { Some(x) => self.day(x), None => Ok(vec![]) } }
    fn nho(&mut self, i: usize, ten: &str) -> R<B> { self.b.cap += 1; let r = self.t(i, ten); self.b.cap -= 1; r }
    fn pr(&self, i: usize, pr: &str, k: &str) -> Option<String> { self.c.con(i, pr).and_then(|p| self.c.con(p, k)).map(|x| self.c.tt(x, "m:val").unwrap_or("1".into())) }
    fn bat(&self, i: usize, pr: &str, k: &str) -> bool { self.pr(i, pr, k).is_some_and(|v| v != "0" && v != "off" && v != "false") }
    fn day(&mut self, i: usize) -> R<B> { let mut o = vec![]; for x in self.c.n[i].con.clone() { self.nut(x, &mut o)? } Ok(ghep(o)) }
    fn chu(&self, i: usize) -> String {
        self.c.chau(i).into_iter().filter(|&x| self.c.ten(x) == "m:t").map(|x| giai(&self.c.s[self.c.n[x].mo_het..self.c.n[x].dong])).collect()
    }
    fn run(&mut self, i: usize, o: &mut Vec<Muc>) -> R<()> {
        for x in &self.c.n[i].con { let t = self.c.ten(*x); if !["m:rPr", "w:rPr", "m:t", "w:br", "w:lastRenderedPageBreak"].contains(&t) { return Err(format!("có vật thể lạ <{t}> trong công thức")); } }
        let t = self.chu(i);
        if self.bat(i, "m:rPr", "m:nor") && !la_ham(t.trim()) { o.push(Muc::B(self.b.chu(&t)?)); return Ok(()); }
        let thang = self.pr(i, "m:rPr", "m:sty").as_deref() == Some("p");
        let bb = self.pr(i, "m:rPr", "m:scr").as_deref() == Some("double-struck");
        let vt = matches!(self.pr(i, "m:rPr", "m:scr").as_deref(), Some("script")); let fr = self.pr(i, "m:rPr", "m:scr").as_deref() == Some("fraktur"); let v: Vec<char> = t.chars().collect(); let mut j = 0;
        while j < v.len() {
            let c = v[j];
            if vt && c.is_ascii_uppercase() { let b = self.b.viet_tay(c); o.push(Muc::B(b)); j += 1; continue; }
            if fr && c.is_ascii_alphabetic() { let b = self.b.fraktur(c)?; o.push(Muc::B(b)); j += 1; continue; }
            if c.is_ascii_alphabetic() && !bb {
                let e = (j..v.len()).find(|&k| !v[k].is_ascii_alphabetic()).unwrap_or(v.len()); let w: String = v[j..e].iter().collect();
                if let Some(h) = HAM.iter().chain(HAM2).find(|h| w == **h).or_else(|| HAM.iter().find(|h| w.len() == h.len() + 1 && w.starts_with(**h))) { o.push(Muc::B(ham(h))); j += h.len(); continue; }
                if thang { o.push(Muc::B(self.b.chu(&w)?)); j = e; continue; }
            }
            j += 1;
            if let Some(m) = ngoac(c) { o.push(m); continue; }
            o.push(match c {
                '&' => continue,
                _ if bb && c.is_ascii_uppercase() => Muc::B(self.b.so_tap(c)?),
                _ => Muc::B(match self.b.ky(c) { Some(b) => b, None => self.b.chu(&c.to_string())? }),
            });
        }
        Ok(())
    }
    fn nut(&mut self, i: usize, o: &mut Vec<Muc>) -> R<()> { if self.sau >= SAU { return Err(QUA_SAU.into()); } self.sau += 1; let r = self.nut_(i, o); self.sau -= 1; r }
    fn nut_(&mut self, i: usize, o: &mut Vec<Muc>) -> R<()> {
        let c = self.c; let k = c.ten(i);
        if k == "m:r" { return self.run(i, o); }
        if let Some(r) = self.nut_chiso(i, o, k)? { if let Some(b) = r { o.push(Muc::B(b)); } return Ok(()); }
        if let Some(r) = self.nut_ngoac(i, o, k)? { if let Some(b) = r { o.push(Muc::B(b)); } return Ok(()); }
        if let Some(r) = self.nut_khac(i, k)? { if let Some(b) = r { o.push(Muc::B(b)); } return Ok(()); }
        Err(format!("chưa hỗ trợ <{k}>"))
    }
    fn nut_chiso(&mut self, i: usize, o: &mut Vec<Muc>, k: &str) -> R<Option<Option<B>>> {
        let b = match k {
            "m:f" => {
                let (a, d) = (self.t(i, "m:num")?, self.t(i, "m:den")?);
                match self.pr(i, "m:fPr", "m:type").as_deref() { Some("lin") | Some("skw") => [a, ch(0x82, 0x2f, 0x2f, 0, &[]), d].concat(), Some("noBar") => chong(&[a, d]), _ => tm(11, 0, &[dong(&a), dong(&d)].concat()) }
            }
            "m:sSup" if self.c.con(i, "m:sup").is_some_and(|x| ["∘", "°", "o"].contains(&self.chu(x).trim()) && (self.chu(x).trim() != "o" || self.c.con(i, "m:e").is_some_and(|e| self.chu(e).ends_with(|c: char| c.is_ascii_digit())))) => [self.t(i, "m:e")?, sym("°").unwrap()].concat(),
            // "(x+1)" roi mu dat tren rieng dau ")": van ghep thanh khuon ngoac
            "m:sSup" | "m:sSub" | "m:sSubSup" if self.c.con(i, "m:e").is_some_and(|x| [")", "]", "}"].contains(&self.chu(x).trim()) && self.c.n[x].con.iter().all(|&y| ["m:r", "m:ctrlPr"].contains(&self.c.ten(y)))) => {
                let d = self.c.con(i, "m:e").map(|x| self.chu(x)).unwrap_or_default().trim().chars().next().unwrap();
                let a = if self.c.con(i, "m:sub").is_some() { Some(self.nho(i, "m:sub")?) } else { None };
                let s = if self.c.con(i, "m:sup").is_some() { Some(self.nho(i, "m:sup")?) } else { None };
                o.push(Muc::Dong(d)); self.b.chi_so(a, s)
            }
            "m:sSup" => { let e = self.t(i, "m:e")?; let s = self.nho(i, "m:sup")?; [e, self.b.chi_so(None, Some(s))].concat() }
            "m:sSub" => { let e = self.t(i, "m:e")?; let s = self.nho(i, "m:sub")?; [e, self.b.chi_so(Some(s), None)].concat() }
            "m:sSubSup" => { let e = self.t(i, "m:e")?; let a = self.nho(i, "m:sub")?; let s = self.nho(i, "m:sup")?; [e, self.b.chi_so(Some(a), Some(s))].concat() }
            // chi so dung truoc chu: _2^4 He
            "m:sPre" => { let a = self.nho(i, "m:sub")?; let s = self.nho(i, "m:sup")?; let e = self.t(i, "m:e")?; let d = |x: B| if x.is_empty() { NUL.to_vec() } else { dong(&x) }; [tm(29, 1, &[self.b.co(1), d(a), d(s)].concat()), self.b.co(0), e].concat() }
            "m:phant" => if self.pr(i, "m:phantPr", "m:show").is_some_and(|v| v == "0" || v == "off" || v == "false") { CACH.to_vec() } else { self.t(i, "m:e")? },
            "m:rad" => { let e = self.t(i, "m:e")?; let d = self.nho(i, "m:deg")?; self.b.can(&e, if d.is_empty() || self.bat(i, "m:radPr", "m:degHide") { None } else { Some(d) }) }
            _ => return Ok(None),
        };
        Ok(Some(Some(b)))
    }
    fn nut_ngoac(&mut self, i: usize, o: &mut Vec<Muc>, k: &str) -> R<Option<Option<B>>> {
        if let Some(r) = self.nut_ngoac1(i, o, k)? { return Ok(Some(r)); }
        self.nut_ngoac2(i, o, k)
    }
    fn nut_ngoac1(&mut self, i: usize, _o: &mut Vec<Muc>, k: &str) -> R<Option<Option<B>>> {
        let b = match k {
            "m:d" => {
                let (mo, dg) = (self.pr(i, "m:dPr", "m:begChr"), self.pr(i, "m:dPr", "m:endChr"));
                let co = |k: &str| self.c.con(i, "m:dPr").and_then(|p| self.c.con(p, k)).is_some_and(|x| self.c.tt(x, "m:val").is_none());
                let mo = if co("m:begChr") { String::new() } else { mo.unwrap_or("(".into()) }; let dg = if co("m:endChr") { String::new() } else { dg.unwrap_or(")".into()) };
                let sep = self.pr(i, "m:dPr", "m:sepChr").unwrap_or("|".into());
                let mut th = vec![];
                for (n, x) in self.c.n[i].con.clone().into_iter().filter(|&x| self.c.ten(x) == "m:e").enumerate() {
                    if n > 0 { for c in sep.chars() { th.extend(self.b.ky(c).ok_or("dấu ngăn lạ")?) } }
                    th.extend(self.day(x)?);
                }
                match (mo.as_str(), dg.as_str()) {
                    ("{", "") => mot_ben('{', &th), ("[", "") => mot_ben('[', &th),
                    ("|", "|") | ("∣", "∣") => tm(4, 3, &[dong(&th), fc(0xec07), fc(0xec08)].concat()),
                    ("|", "") | ("∣", "") => tm(4, 1, &[dong(&th), fc(0xec07)].concat()), ("", "|") | ("", "∣") => tm(4, 2, &[dong(&th), fc(0xec08)].concat()), ("", "}") => tm(2, 2, &[dong(&th), fc(0x7d)].concat()),
                    ("", "") => th,
                    ("‖" | "∥", "‖" | "∥") => tm(5, 3, &[dong(&th), fc(NGOAC[1].3), fc(NGOAC[1].4)].concat()),
                    (a, z) if a.chars().count() <= 1 && z.chars().count() <= 1 => {
                        let kt = |s: &str| s.chars().next(); let mut v = vec![];
                        let dat = |b: &mut Bo, c: Option<char>, v: &mut Vec<Muc>| -> R<()> { if let Some(c) = c { v.push(match ngoac(c) { Some(m) => m, None => Muc::B(b.ky(c).ok_or(format!("ngoặc lạ {c}"))?) }) } Ok(()) };
                        dat(&mut self.b, kt(a), &mut v)?; v.push(Muc::B(th)); dat(&mut self.b, kt(z), &mut v)?;
                        ghep(v)
                    }
                    _ => return Err("ngoặc lạ".into()),
                }
            }
            "m:nary" => {
                let k = self.pr(i, "m:naryPr", "m:chr").and_then(|x| x.chars().next()).unwrap_or('∫');
                let lo = if self.bat(i, "m:naryPr", "m:subHide") { None } else { Some(self.nho(i, "m:sub")?).filter(|x| !x.is_empty()) };
                let up = if self.bat(i, "m:naryPr", "m:supHide") { None } else { Some(self.nho(i, "m:sup")?).filter(|x| !x.is_empty()) };
                let e = self.t(i, "m:e")?; if matches!(k, '⋃' | '⋂' | '∐') && lo.is_none() && up.is_none() { [self.b.ky(match k { '⋃' => '∪', '⋂' => '∩', _ => k }).unwrap_or_default(), e].concat() } else { self.b.lon(k, lo, up, &e)? }
            }
            "m:func" => {
                let f = self.c.con(i, "m:fName").map(|x| self.chu(x)).unwrap_or_default();
                let f = if la_ham(f.trim()) && self.c.con(i, "m:fName").is_some_and(|x| self.c.n[x].con.iter().all(|&y| ["m:r", "m:ctrlPr"].contains(&self.c.ten(y)))) { ham(f.trim()) } else { self.t(i, "m:fName")? };
                [f, self.t(i, "m:e")?].concat()
            }
            "m:limLow" => { let e = self.t(i, "m:e")?; let l = self.nho(i, "m:lim")?; self.b.duoi(&e, &l) }
            "m:limUpp" => { let e = self.t(i, "m:e")?; let l = self.nho(i, "m:lim")?; self.b.tren(&e, &l) }
            _ => return Ok(None),
        };
        Ok(Some(Some(b)))
    }
    fn nut_ngoac2(&mut self, i: usize, o: &mut Vec<Muc>, k: &str) -> R<Option<Option<B>>> {
        let b = match k {
            "m:bar" => { let e = self.t(i, "m:e")?; tm(if self.pr(i, "m:barPr", "m:pos").as_deref() == Some("top") { 13 } else { 12 }, 0, &dong(&e)) }
            "m:acc" => {
                let e = self.t(i, "m:e")?;
                match self.pr(i, "m:accPr", "m:chr").and_then(|x| x.chars().next()).unwrap_or('\u{302}') {
                    '\u{302}' | '^' => tm(33, 0, &[dong(&e), fc(0x302)].concat()), '\u{20d7}' | '→' => tm(31, 2, &[dong(&e), fc(0x20d7)].concat()),
                    '\u{303}' | '~' => tm(32, 0, &[dong(&e), fc(0x303)].concat()), '\u{311}' | '⏜' | '⌢' => tm(34, 0, &[dong(&e), fc(0x2322)].concat()), '\u{20d6}' => tm(31, 1, &[dong(&e), fc(0x20d6)].concat()), '\u{20e1}' => tm(31, 3, &[dong(&e), fc(0x20e1)].concat()),
                    c @ ('\u{307}' | '˙' | '\u{308}' | '¨' | '\u{20db}') => gan(&e, match c { '\u{307}' | '˙' => 2, '\u{20db}' => 4, _ => 3 }).ok_or("dấu chấm trên cả một cụm chữ chưa hỗ trợ")?,
                    '\u{305}' | '\u{304}' | '¯' => tm(13, 0, &dong(&e)), c => return Err(format!("dấu mũ U+{:04X} chưa hỗ trợ", c as u32)),
                }
            }
            "m:groupChr" if self.pr(i, "m:groupChrPr", "m:chr").as_deref() == Some("→") && self.pr(i, "m:groupChrPr", "m:pos").as_deref() == Some("top") => { let e = self.t(i, "m:e")?; tm(31, 2, &[dong(&e), fc(0x20d7)].concat()) }
            "m:groupChr" => {
                let tren = self.pr(i, "m:groupChrPr", "m:pos").as_deref() == Some("top"); let c = self.pr(i, "m:groupChrPr", "m:chr").and_then(|x| x.chars().next());
                // chu nam tren mui ten: mui ten dai co chu, nhu \\xrightarrow
                if let (Some(c @ ('→' | '←' | '↔' | '⇒' | '⇐' | '⇔' | '⇌' | '⇄' | '=')), false) = (c, tren) { let e = self.nho(i, "m:e")?; o.push(Muc::B(self.b.mui_ten(c, &e, None))); return Ok(Some(None)); }
                let e = self.t(i, "m:e")?;
                if let (Some(c @ ('←' | '↔')), true) = (c, tren) { o.push(Muc::B(tm(31, if c == '←' { 1 } else { 3 }, &[dong(&e), fc(if c == '←' { 0x20d6 } else { 0x20e1 })].concat()))); return Ok(Some(None)); }
                match (self.pr(i, "m:groupChrPr", "m:chr").as_deref(), tren) { (None | Some("⏟"), false) => self.b.ngoac_ngang(false, &e, None), (Some("⏞"), true) => self.b.ngoac_ngang(true, &e, None), (Some("⏜" | "⌢"), true) => tm(34, 0, &[dong(&e), fc(0x2322)].concat()), _ => return Err("có ký hiệu lạ trên đầu chữ".into()) }
            }
            _ => return Ok(None),
        };
        Ok(Some(Some(b)))
    }
    fn nut_khac(&mut self, i: usize, k: &str) -> R<Option<Option<B>>> {
        let b = match k {
            "m:eqArr" => { let mut h = vec![]; for x in self.c.n[i].con.clone() { if self.c.ten(x) == "m:e" { h.push(self.day(x)?) } } chong(&h) }
            "m:m" => {
                let mut h = vec![];
                for r in self.c.n[i].con.clone() { if self.c.ten(r) == "m:mr" { let mut v = vec![]; for x in self.c.n[r].con.clone() { if self.c.ten(x) == "m:e" { v.push(self.day(x)?) } } h.push(v) } }
                bang(&h)
            }
            "m:box" => self.t(i, "m:e")?,
            "m:borderBox" => { let e = self.t(i, "m:e")?; tm(37, 0x1e, &dong(&e)) }
            "m:oMath" | "m:e" | "w:ins" | "w:smartTag" => self.day(i)?,
            t if t.ends_with("Pr") || t.starts_with("w:bookmark") || t.starts_with("w:proofErr") || t == "w:del" => return Ok(Some(None)),
            _ => return Ok(None),
        };
        Ok(Some(Some(b)))
    }
}

pub enum Manh { Toan(B), Chu(String) }
/// Chu tieng Viet nam giua cong thuc duoc tach ra thanh chu Word thuong
pub fn tu_omml(c: &Cay, i: usize) -> R<Vec<Manh>> {
    let mut o = vec![]; let mut m = Om { c, b: Bo::default(), sau: 0 }; let mut v = vec![];
    fn xa(v: &mut Vec<Muc>, m: &mut Om, o: &mut Vec<Manh>) { let b = ghep(std::mem::take(v)); if !b.is_empty() { o.push(Manh::Toan(m.b.xong(b))) } m.b = Bo::default(); }
    for &x in &c.n[i].con {
        let t = if c.ten(x) == "m:r" { m.chu(x) } else { String::new() };
        if t.chars().any(tieng_viet) {
            xa(&mut v, &mut m, &mut o);
            match o.last_mut() { Some(Manh::Chu(s)) => s.push_str(&t), _ => o.push(Manh::Chu(t)) }
        } else { m.nut(x, &mut v)? }
    }
    xa(&mut v, &mut m, &mut o);
    Ok(o)
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Ten ham dung rieng trong Equation cua Word phai ra dung mot ham, nhu khi go TeX
    #[test] fn ham_dai_hon_ham_khac() { for t in ["sin", "sinh", "cosh", "tanh", "coth", "arcsin", "log"] { let x = format!("<m:oMath><m:r><m:t>{t}</m:t></m:r></m:oMath>"); let c = Cay::doc(&x).unwrap(); let v = tu_omml(&c, 1).unwrap(); let [Manh::Toan(b)] = &v[..] else { panic!("{t}") }; assert_eq!(*b, tu_tex(&format!("\\{t}")).unwrap(), "{t}") } }
    #[test] fn khong_mat_so_mu() { for t in ["x^2^3", "a_1_2", "\\int_0_1 x"] { assert!(tu_tex(t).unwrap_err().contains("liền nhau"), "{t}") } }
    #[test] fn mu_dung() { for t in ["x^2_1", "x_1^2", "f'^2", "{x^2}^3", "x^{2^3}", "\\int_0^1 xdx", "\\sum_{i=1}^n i", "90^\\circ", "f''(x)", "\\hat{A}^2"] { if let Err(e) = tu_tex(t) { panic!("{t}: {e}") } } }
    #[test] fn long_sau() { let s = |n: usize| format!("{}x{}", "{".repeat(n), "}".repeat(n)); assert!(tu_tex(&s(20000)).unwrap_err().contains("quá nhiều tầng")); assert!(tu_tex(&s(50)).is_ok()); assert!(tu_tex(&format!("{}x{}", "\\sqrt{".repeat(20000), "}".repeat(20000))).is_err()); }
    #[test] fn hay_gap() { for t in ["\\frac{a}{b}", "\\sqrt[3]{x}", "\\begin{cases}x+y=1\\\\x-y=2\\end{cases}", "\\left[\\begin{array}{l}x=1\\\\x=2\\end{array}\\right.", "\\left.F(x)\\right|_0^1", "\\overset{\\frown}{AB}", "\\mathcal{P}", "\\mathbb{R}\\setminus\\{1\\}", "\\lim_{x\\to 0}\\frac{\\sin x}{x}", "[a;b)", "|x-1|", "\\textcolor{red}{x}", "\\binom{n}{k}", "\\overrightarrow{AB}"] { if let Err(e) = tu_tex(t) { panic!("{t}: {e}") } } }
    /// Ma tra ve phai doc lai tron ven tu dau den cuoi
    fn tex(t: &str) -> B { let b = tu_tex(t).unwrap_or_else(|e| panic!("{t}: {e}")); assert!(crate::lo::nguyen_ven(&b), "{t}: mã hỏng"); b }
    fn om(x: &str) -> B { let x = format!("<m:oMath>{x}</m:oMath>"); let c = Cay::doc(&x).unwrap(); let v = tu_omml(&c, 1).unwrap_or_else(|e| panic!("{x}: {e}")); let [Manh::Toan(b)] = &v[..] else { panic!("{x}") }; assert!(crate::lo::nguyen_ven(b), "{x}: mã hỏng"); b.clone() }
    fn r(t: &str) -> String { format!("<m:r><m:t>{t}</m:t></m:r>") }
    #[test] fn ky_hieu_bo_sung() {
        for t in r"\tg x|\cotg x|\cosec x|\sec x|\csc x|\sup_{x} A|\inf A|\gcd(a,b)|\det A|\dim V|\ker f|\deg f|\arg z|\limsup_n a|\liminf_n a|a\pmod{5}|a\mod 5|\nparallel|\nmid|\nexists|\not\vdots|\not\equiv|\not\perp|\not\sim|\not\supset|\not\approx|\nsubseteq|\subsetneq|\supsetneq|\simeq|\asymp|\doteq|\triangleq|\ast|\star|\bullet|\odot|\ominus|\lnot|\top|\models|\vdash|\ni|\sqcup|\sqcap|\uplus|\lhd|\rhd|\smile|\frown|\measuredangle|\sphericalangle|\blacksquare|\blacktriangle|\triangledown|\diamond|\Diamond|\bigstar|\checkmark|\complement|\hbar|\Re z|\Im z|\aleph|\vartheta|\varrho|\varsigma|\varpi|\Upsilon|\upsilon|\iota|\pounds|\euro|\S|\dagger|\&|\#|\heartsuit|\spadesuit|\sharp|\Uparrow|\Downarrow|\updownarrow|\Updownarrow|\rightleftharpoons|\curvearrowright|\circlearrowleft|\nrightarrow|\Longrightarrow|\Longleftrightarrow|\impliedby|\longleftrightarrow|\coprod_{i=1}^n a|\xleftarrow{a}|\xleftarrow[b]{a}|\xleftrightarrow{a}|\xRightarrow{a}|\xlongequal{a}|\underleftarrow{AB}|\underrightarrow{AB}|\sum_{\substack{i<n\\j<n}} a|\hdots|\dotsc|\dotsb|\mathfrak{g}|\mathbb{P}|\mathbb{E}|\bm{v}|\mathsf{x}|\mathtt{x}|\cfrac{1}{2}|a\phantom{x}b|\tag{1}x|x\nonumber|\begin{Vmatrix}1&2\\3&4\end{Vmatrix}|\begin{Bmatrix}1&2\\3&4\end{Bmatrix}|\begin{smallmatrix}1&2\\3&4\end{smallmatrix}|\begin{split}a&=1\\b&=2\end{split}|\begin{equation}x=1\end{equation}|\begin{equation*}\begin{aligned}a&=1\\b&=2\end{aligned}\end{equation*}|\begin{dcases}a\\b\end{dcases}|\begin{rcases}a\\b\end{rcases}|\left(a\middle|b\right)|\dot{\theta}|\ddot\varphi|\dddot{x}".replace("\\middle|", "\\middle\u{1}").split('|') { tex(&t.replace('\u{1}', "|")); }
    }
    /// Hai cach viet phai ra dung mot ma
    #[test] fn cung_nghia() {
        for (a, b) in [(r"\frac12", r"\frac{1}{2}"), (r"\frac123", r"\frac{1}{2}3"), (r"\dfrac1{23}", r"\frac{1}{23}"), (r"\frac{1}23", r"\frac{1}{2}3"), (r"\mathbb R", r"\mathbb{R}"), (r"\mathbb{R^*}", r"\mathbb{R}^*"), (r"30\degree", "30°"), (r"30^\degree", r"30^\circ"), (r"30^{\degree}", r"30^\circ"),
            (r"a\not\parallel b", r"a\nparallel b"), (r"a\not\mid b", r"a\nmid b"), (r"\not\exists", r"\nexists"), (r"\not\subseteq", r"\nsubseteq"), (r"\not \in", r"\notin"), (r"a\Longrightarrow b", r"a\Rightarrow b"), (r"\displaystyle\frac{1}{2}", r"\frac{1}{2}"),
            (r"\left\lfloor x\right\rfloor", r"\lfloor x\rfloor"), (r"\left\langle a,b\right\rangle", r"\langle a,b\rangle"), (r"\big\lceil x\big\rceil", r"\lceil x\rceil"), (r"\left\|a\right\|", r"\|a\|"), (r"\lVert a\rVert", r"\|a\|"), (r"\Vert a\Vert", r"\|a\|"), (r"2\|a\|", r"2\lVert a\rVert"), (r"\begin{equation}x=1\end{equation}", "x=1"), (r"a \gt b", "a > b")] { assert_eq!(tex(a), tex(b), "{a}  <>  {b}") }
    }
    fn co(b: &[u8], m: &[u8]) -> bool { b.windows(m.len()).any(|x| x == m) }
    /// Ngoac la khuon tu co gian; ngoac le thanh khuon mot ben; \| giua hai ten duong thang van la song song
    #[test] fn ngoac_them() {
        for (t, m) in [(r"\lfloor x\rfloor", [3, 0, 6, 3]), (r"\lceil x\rceil", [3, 0, 7, 3]), (r"\langle x\rangle", [3, 0, 0, 3]), (r"\|x\|", [3, 0, 5, 3]), (r"\langle x", [3, 0, 0, 1]), (r"x\rangle", [3, 0, 0, 2]), (r"\lfloor x", [0x86, 0xf0, 0xf8, 0xeb]), (r"x\rceil", [0x86, 0xf9, 0xf8, 0xf9]), (r"(\lfloor x\rfloor)", [3, 0, 1, 3])] { assert!(co(&tex(t), &m), "{t}") }
        // ma ky tu ngoac lay dung bang cua MathType: sai ma thi no ve "(" ma khong bao, hoac sap
        for (t, a, z) in [(r"\lfloor x\rfloor", 0xf8f0u16, 0xf8fbu16), (r"\lceil x\rceil", 0xf8ee, 0xf8f9), (r"\langle x\rangle", 0x2329, 0x232a), (r"\|x\|", 0xec09, 0xec0a)] { assert!(co(&tex(t), &[fc(a), fc(z)].concat()), "{t}") }
        for t in [r"\coprod a", r"\bigcup A"] { let b = tex(t); assert!(!co(&b, &[3, 0, 18]) && !co(&b, &[3, 0, 19]), "{t}: khuôn không cận làm MathType sập") }
        for t in [r"\xRightarrow{a}", r"\xLeftarrow{a}", r"\xLeftrightarrow{a}"] { assert!(!co(&tex(t), &[3, 0, 14]), "{t}: khuôn mũi tên không có loại này") } assert!(co(&tex(r"\xrightleftharpoons{a}"), &[3, 0, 14, 6]));
        for t in [r"AB \| CD", r"a\|b, c\|d", r"a\|b\|c"] { assert!(!co(&tex(t), &[3, 0, 5]), "{t}"); assert_eq!(tex(t), tex(&t.replace(r"\|", r"\parallel ")), "{t}") }
        assert_eq!(tex(r"\begin{cases}x=1\\|y|=2\end{cases}"), tex(r"\begin{cases}x=1\\ |y|=2\end{cases}"));
    }
    /// Khuon lam MathType sap, va lenh khong co hinh trong bo Euclid: van bao, khong doan
    #[test] fn khong_nhan() { for t in [r"\iint_D f", r"\iiint_V f", r"\oint_C f", r"\hookrightarrow", r"\not\frac{1}{2}", r"\dot{AB}", r"\mathbb{x}"] { assert!(tu_tex(t).is_err(), "{t}") } }
    #[test] fn omml_bo_sung() {
        let acc = |c: &str, e: &str| format!(r#"<m:acc><m:accPr><m:chr m:val="{c}"/></m:accPr><m:e>{}</m:e></m:acc>"#, r(e));
        let d = |a: &str, z: &str| format!(r#"<m:d><m:dPr><m:begChr m:val="{a}"/><m:endChr m:val="{z}"/></m:dPr><m:e>{}</m:e></m:d>"#, r("x"));
        let nhom = |c: &str, p: &str| format!(r#"<m:groupChr><m:groupChrPr><m:chr m:val="{c}"/>{p}</m:groupChrPr><m:e>{}</m:e></m:groupChr>"#, r("a"));
        let tren = r#"<m:pos m:val="top"/>"#;
        for (x, t) in [(acc("\u{307}", "x"), r"\dot{x}"), (acc("\u{308}", "x"), r"\ddot{x}"), (acc("\u{20db}", "x"), r"\dddot{x}"), (acc("\u{307}", "θ"), r"\dot{\theta}"),
            (d("⌊", "⌋"), r"\lfloor x\rfloor"), (d("⌈", "⌉"), r"\lceil x\rceil"), (d("⟨", "⟩"), r"\langle x\rangle"), (d("〈", "〉"), r"\langle x\rangle"), (d("‖", "‖"), r"\lVert x\rVert"), (d("⌊", ""), r"\lfloor x"), (r("⌊x⌋"), r"\lfloor x\rfloor"),
            (nhom("→", ""), r"\xrightarrow{a}"), (nhom("⇒", ""), r"\xRightarrow{a}"), (nhom("←", tren), r"\overleftarrow{a}"), (nhom("↔", tren), r"\overleftrightarrow{a}"),
            (r("𝔸"), r"\mathbb{A}"), (r("ℙ"), r"\mathbb{P}"), (r("𝔤"), r"\mathfrak{g}"), (r("𝒫"), r"\mathcal{P}"), (r("ℒ"), r"\mathcal{L}"), (r("𝛼"), r"\alpha"), (r("𝟏"), "1"), (r("∤"), r"\nmid"), (r("∦"), r"\nparallel"), (r("∄"), r"\nexists"), (r("a≢b"), r"a\not\equiv b"), (r("a≉b"), r"a\not\approx b"), (r("A⊄B"), r"A\not\subset B"), (r("A⊅B"), r"A\not\supset B"), (r("a⟂b"), r"a\perp b"), (r("⊊"), r"\subsetneq"), (r("tg"), r"\tg"),
            (format!(r#"<m:r><m:rPr><m:scr m:val="fraktur"/></m:rPr><m:t>g</m:t></m:r>"#), r"\mathfrak{g}")] { assert_eq!(om(&x), tex(t), "{x}  <>  {t}") }
        // chi so dung truoc: khuon chi so co bit "dung truoc", roi moi den chu
        let x = om(&format!("<m:sPre><m:sub>{}</m:sub><m:sup>{}</m:sup><m:e>{}</m:e></m:sPre>", r("2"), r("4"), r("H"))); let (a, b) = (x.windows(4).position(|x| x == [3, 0, 29, 1]), x.windows(4).position(|x| x == [2, 4, 0x83, b'H'])); assert!(a.is_some() && a < b, "{a:?} {b:?}");
    }
}
