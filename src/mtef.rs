//! Dich TeX (kieu Toggle TeX) va Equation cua Word (OMML) sang MTEF 5.
use crate::{mt::PHAN_DAU, xml::{giai, Cay}};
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
const DONG_NGHIA: &[(&str, &str)] = &[
    ("\\leq", "\\le"), ("\\geq", "\\ge"), ("\\leqslant", "\\le"), ("\\geqslant", "\\ge"), ("\\neq", "\\ne"), ("\\mid", "|"), ("\\vert", "|"), ("\\backslash", "\\setminus"), ("\\bot", "\\perp"),
    ("\\bar", "\\overline"), ("\\emptyset", "\\varnothing"), ("\\dfrac", "\\frac"), ("\\tfrac", "\\frac"), ("\\rightarrow", "\\to"), ("\\longrightarrow", "\\to"), ("\\dots", "\\ldots"),
    ("\\cdots", "\\ldots"), ("\\hat", "\\widehat"), ("\\triangle", "\\Delta"), ("\\iff", "\\Leftrightarrow"), ("\\implies", "\\Rightarrow"), ("\\land", "\\wedge"), ("\\lor", "\\vee"),
    ("\\lbrack", "["), ("\\rbrack", "]"), ("\\lbrace", "\\{"), ("\\rbrace", "\\}"), ("\\operatorname", "\\mathrm"), ("\\textrm", "\\text"), ("\\rm", " "), ("\\displaystyle", " "),
    ("\\;", "\\,"), ("\\:", "\\,"), ("\\ ", "\\,"), ("~", "\\,"), ("\\quad", "\\,"), ("\\qquad", "\\,"), ("\\!", " ")];
const GR: &[(&str, char, u8)] = &[
    ("alpha", 'α', 0x61), ("beta", 'β', 0x62), ("gamma", 'γ', 0x67), ("delta", 'δ', 0x64), ("varepsilon", 'ε', 0x65), ("epsilon", 'ε', 0x65), ("theta", 'θ', 0x71), ("lambda", 'λ', 0x6c),
    ("mu", 'μ', 0x6d), ("pi", 'π', 0x70), ("rho", 'ρ', 0x72), ("sigma", 'σ', 0x73), ("varphi", 'φ', 0x6a), ("phi", 'ϕ', 0x66), ("omega", 'ω', 0x77), ("eta", 'η', 0x68), ("tau", 'τ', 0x74),
    ("xi", 'ξ', 0x78), ("psi", 'ψ', 0x79), ("nu", 'ν', 0x6e), ("kappa", 'κ', 0x6b), ("zeta", 'ζ', 0x7a), ("chi", 'χ', 0x63)];
const GRH: &[(&str, char, u8)] = &[
    ("Delta", 'Δ', 0x44), ("Omega", 'Ω', 0x57), ("Gamma", 'Γ', 0x47), ("Theta", 'Θ', 0x51), ("Lambda", 'Λ', 0x4c), ("Xi", 'Ξ', 0x58), ("Pi", 'Π', 0x50), ("Sigma", 'Σ', 0x53), ("Phi", 'Φ', 0x46), ("Psi", 'Ψ', 0x59)];
const HAM: &[&str] = &["arcsin", "arccos", "arctan", "sin", "cos", "tan", "cot", "lim", "log", "ln", "max", "min", "Max", "Min", "exp", "sinh", "cosh"];
const NUL: &[u8] = &[1, 1];
const CACH: &[u8] = &[2, 0, 0x98, 2, 0xef];

fn ch(tf: u8, mt: u16, pos: u8, opt: u8, emb: &[u8]) -> B {
    let m = mt.to_le_bytes();
    let mut o = vec![2, 4 | opt | !emb.is_empty() as u8, tf, m[0], m[1], pos]; o.extend(emb); o
}
fn dong(b: &[u8]) -> B { [&[1, 0], b, &[0]].concat() }
fn fc(c: u16) -> B { let m = c.to_le_bytes(); vec![2, 0, 0x96, m[0], m[1]] }
fn tm(sel: u8, var: u8, b: &[u8]) -> B { [&[3, 0, sel, var, 0], b, &[0]].concat() }
fn sym(k: &str) -> Option<B> { SYM.iter().find(|x| x.0 == k).map(|x| ch(0x86, x.1, x.2, 0, &[])) }
fn ham(t: &str) -> B { t.chars().enumerate().flat_map(|(i, c)| ch(0x82, c as u16, c as u8, if i == 0 { 2 } else { 0 }, &[])).collect() }

enum Muc { B(B), Mo(char), Dong(char) }

/// Cap ngoac khop thanh khuon ngoac tu co gian; ngoac le giu thanh ky tu
fn ghep(v: Vec<Muc>) -> B {
    let mut st: Vec<(Option<char>, B)> = vec![(None, vec![])];
    let le = |c: char| ch(0x82, c as u16, c as u8, 0, &[]);
    for m in v {
        match m {
            Muc::B(b) => st.last_mut().unwrap().1.extend(b),
            Muc::Mo(c) => st.push((Some(c), vec![])),
            Muc::Dong(c) => {
                if st.len() == 1 { st[0].1.extend(le(c)); continue; }
                let (o, b) = st.pop().unwrap(); let o = o.unwrap(); let t = &mut st.last_mut().unwrap().1;
                let k = match (o, c) { ('(', ')') => Some((1, 3)), ('{', '}') => Some((2, 3)), ('[', ']') => Some((3, 3)), ('[', ')') => Some((9, 0x12)), ('(', ']') => Some((9, 0x30)), _ => None };
                match k { Some((s, v)) => t.extend(tm(s, v, &[dong(&b), fc(o as u16), fc(c as u16)].concat())), None => { t.extend(le(o)); t.extend(b); t.extend(le(c)); } }
            }
        }
    }
    while st.len() > 1 { let (o, b) = st.pop().unwrap(); let t = &mut st.last_mut().unwrap().1; t.extend(le(o.unwrap())); t.extend(b); }
    st.pop().unwrap().1
}

/// Trang thai chung: co chu theo tang chi so, kieu font rieng da khai
#[derive(Default)]
struct Bo { cap: u8, kieu: Vec<(u8, u8)> }
impl Bo {
    fn co(&self, them: u8) -> B { vec![[0x0a, 0x0b, 0x0c][(self.cap + them).min(2) as usize]] }
    fn ext(&mut self, font: u8, kieu: u8, mt: u16, pos: u8) -> B {
        let mut d = vec![];
        if !self.kieu.contains(&(font, kieu)) {
            let mut i = font;
            if font > 5 {
                let mut f: Vec<u8> = self.kieu.iter().map(|x| x.0).filter(|&x| x > 5).collect(); f.dedup(); i = 6 + f.len() as u8;
                d.extend_from_slice(if font == 8 { b"\x11\x05MTNhanhViet\0" } else if font == 9 { b"\x11\x05MTNhanhHoa\0" } else if font == 6 { b"\x13EuclidMath2\0\x11\x07Euclid Math Two\0" } else { b"\x11\x05Cambria\0" });
            }
            self.kieu.push((font, kieu)); d.extend([8, i, kieu]);
        }
        let k = self.kieu.iter().position(|x| *x == (font, kieu)).unwrap() as u8;
        d.extend(ch(0x7f - k, mt, pos, 0, &[])); d
    }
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
        let (sel, var, mt, pos) = match k { '∫' => (15, 1, 0x222b, 0xf2), '∑' => (16, 0x40, 0x2211, 0xe5), '∏' => (17, 0x40, 0x220f, 0xd5), _ => return Err(format!("chưa hỗ trợ ký hiệu lớn {k}")) };
        let v = var | if lo.is_some() { 0x10 } else { 0 } | if up.is_some() { 0x20 } else { 0 };
        let d = |x: Option<B>| x.map_or(NUL.to_vec(), |b| dong(&b));
        Ok([tm(sel, v, &[dong(than), self.co(1), d(lo), d(up), vec![if self.cap > 0 { 0x0e } else { 0x0d }], ch(0x86, mt, pos, 0, &[])].concat()), self.co(0)].concat())
    }
    fn so_tap(&mut self, c: char) -> R<B> {
        let u = match c { 'Z' => 0x2124, 'R' => 0x211d, 'N' => 0x2115, 'Q' => 0x211a, 'C' => 0x2102, _ => return Err(format!("chưa hỗ trợ \\mathbb{{{c}}}")) };
        Ok(self.ext(6, 0, u, c as u8))
    }
    /// Mot ky tu Unicode; None: khong biet
    fn ky(&mut self, c: char) -> Option<B> {
        if c.is_ascii_alphabetic() { return Some(ch(0x83, c as u16, c as u8, 0, &[])); }
        if c.is_ascii_digit() { return Some(ch(0x88, c as u16, c as u8, 0, &[])); }
        if ";,.%/!?()[]{}'\"&#@".contains(c) { return Some(ch(0x82, c as u16, c as u8, 0, &[])); }
        let c = match c { '−' | '–' | '\u{2010}' | '\u{2011}' => '-', '∆' | '△' | '▵' => 'Δ', 'Ω' => 'Ω', 'µ' => 'μ', '·' | '∙' | '•' => '⋅', '∗' => '*', '∣' => '|', '⩾' | '≧' => '≥', '⩽' | '≦' => '≤', '⟶' => '→', '⟹' => '⇒', '⟺' => '⇔', '⋯' => '…', '\u{ba}' => '°', 'ε' | 'ϵ' => 'ε', '∅' | 'Ø' | 'ø' => '∅', '¬' => '¬', '∶' => ':', _ => c };
        match c {
            'ℝ' => return self.so_tap('R').ok(), 'ℤ' => return self.so_tap('Z').ok(), 'ℕ' => return self.so_tap('N').ok(), 'ℚ' => return self.so_tap('Q').ok(), 'ℂ' => return self.so_tap('C').ok(),
            '\\' | '∖' => return Some(ch(0x81, 0x5c, 0x5c, 0, &[])), '~' | '∼' => return Some(ch(0x82, 0x7e, 0x7e, 0, &[])),
            '∥' | '‖' => return Some(self.song_song()), '’' => return Some(ch(0x86, 0x2032, 0xa2, 0, &[])), 'ℎ' => return self.ky('h'),
            '\u{2061}'..='\u{2064}' | '\u{200b}'..='\u{200f}' | '\u{feff}' | '\n' | '\t' => return Some(vec![]),
            ' ' | '\u{a0}' | '\u{2002}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => return Some(vec![]), _ => {}
        }
        if c.is_ascii() { if let Some(b) = sym(c.encode_utf8(&mut [0; 4])) { return Some(b); } }
        if let Some(x) = GR.iter().find(|x| x.1 == c) { return Some(ch(0x84, c as u16, x.2, 0, &[])); }
        if let Some(x) = GRH.iter().find(|x| x.1 == c) { return Some(ch(0x85, c as u16, x.2, 0, &[])); }
        if let Some(x) = SYM.iter().find(|x| x.1 as u32 == c as u32) { return Some(ch(0x86, x.1, x.2, 0, &[])); }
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
        let viet = crate::viet::co_viet(t); if viet && !crate::viet::co_font() { return Err("có chữ tiếng Việt trong công thức nhưng máy chưa cài phần tiếng Việt: chạy lại bộ cài MT Nhanh và để dấu tích \"Cài tiếng Việt cho MathType\"".into()) }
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
fn bang(h: &[Vec<B>]) -> B {
    let (n, m) = (h.len(), h.iter().map(|r| r.len()).max().unwrap_or(1));
    let vien = |k: usize| vec![0u8; (2 * (k + 1) + 7) / 8];
    let mut b = [vec![5, 0, 1, 0, 1, n as u8, m as u8], vien(n), vien(m)].concat();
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
        r"(\{\})?\^(\{\s*\\circ\s*\}|\\circ\b)", r"\\[a-zA-Z]+\*?|\\.|\d+(?:,\d+)*|(?s:.)",
        r"\\begin\s*\{(align\*?|aligned|gathered|matrix|cases|array|pmatrix|bmatrix|vmatrix|eqnarray\*?)\}(\s*\{[lcr| ]+\})?", r"\\left\s*\|", r"\\right\s*\|"].iter().map(|x| Regex::new(x).unwrap()).collect())[k]
}

fn moi_truong(t: &str) -> R<String> {
    let mut t = t.to_string();
    while let Some(m) = rx(8).captures_iter(&t).last() {                // moi truong trong cung truoc
        let (a, b, ten) = (m.get(0).unwrap().start(), m.get(0).unwrap().end(), m[1].to_string());
        let dongs = format!("\\end{{{ten}}}");
        let e = t[b..].find(&dongs).ok_or(format!("thiếu {dongs}"))? + b;
        let mut th = t[b..e].trim().to_string(); if th.ends_with("\\\\") { th.truncate(th.len() - 2) }
        if ten.starts_with("align") || ten.starts_with("gather") || ten.starts_with("eqn") { th = th.replace('&', "") }
        let (truoc, sau) = (&t[..a], &t[e + dongs.len()..]);
        let sr = sau.trim_start().strip_prefix("\\right").map(|x| x.trim_start());
        let bo = |m: &str| truoc.trim_end().strip_suffix(m).map(|x| x.trim_end()).and_then(|x| x.strip_suffix("\\left")).map(|x| x.to_string());
        t = match (sr.and_then(|x| x.strip_prefix('.')), bo("\\{"), bo("[")) {
            (Some(s), Some(p), _) => format!("{p}\\he{{{th}}}{s}"),
            (Some(s), _, Some(p)) => format!("{p}\\hoac{{{th}}}{s}"),
            _ => { let (x, y) = match ten.as_str() { "cases" => ("\\he{", "}"), "pmatrix" => ("(\\bang{", "})"), "bmatrix" => ("[\\bang{", "}]"), "vmatrix" => ("\\tri{\\bang{", "}}"), _ => ("\\bang{", "}") }; format!("{truoc}{x}{th}{y}{sau}") }
        };
    }
    Ok(t)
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
    t = rx(0).replace_all(&t, "\\parallel ").into_owned();
    let x = rx(1).replace_all(&t, "").into_owned();
    if x.contains("||") && !x.replace("||", "").contains('|') { t = rx(2).replace_all(&t, |m: &regex::Captures| m.get(1).map_or("\\parallel ".into(), |g| g.as_str().to_string())).into_owned() }
    t = moi_truong(&t)?;
    t = rx(9).replace_all(&t, "\\tri{").into_owned(); t = rx(10).replace_all(&t, "}").into_owned();
    t = rx(3).replace_all(&t, "\\tri{$1}").into_owned();
    t = rx(4).replace_all(&t, |m: &regex::Captures| if &m[2] == "." { String::new() } else if m[1].is_empty() && m[2].starts_with(|c: char| c.is_ascii_alphabetic()) { m[0].to_string() } else { m[2].to_string() }).into_owned();
    t = rx(5).replace_all(&t, "$1").into_owned();
    Ok(rx(6).replace_all(&t, "°").into_owned())
}

struct Tex { k: Vec<String>, i: usize, b: Bo }
impl Tex {
    fn peek(&self) -> Option<&str> { self.k.get(self.i).map(|x| x.as_str()) }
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
    fn nho(&mut self) -> R<B> { self.b.cap += 1; let r = self.grp(); self.b.cap -= 1; r }
    fn tho(&mut self) -> R<String> {
        self.trong();
        if self.lay()? != "{" { return Err("thiếu {".into()); }
        let (mut o, mut sau) = (String::new(), 0);
        loop { let x = self.lay()?; if x == "{" { sau += 1; continue; } if x == "}" { if sau == 0 { return Ok(o); } sau -= 1; continue; } o += &x; }
    }
    fn rows(&mut self) -> R<Vec<Vec<B>>> {
        self.trong();
        if self.lay()? != "{" { return Err("thiếu {".into()); }
        let mut h = vec![vec![]];
        loop {
            let c = self.seq(&["\\\\", "}", "&"])?; h.last_mut().unwrap().push(c);
            match self.lay()?.as_str() { "}" => return Ok(h), "&" => {} _ => h.push(vec![]) }
        }
    }
    fn seq(&mut self, het: &[&str]) -> R<B> {
        let mut o = vec![];
        while let Some(truoc) = self.peek().map(|x| x.to_string()) {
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
            while self.la("_") || self.la("^") { let c = self.lay()?; let g = self.nho()?; if c == "_" { sub = Some(g) } else { sup = Some(g) } }
            o.push(a); them.extend(self.b.chi_so(sub, sup)); if !them.is_empty() { o.push(Muc::B(them)) }
        }
        Ok(ghep(o))
    }
    fn can_tren_duoi(&mut self) -> R<(Option<B>, Option<B>)> {
        let (mut lo, mut up) = (None, None);
        loop { self.trong(); if self.la("_") { self.i += 1; lo = Some(self.nho()?) } else if self.la("^") { self.i += 1; up = Some(self.nho()?) } else { return Ok((lo, up)); } }
    }
    fn atom(&mut self) -> R<Muc> {
        let k = self.lay()?; let k = DONG_NGHIA.iter().find(|x| x.0 == k).map_or(k.as_str(), |x| x.1);
        let b = match k {
            "(" => return Ok(Muc::Mo('(')), "[" => return Ok(Muc::Mo('[')), "\\{" => return Ok(Muc::Mo('{')),
            ")" => return Ok(Muc::Dong(')')), "]" => return Ok(Muc::Dong(']')), "\\}" => return Ok(Muc::Dong('}')),
            "}" => return Err("thừa }".into()),
            "{" => { self.i -= 1; self.grp()? }
            "\\tri" => { let g = self.grp()?; tm(4, 3, &[dong(&g), fc(0xec07), fc(0xec08)].concat()) }
            "\\he" => { let h = self.rows()?; mot_ben('{', &hang(&h)) }
            "\\hoac" => { let h = self.rows()?; mot_ben('[', &hang(&h)) }
            "\\bang" => { let h = self.rows()?; hang(&h) }
            "\\frac" => { let a = self.grp()?; let c = self.grp()?; tm(11, 0, &[dong(&a), dong(&c)].concat()) }
            "\\sqrt" => {
                self.trong(); let mut n = None;
                if self.la("[") { self.i += 1; self.b.cap += 1; let r = self.seq(&["]"]); self.b.cap -= 1; n = Some(r?); self.lay()?; }
                let g = self.grp()?; self.b.can(&g, n)
            }
            "\\overline" => { let g = self.grp()?; tm(13, 0, &dong(&g)) }
            "\\overrightarrow" | "\\vec" => { let g = self.grp()?; tm(31, 2, &[dong(&g), fc(0x20d7)].concat()) }
            "\\widehat" => { let g = self.grp()?; tm(33, 0, &[dong(&g), fc(0x302)].concat()) }
            "\\int" | "\\sum" | "\\prod" => { let (lo, up) = self.can_tren_duoi()?; let g = if self.la("{") { self.grp()? } else { vec![] }; self.b.lon(match k { "\\int" => '∫', "\\sum" => '∑', _ => '∏' }, lo, up, &g)? }
            "\\underset" => { let dk = self.nho()?; let g = self.grp()?; self.b.duoi(&g, &dk) }
            "\\mathop" | "\\mathbf" | "\\boldsymbol" | "\\mathit" => self.grp()?,
            "\\mathbb" => { let t = self.tho()?; let mut c = t.trim().chars(); match (c.next(), c.next()) { (Some(c), None) => self.b.so_tap(c)?, _ => return Err(format!("\\mathbb{{{t}}} lạ")) } }
            "\\text" => { let t = self.tho()?; self.b.chu(&t)? }
            "\\mathrm" => { let t = self.tho()?; if HAM.contains(&t.trim()) { ham(t.trim()) } else { self.b.chu(&t)? } }
            "\\parallel" => self.b.song_song(),
            "\\not" => { self.trong(); match self.lay()?.as_str() { "\\subset" => ch(0x86, 0x2284, 0xcb, 0, &[]), "\\in" => sym("\\notin").unwrap(), "=" => sym("\\ne").unwrap(), x => return Err(format!("\\not{x} chưa hỗ trợ")) } }
            "\\," => CACH.to_vec(),
            "\\setminus" => ch(0x81, 0x5c, 0x5c, 0, &[]),
            "\\sim" => ch(0x82, 0x7e, 0x7e, 0, &[]),
            "\\%" => ch(0x82, 0x25, 0x25, 0, &[]),
            _ => {
                let t = k.strip_prefix('\\');
                if let Some(t) = t {
                    if HAM.contains(&t) {
                        let f = ham(t);
                        if ["lim", "max", "min", "Max", "Min"].contains(&t) { let s = self.i; self.trong(); if self.la("_") { self.i += 1; let g = self.nho()?; return Ok(Muc::B(self.b.duoi(&f, &g))); } self.i = s }
                        f
                    } else if let Some(x) = GR.iter().find(|x| x.0 == t) { ch(0x84, x.1 as u16, x.2, 0, &[]) }
                    else if let Some(x) = GRH.iter().find(|x| x.0 == t) { ch(0x85, x.1 as u16, x.2, 0, &[]) }
                    else { sym(k).ok_or(format!("chưa hỗ trợ lệnh {k}"))? }
                } else if let Some(x) = sym(k) { x }
                else if k.chars().any(tieng_viet) || crate::viet::co_viet(k) { return Err("chữ tiếng Việt trong $...$ phải nằm trong \\text{...}".into()) }
                else { let mut o = vec![]; for c in k.chars() { o.extend(self.b.ky(c).ok_or(format!("chưa hỗ trợ ký hiệu \"{c}\""))?) } o }
            }
        };
        Ok(Muc::B(b))
    }
}

pub fn tu_tex(t: &str) -> R<B> {
    let k = rx(7).find_iter(&chuan_hoa(t)?).map(|x| x.as_str().to_string()).collect();
    let mut p = Tex { k, i: 0, b: Bo::default() };
    let b = p.seq(&[])?;
    if b.is_empty() { return Err("công thức rỗng".into()); }
    Ok(goi(b))
}

// ------------------------------------------------------------------ OMML
struct Om<'a> { c: &'a Cay<'a>, b: Bo }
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
        if self.bat(i, "m:rPr", "m:nor") && !HAM.contains(&t.trim()) { o.push(Muc::B(self.b.chu(&t)?)); return Ok(()); }
        let thang = self.pr(i, "m:rPr", "m:sty").as_deref() == Some("p");
        let bb = self.pr(i, "m:rPr", "m:scr").as_deref() == Some("double-struck");
        let v: Vec<char> = t.chars().collect(); let mut j = 0;
        while j < v.len() {
            let c = v[j];
            if c.is_ascii_alphabetic() && !bb {
                let e = (j..v.len()).find(|&k| !v[k].is_ascii_alphabetic()).unwrap_or(v.len()); let w: String = v[j..e].iter().collect();
                if let Some(h) = HAM.iter().find(|h| w == **h || (w.len() == h.len() + 1 && w.starts_with(**h))) { o.push(Muc::B(ham(h))); j += h.len(); continue; }
                if thang { o.push(Muc::B(self.b.chu(&w)?)); j = e; continue; }
            }
            j += 1;
            o.push(match c {
                '(' | '[' | '{' => Muc::Mo(c), ')' | ']' | '}' => Muc::Dong(c), '&' => continue,
                _ if bb && c.is_ascii_uppercase() => Muc::B(self.b.so_tap(c)?),
                _ => Muc::B(match self.b.ky(c) { Some(b) => b, None => self.b.chu(&c.to_string())? }),
            });
        }
        Ok(())
    }
    fn nut(&mut self, i: usize, o: &mut Vec<Muc>) -> R<()> {
        let b = match self.c.ten(i) {
            "m:r" => return self.run(i, o),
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
            "m:rad" => { let e = self.t(i, "m:e")?; let d = self.nho(i, "m:deg")?; self.b.can(&e, if d.is_empty() || self.bat(i, "m:radPr", "m:degHide") { None } else { Some(d) }) }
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
                    ("", "") => th,
                    (a, z) if a.chars().count() <= 1 && z.chars().count() <= 1 => {
                        let kt = |s: &str| s.chars().next(); let mut v = vec![];
                        match kt(a) { Some(c @ ('(' | '[' | '{')) => v.push(Muc::Mo(c)), Some(c) => v.push(Muc::B(self.b.ky(c).ok_or(format!("ngoặc lạ {c}"))?)), None => {} }
                        v.push(Muc::B(th));
                        match kt(z) { Some(c @ (')' | ']' | '}')) => v.push(Muc::Dong(c)), Some(c) => v.push(Muc::B(self.b.ky(c).ok_or(format!("ngoặc lạ {c}"))?)), None => {} }
                        ghep(v)
                    }
                    _ => return Err("ngoặc lạ".into()),
                }
            }
            "m:nary" => {
                let k = self.pr(i, "m:naryPr", "m:chr").and_then(|x| x.chars().next()).unwrap_or('∫');
                let lo = if self.bat(i, "m:naryPr", "m:subHide") { None } else { Some(self.nho(i, "m:sub")?).filter(|x| !x.is_empty()) };
                let up = if self.bat(i, "m:naryPr", "m:supHide") { None } else { Some(self.nho(i, "m:sup")?).filter(|x| !x.is_empty()) };
                let e = self.t(i, "m:e")?; self.b.lon(k, lo, up, &e)?
            }
            "m:func" => {
                let f = self.c.con(i, "m:fName").map(|x| self.chu(x)).unwrap_or_default();
                let f = if HAM.contains(&f.trim()) && self.c.con(i, "m:fName").is_some_and(|x| self.c.n[x].con.iter().all(|&y| ["m:r", "m:ctrlPr"].contains(&self.c.ten(y)))) { ham(f.trim()) } else { self.t(i, "m:fName")? };
                [f, self.t(i, "m:e")?].concat()
            }
            "m:limLow" => { let e = self.t(i, "m:e")?; let l = self.nho(i, "m:lim")?; self.b.duoi(&e, &l) }
            "m:bar" => { let e = self.t(i, "m:e")?; if self.pr(i, "m:barPr", "m:pos").as_deref() != Some("top") { return Err("gạch dưới chưa hỗ trợ".into()); } tm(13, 0, &dong(&e)) }
            "m:acc" => {
                let e = self.t(i, "m:e")?;
                match self.pr(i, "m:accPr", "m:chr").and_then(|x| x.chars().next()).unwrap_or('\u{302}') {
                    '\u{302}' | '^' => tm(33, 0, &[dong(&e), fc(0x302)].concat()), '\u{20d7}' | '→' => tm(31, 2, &[dong(&e), fc(0x20d7)].concat()),
                    '\u{305}' | '\u{304}' | '¯' => tm(13, 0, &dong(&e)), c => return Err(format!("dấu mũ U+{:04X} chưa hỗ trợ", c as u32)),
                }
            }
            "m:groupChr" if self.pr(i, "m:groupChrPr", "m:chr").as_deref() == Some("→") && self.pr(i, "m:groupChrPr", "m:pos").as_deref() == Some("top") => { let e = self.t(i, "m:e")?; tm(31, 2, &[dong(&e), fc(0x20d7)].concat()) }
            "m:eqArr" => { let mut h = vec![]; for x in self.c.n[i].con.clone() { if self.c.ten(x) == "m:e" { h.push(self.day(x)?) } } chong(&h) }
            "m:m" => {
                let mut h = vec![];
                for r in self.c.n[i].con.clone() { if self.c.ten(r) == "m:mr" { let mut v = vec![]; for x in self.c.n[r].con.clone() { if self.c.ten(x) == "m:e" { v.push(self.day(x)?) } } h.push(v) } }
                bang(&h)
            }
            "m:box" | "m:borderBox" => self.t(i, "m:e")?,
            "m:oMath" | "m:e" | "w:ins" | "w:smartTag" => self.day(i)?,
            t if t.ends_with("Pr") || t.starts_with("w:bookmark") || t.starts_with("w:proofErr") || t == "w:del" => return Ok(()),
            t => return Err(format!("chưa hỗ trợ <{t}>")),
        };
        o.push(Muc::B(b)); Ok(())
    }
}

pub enum Manh { Toan(B), Chu(String) }
/// Chu tieng Viet nam giua cong thuc duoc tach ra thanh chu Word thuong
pub fn tu_omml(c: &Cay, i: usize) -> R<Vec<Manh>> {
    let mut o = vec![]; let mut m = Om { c, b: Bo::default() }; let mut v = vec![];
    fn xa(v: &mut Vec<Muc>, m: &mut Om, o: &mut Vec<Manh>) { let b = ghep(std::mem::take(v)); m.b = Bo::default(); if !b.is_empty() { o.push(Manh::Toan(goi(b))) } }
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
