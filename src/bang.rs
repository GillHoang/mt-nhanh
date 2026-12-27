//! Bang TeX (\begin{tabular} ... \end{tabular}) go hay dan thang vao Word, kieu AI va web hay tra ve: doi thanh bang Word that.
//! Cong thuc $...$ trong o de nguyen cho buoc doi sang MathType. Bang doc khong chac thi giu nguyen va bao, khong doan.
use crate::{loi::Loi, xml::{ap_dung, giai, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{rc::Rc, sync::LazyLock};

const MO: &str = "\\begin{tabular"; const DONG: &str = "\\end{tabular";
const VAT: char = '\u{fffc}';
macro_rules! re { ($t:expr) => { LazyLock::new(|| Regex::new($t).unwrap()) } }

#[derive(Clone, PartialEq)]
enum La { Chu, /// het mot doan Word
    Het, /// xuong dong that trong o (\makecell)
    Xuong, /// XML nam trong run: hinh, cong thuc MathType
    Trong(Rc<str>), /// XML nam ngoai run: Equation cua Word, lien ket
    Ngoai(Rc<str>) }
#[derive(Clone)]
struct Tok { c: char, la: La, rpr: Rc<str> }
impl Tok { fn trang(&self) -> bool { matches!(self.la, La::Chu | La::Het) && self.c.is_whitespace() } }

pub struct Ket { pub xml: String, pub so: usize, pub loi: Vec<String> }

/// None: khong co bang TeX nao, khong phai dung toi
pub fn doi(x: &str) -> Result<Option<Ket>, Loi> {
    let chu: String = x.split('<').filter_map(|s| s.split_once('>')).map(|s| s.1).collect(); if !chu.contains(MO) { return Ok(None); }
    let mut k = Ket { xml: x.into(), so: 0, loi: vec![] };
    // bang dung chung mot doan voi bang truoc thi de luot sau
    loop { let (sua, loi) = luot(&k.xml)?; if sua.is_empty() { k.loi = loi; return Ok(Some(k)); } k.so += sua.len(); k.xml = ap_dung(&k.xml, sua)?; }
}

struct Doan { p: usize, t: Option<Vec<Tok>>, chu: String, /// the danh dau (bookmark, ghi chu) phai giu
    dau: String }
fn doc_doan(c: &Cay, p: usize) -> Doan {
    const SAU: usize = 100;
    fn run(c: &Cay, x: usize, o: &mut Vec<Tok>) {
        let rpr: Rc<str> = c.con(x, "w:rPr").map_or("", |q| c.tho(q)).into();
        let mut ky = |k: char, la: La| o.push(Tok { c: k, la, rpr: rpr.clone() });
        for &e in &c.n[x].con { match c.ten(e) {
            "w:rPr" | "w:lastRenderedPageBreak" => {}
            "w:t" => { let mut i = c.n[e].mo_het; while i < c.n[e].dong { let (k, n) = ky_tu(&c.s[i..c.n[e].dong]); ky(if k.is_control() { ' ' } else { k }, La::Chu); i += n } }
            "w:br" if c.tt(e, "w:type").is_none_or(|t| t == "textWrapping") => ky('\n', La::Chu), "w:cr" => ky('\n', La::Chu), "w:tab" => ky('\t', La::Chu),
            _ => ky(VAT, La::Trong(c.tho(e).into())) } }
    }
    fn di(c: &Cay, i: usize, o: &mut Vec<Tok>, dau: &mut String, sau: usize) -> bool {
        if sau > SAU { return false; }
        c.n[i].con.iter().all(|&x| { let trong: Rc<str> = "".into(); match c.ten(x) {
            "w:pPr" | "w:proofErr" => true, "w:smartTag" => di(c, x, o, dau, sau + 1),
            "w:bookmarkStart" | "w:bookmarkEnd" | "w:commentRangeStart" | "w:commentRangeEnd" => { dau.push_str(c.tho(x)); true }
            "m:oMath" | "m:oMathPara" | "w:hyperlink" | "w:fldSimple" | "w:sdt" => { o.push(Tok { c: VAT, la: La::Ngoai(c.tho(x).into()), rpr: trong }); true }
            "w:r" => { run(c, x, o); true }
            _ => false } })
    }
    let (mut t, mut dau) = (vec![], String::new()); let duoc = di(c, p, &mut t, &mut dau, 0);
    let chu = if duoc { viet(&t) } else { c.chau(p).into_iter().filter(|&x| c.ten(x) == "w:t" && c.to_tien(x, "w:p") == Some(p)).map(|x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect() };
    Doan { p, t: duoc.then_some(t), chu, dau }
}
fn viet(t: &[Tok]) -> String { t.iter().map(|x| x.c).collect() }
fn ngan(t: &str) -> String { let s: String = t.replace([VAT, '$'], " ").replace("\\hline", " ").split_whitespace().collect::<Vec<_>>().join(" "); if s.chars().count() > 45 { s.chars().take(45).collect::<String>() + "..." } else { s } }

/// Bang mo o vi tri a: so doan phai doc them va vi tri sau \end{tabular}; None: khong co cho dong
fn cho_dong(ds: &[Doan], k: usize, a: usize) -> Option<usize> {
    let mut sau = 0i32;
    for (j, d) in ds.iter().enumerate().skip(k) {
        let mut s = &d.chu[if j == k { a } else { 0 }..];
        loop { match (s.find(MO), s.find(DONG)) { (Some(m), d) if d.is_none_or(|d| m < d) => { sau += 1; s = &s[m + MO.len()..] } (_, Some(d)) => { sau -= 1; if sau == 0 { return Some(j); } s = &s[d + DONG.len()..] } _ => break } }
    }
    None
}

static MO_KEM: LazyLock<Regex> = re!(r"^\s*(?:\$\$|\\\[|\\begin\{center\}|\\begin\{table\*?\}(?:\[[^\]]*\])?|\\centering|\s)+$");
static DONG_KEM: LazyLock<Regex> = re!(r"^\s*(?:\$\$|\\\]|\\end\{center\}|\\end\{table\*?\}|\s)+$");
fn ten_bang(ds: &[Doan], k: usize, a: usize) -> String {
    let g = ds[k..].iter().enumerate().map(|(j, d)| if j == 0 { &d.chu[a..] } else { &d.chu[..] }).take(4).collect::<Vec<_>>().join(" ");
    ngan(g.split_once('}').and_then(|x| x.1.split_once('}')).map_or("", |x| x.1))
}
fn mo_rong(ds: &[Doan], k: usize, j: usize, a: usize, dung: usize) -> (usize, usize) {
    let (mut k0, mut j1) = (k, j);
    if ds[k].chu[..a].trim().is_empty() { while k0 > dung && ds[k0 - 1].t.is_some() && MO_KEM.is_match(&ds[k0 - 1].chu) && !ds[k0 - 1].chu.trim().is_empty() { k0 -= 1 } }
    if ds[j].chu.rfind('}').is_none_or(|i| ds[j].chu[i + 1..].trim().is_empty()) { while j1 + 1 < ds.len() && ds[j1 + 1].t.is_some() && DONG_KEM.is_match(&ds[j1 + 1].chu) && !ds[j1 + 1].chu.trim().is_empty() { j1 += 1 } }
    (k0, j1)
}
fn mot_ngay(c: &Cay, v: &[usize], sua: &mut Vec<Sua>, loi: &mut Vec<String>, het: &mut usize) {
    let ds: Vec<Doan> = v.iter().map(|&p| doc_doan(c, p)).collect(); let (mut k, mut tu, mut dung) = (0, 0, 0);
    while k < ds.len() {
        let Some(a) = ds[k].chu[tu..].find(MO).map(|a| a + tu) else { k += 1; tu = 0; continue };
        let ten = ten_bang(&ds, k, a);
        let Some(j) = cho_dong(&ds, k, a) else { loi.push(format!("Bảng TeX \"{ten}\": thiếu \\end{{tabular}}")); tu = a + MO.len(); continue };
        let (k0, j1) = mo_rong(&ds, k, j, a, dung);
        let a = ds[k0..k].iter().map(|d| d.chu.chars().count() + 1).sum::<usize>() + ds[k].chu[..a].chars().count(); let (d0, d1) = (ds[k0].p, ds[j1].p);
        let kq = if c.n[d0].dau < *het { Err("nằm trong một bảng TeX khác".into()) } else { mot_bang(c, &ds[k0..=j1], a, k0 > 0 && dung == k0 && sua.last().is_some_and(|s| s.2.ends_with("</w:tbl>"))) };
        match kq {
            Ok(s) => { sua.push((c.n[d0].dau, c.n[d1].cuoi, s)); *het = c.n[d1].cuoi; dung = j1 + 1 }
            // luot sau xet lai: het luot khong con gi de sua moi la loi that
            Err(e) => loi.push(format!("Bảng TeX \"{ten}\": {e}"))
        }
        k = j1 + 1; tu = 0;
    }
}
/// Mot luot: moi doan chi tham gia mot bang
fn luot(x: &str) -> Result<(Vec<Sua>, Vec<String>), Loi> {
    let c = Cay::doc(x)?; let (mut sua, mut loi): (Vec<Sua>, Vec<String>) = (vec![], vec![]); let mut het = 0;
    // day doan lien nhau cung cap, chi cho xen the danh dau
    let mut day: Vec<Vec<usize>> = vec![]; for n in &c.n { let mut moi = true; for &x in &n.con { match c.ten(x) { "w:p" => { if moi { day.push(vec![]); moi = false } day.last_mut().unwrap().push(x) } "w:bookmarkStart" | "w:bookmarkEnd" | "w:proofErr" => {} _ => moi = true } } }
    day.sort_by_key(|v| c.n[v[0]].dau);
    for v in day { mot_ngay(&c, &v, &mut sua, &mut loi, &mut het); }
    Ok((sua, loi))
}

/// XML thay cho cac doan ds. a: vi tri ky tu cua \begin{tabular}; dinh: ngay tren la mot bang vua doi xong
fn mot_bang(c: &Cay, ds: &[Doan], a: usize, dinh: bool) -> Result<String, String> {
    let mut t: Vec<Tok> = vec![]; let n = ds.len(); let ppr = |k: usize| c.con(ds[k].p, "w:pPr").map_or("", |q| c.tho(q));
    for (k, d) in ds.iter().enumerate() { let Some(x) = &d.t else { return Err("có chữ đang bật Track Changes. Hãy duyệt thay đổi rồi làm lại".into()) }; if k + 1 < n && ppr(k).contains("<w:sectPr") { return Err("có dấu ngắt phần (section) ở giữa".into()); } t.extend(x.iter().cloned()); if k + 1 < n { t.push(Tok { c: '\n', la: La::Het, rpr: "".into() }) } }
    let (b, z) = Doc { t: &t }.bang(a)?; let (mut x, mut y) = (a, z); goi_ngoai(&t, &mut x, &mut y);
    let mut dau: String = ds.iter().map(|d| d.dau.as_str()).collect(); let p = c.n[ds[0].p].cha;
    for &i in &c.n[p].con { if c.n[i].dau > c.n[ds[0].p].dau && c.n[i].cuoi < c.n[ds[n - 1].p].cuoi && c.ten(i).starts_with("w:bookmark") { dau += c.tho(i) } }
    // chu dung truoc bang
    let mut o = String::new(); static SECT: LazyLock<Regex> = re!(r"(?s)<w:sectPr\b.*?</w:sectPr>|<w:sectPr\b[^>]*/>");
    let truoc: Vec<&[Tok]> = t[..x].split(|k| k.la == La::Het).collect(); let m = truoc.len();
    for (i, d) in truoc.iter().enumerate() { let q = SECT.replace_all(ppr(i), ""); let d = if i + 1 == m { tia(d) } else { d }; if i + 1 == m && d.is_empty() && !q.contains("<w:numPr") { continue; } o += &format!("<w:p>{q}{}</w:p>", chay(d)) }
    if o.is_empty() && (dinh || ke_ke(c, ds[0].p, false) == Some("w:tbl")) { o += "<w:p/>" }          // hai bang dinh nhau thi Word nhap lam mot
    o += &b.viet(&dau);
    // chu dung sau bang. Sau bang phai con mot doan: Word bat buoc o cuoi o, cuoi than bai
    let dau_doan = t[..y].iter().filter(|k| k.la == La::Het).count(); let sau: Vec<&[Tok]> = t[y..].split(|k| k.la == La::Het).collect();
    for (i, d) in sau.iter().enumerate() {
        let q = ppr(dau_doan + i); let d = if i == 0 { tia(d) } else { d };
        if !d.is_empty() || i > 0 || q.contains("<w:sectPr") || (sau.len() == 1 && ke_ke(c, ds[n - 1].p, true) != Some("w:p")) { o += &format!("<w:p>{q}{}</w:p>", chay(d)) }
    }
    Ok(o)
}
fn ke_ke<'a>(c: &'a Cay, p: usize, sau: bool) -> Option<&'a str> {
    let v = &c.n[c.n[p].cha].con; let i = v.iter().position(|&x| x == p).unwrap();
    let la = |x: &&usize| !matches!(c.ten(**x), "w:bookmarkStart" | "w:bookmarkEnd" | "w:proofErr");
    if sau { v[i + 1..].iter().find(la) } else { v[..i].iter().rev().find(la) }.map(|&x| c.ten(x))
}
fn tia(t: &[Tok]) -> &[Tok] { let Some(a) = t.iter().position(|x| !x.trang()) else { return &[] }; let b = t.iter().rposition(|x| !x.trang()).unwrap(); &t[a..=b] }

/// Bo cap $$ $$, \[ \], center, table boc sat quanh bang: x, y lui ra ngoai cap do
fn goi_ngoai(t: &[Tok], x: &mut usize, y: &mut usize) {
    static BANG: LazyLock<Regex> = re!(r"\\begin\{table\*?\}(?:\[[^\]]*\])?$"); static HET: LazyLock<Regex> = re!(r"^\\end\{table\*?\}");
    loop {
        let (p, s) = (viet(&t[..*x]), viet(&t[*y..])); let (p, s0) = (p.trim_end(), s.trim_start()); let lui = s.chars().count() - s0.chars().count(); let mut bo = |a: usize, b: usize| { *x = p[..p.len() - a].chars().count(); if b > 0 { *y += lui + s0[..b].chars().count() } };
        if p.ends_with("\\centering") { bo("\\centering".len(), 0); continue; }
        let le = |k: &str| p.matches(k).count() % 2 == 1;
        if p.ends_with("$$") && s0.starts_with("$$") && le("$$") { bo(2, 2) } else if p.ends_with('$') && s0.starts_with('$') && le("$") { bo(1, 1) } else if p.ends_with("\\[") && s0.starts_with("\\]") { bo(2, 2) }
        else if p.ends_with("\\begin{center}") && s0.starts_with("\\end{center}") { bo(14, 12) } else if let (Some(a), Some(b)) = (BANG.find(p), HET.find(s0)) { bo(a.len(), b.len()) } else { return; }
    }
}

/// Day ky tu thanh cac run, giu dinh dang cua tung ky tu
fn chay(t: &[Tok]) -> String {
    let mut o = String::new(); let mut i = 0;
    while i < t.len() {
        if let La::Ngoai(x) = &t[i].la { o += x; i += 1; continue; }
        let r = &t[i].rpr; o += &format!("<w:r>{r}"); let mut mo = false;
        while i < t.len() && !matches!(t[i].la, La::Ngoai(_)) && t[i].rpr == *r {
            let k = &t[i]; let the = match (&k.la, k.c) { (La::Trong(x), _) => Some(&**x), (_, '\n') => Some("<w:br/>"), (_, '\t') => Some("<w:tab/>"), _ => None };
            match the { Some(x) => { if mo { o += "</w:t>"; mo = false } o += x } None => { if !mo { o += r#"<w:t xml:space="preserve">"#; mo = true } o += &thoat(k.c.encode_utf8(&mut [0; 4])) } }
            i += 1;
        }
        if mo { o += "</w:t>" } o += "</w:r>";
    }
    o
}
/// Them chu dam hay nghieng vao rPr, dung thu tu bat buoc cua Word
fn them_kieu(r: &str, the: &str) -> Rc<str> {
    if r.contains(&format!("<w:{the}/>")) { return r.into(); } let Ok(c) = Cay::doc(r) else { return r.into() }; if c.n.len() < 2 || c.n[1].dong == c.n[1].cuoi { return format!("<w:rPr><w:{the}/></w:rPr>").into(); }
    let truoc: &[&str] = if the == "b" { &["w:rStyle", "w:rFonts"] } else { &["w:rStyle", "w:rFonts", "w:b", "w:bCs"] }; let k = c.n[1].con.iter().rev().find(|&&x| truoc.contains(&c.ten(x))).map_or(c.n[1].mo_het, |&x| c.n[x].cuoi);
    format!("{}<w:{the}/>{}", &r[..k], &r[k..]).into()
}

#[derive(Clone)]
struct O { t: Vec<Tok>, cot: usize, rong: usize, canh: char, trai: bool, phai: bool, /// so hang gop doc; noi: o bi gop vao o phia tren
    cao: usize, noi: bool }
struct Bang { hang: Vec<Vec<O>>, /// ke[i]: cac khoang cot co duong ke ngang tren hang i
    ke: Vec<Vec<(usize, usize)>>, cot: usize }
struct Doc<'a> { t: &'a [Tok] }
impl Doc<'_> {
    fn co(&self, i: usize, s: &str) -> bool { let mut n = i; s.chars().all(|c| { let d = self.t.get(n).is_some_and(|x| x.la == La::Chu && x.c == c); n += 1; d }) }
    /// Lenh dung tron ten: \hline chu khong phai \hlineb
    fn lenh(&self, i: usize, s: &str) -> bool { self.co(i, s) && !self.t.get(i + s.len()).is_some_and(|x| x.c.is_ascii_alphabetic()) }
    fn qua_trang(&self, mut i: usize) -> usize { while self.t.get(i).is_some_and(Tok::trang) { i += 1 } i }
    /// Tham so {...}: (dau, cuoi) phan ruot, i nhay qua dau dong
    fn tham(&self, i: &mut usize) -> Option<(usize, usize)> {
        let a = self.qua_trang(*i); if !self.co(a, "{") { return None; } let (mut k, mut sau) = (a, 0);
        while k < self.t.len() { match self.t[k].c { '\\' => k += 1, '{' => sau += 1, '}' => { sau -= 1; if sau == 0 { *i = k + 1; return Some((a + 1, k)); } } _ => {} } k += 1 } None
    }
    /// Tham so tuy chon [...]
    fn tuy(&self, i: &mut usize) { let a = self.qua_trang(*i); if self.co(a, "[") { if let Some(k) = self.t[a..].iter().position(|x| x.c == ']') { *i = a + k + 1 } } }
    fn chu(&self, r: (usize, usize)) -> String { viet(&self.t[r.0..r.1]) }

    fn bang(&self, a: usize) -> Result<(Bang, usize), String> {
        let mut i = a + "\\begin".len(); let ten = self.tham(&mut i).map(|r| self.chu(r)).ok_or("thiếu dấu }")?;
        if !["tabular", "tabular*", "tabularx", "tabulary"].contains(&&ten[..]) { return Err(format!("chưa hỗ trợ {ten}")); }
        if ten != "tabular" { self.tham(&mut i).ok_or("thiếu độ rộng bảng")?; }
        self.tuy(&mut i); let (canh, vien) = cot(&self.tham(&mut i).map(|r| self.chu(r)).ok_or("thiếu phần khai báo cột")?)?;
        let dong = format!("\\end{{{ten}}}"); let e = (i..self.t.len()).find(|&k| self.co(k, "\\end{tabular")).filter(|&k| self.co(k, &dong)).ok_or("thiếu \\end{tabular}")?;
        if (i..e).any(|k| self.co(k, MO)) { return Err("có bảng lồng trong bảng".into()); }
        let mut b = Bang { hang: vec![], ke: vec![vec![]], cot: canh.len() };
        loop {
            i = self.qua_trang(i);
            if let Some((n, r)) = self.ke(i) { b.ke.last_mut().unwrap().push(r); i = n; continue; }
            if i >= e { break; }
            let mut h = vec![]; let mut k = 0;
            loop { let (z, sau, het) = self.o(i, e)?; let o = self.doc_o(tia(&self.t[i..z]), k, &canh, &vien)?; k += o.rong; h.push(o); i = sau; if het { break; } }
            if k > 63 { return Err("có hơn 63 cột".into()); }
            b.cot = b.cot.max(k); b.hang.push(h); b.ke.push(vec![]);
        }
        if b.hang.is_empty() { return Err("không có hàng nào".into()); }
        for h in &mut b.hang { let mut k = h.iter().map(|o| o.rong).sum(); while k < b.cot { h.push(O { t: vec![], cot: k, rong: 1, canh: 'c', trai: vien.get(k).copied().unwrap_or(false), phai: vien.get(k + 1).copied().unwrap_or(false), cao: 1, noi: false }); k += 1 } }
        b.gop_doc(); Ok((b, e + dong.len()))
    }
    /// Duong ke ngang: (vi tri ke tiep, khoang cot)
    fn ke(&self, i: usize) -> Option<(usize, (usize, usize))> {
        for k in ["\\hline", "\\toprule", "\\midrule", "\\bottomrule"] { if self.lenh(i, k) { let mut n = i + k.len(); if k != "\\hline" { self.tuy(&mut n) } return Some((n, (0, usize::MAX))); } }
        for k in ["\\cline", "\\cmidrule"] { if self.lenh(i, k) {
            let mut n = i + k.len(); if self.co(n, "(") { n += self.t[n..].iter().position(|x| x.c == ')')? + 1 }
            let s = self.tham(&mut n).map(|r| self.chu(r))?; let (a, b) = s.split_once('-')?; let (a, b): (usize, usize) = (a.trim().parse().ok()?, b.trim().parse().ok()?); return (a > 0).then_some((n, (a - 1, b)));
        } }
        None
    }
    /// Xu ly lenh bat dau bang '\\' trong o: (vi tri ke tiep, ket thuc o neu gap \\ hay \tabularnewline)
    fn gap_cheo(&self, i: usize, e: usize, toan: &mut Option<&'static str>, sau: &mut i32) -> (usize, Option<(usize, usize, bool)>) {
        static CACH: LazyLock<Regex> = re!(r"^\*?\s*\[\s*-?[\d.]+\s*(?:pt|cm|mm|ex|em|in)\s*\]");
        if self.co(i, "\\\\") {
            if toan.is_none() && *sau == 0 {
                let z = i; let mut i = i + 2; let s = viet(&self.t[i..e.min(i + 24)]);
                if let Some(m) = CACH.find(&s) { i += s[..m.end()].chars().count() } else if self.co(i, "*") { i += 1 }
                return (i, Some((z, i, true)));
            }
            return (i + 2, None);
        }
        if toan.is_none() && *sau == 0 && self.lenh(i, "\\tabularnewline") { return (i + 15, Some((i, i + 15, true))); }
        if self.co(i, "\\begin{") { *sau += 1; let mut j = i + 7; while j < e && self.t[j].c != '}' { j += 1 } return (j + 1, None); }
        if self.co(i, "\\end{") { *sau -= 1; let mut j = i + 5; while j < e && self.t[j].c != '}' { j += 1 } return (j + 1, None); }
        if toan.is_none() && self.co(i, "\\(") { *toan = Some("\\)"); return (i + 2, None); }
        if toan.is_none() && self.co(i, "\\[") { *toan = Some("\\]"); return (i + 2, None); }
        if toan.is_some_and(|k| k.starts_with('\\') && self.co(i, k)) { *toan = None; return (i + 2, None); }
        (i + 2, None)
    }
    /// Mot o bat dau tai i: (cuoi o, cho doc tiep, het hang chua). Dau & va \\ trong $...$, trong { } hay trong \begin..\end khac khong tinh
    fn o(&self, mut i: usize, e: usize) -> Result<(usize, usize, bool), String> {
        let (mut toan, mut sau) = (None::<&'static str>, 0i32);
        while i < e {
            if self.t[i].la != La::Chu { i += 1; continue; } let ngoai = toan.is_none() && sau == 0;
            match self.t[i].c {
                '\\' => { let (ni, kq) = self.gap_cheo(i, e, &mut toan, &mut sau); i = ni; if let Some(x) = kq { return Ok(x); } }
                '$' => { let k = if self.co(i, "$$") && toan != Some("$") { "$$" } else { "$" }; if toan == Some(k) { toan = None } else if toan.is_none() { toan = Some(k) } i += k.len() }
                '{' => { sau += 1; i += 1 } '}' => { sau -= 1; i += 1 } '&' if ngoai => return Ok((i, i + 1, false)), _ => i += 1 }
        }
        if toan.is_some() || sau != 0 { Err("thiếu dấu $ hoặc dấu ngoặc { } trong một ô".into()) } else { Ok((e, e, true)) }
    }
    /// Doc tham so \multicolumn hay \multirow; None neu khong phai hai lenh nay
    fn lenh_o(&self, r: &[Tok], o: &mut O) -> Result<Option<((usize, usize), usize)>, String> {
        let d = Doc { t: r }; let sai = || "\\multicolumn hoặc \\multirow gõ thiếu".to_string();
        if d.lenh(0, "\\multicolumn") {
            let mut i = 12; let n = d.tham(&mut i).and_then(|x| d.chu(x).trim().parse::<usize>().ok()).filter(|n| (1..64).contains(n)).ok_or_else(sai)?;
            let (c, q) = cot(&d.tham(&mut i).map(|x| d.chu(x)).ok_or_else(sai)?)?;
            o.rong = n; o.canh = c[0]; o.trai = q[0]; o.phai = *q.last().unwrap();
            let ruot = d.tham(&mut i).ok_or_else(sai)?; return Ok(Some((ruot, i)));
        }
        if d.lenh(0, "\\multirow") {
            let mut i = 9; d.tuy(&mut i); let n = d.tham(&mut i).and_then(|x| d.chu(x).trim().parse::<usize>().ok()).filter(|n| (1..1000).contains(n)).ok_or_else(sai)?;
            d.tuy(&mut i); if d.co(d.qua_trang(i), "*") { i = d.qua_trang(i) + 1 } else { d.tham(&mut i).ok_or_else(sai)?; }
            d.tuy(&mut i); o.cao = n; let ruot = d.tham(&mut i).ok_or_else(sai)?; return Ok(Some((ruot, i)));
        }
        Ok(None)
    }
    /// \multicolumn, \multirow va noi dung cua mot o
    fn doc_o(&self, t: &[Tok], k: usize, canh: &[char], vien: &[bool]) -> Result<O, String> {
        let v = |k: usize| vien.get(k).copied().unwrap_or(false); let mut o = O { t: vec![], cot: k, rong: 1, canh: canh.get(k).copied().unwrap_or('c'), trai: v(k), phai: v(k + 1), cao: 1, noi: false }; let mut r = t;
        while let Some((ruot, i)) = self.lenh_o(r, &mut o)? {
            if !tia(&r[i..]).is_empty() { return Err("\\multicolumn hoặc \\multirow gõ thiếu".into()); }
            r = tia(&r[ruot.0..ruot.1]);
        }
        rut(r, false, &mut o.t, 0); let mut a = 0; while a < o.t.len() { if o.t[a].c == ' ' && o.t[a].la == La::Chu && (a == 0 || a + 1 == o.t.len() || o.t[a - 1].la == La::Xuong || o.t[a + 1].la == La::Xuong) { o.t.remove(a); a = a.saturating_sub(1) } else { a += 1 } }
        Ok(o)
    }
}
struct Rut<'a, 'b> { d: Doc<'a>, t: &'a [Tok], xuong: bool, sau: usize, o: &'b mut Vec<Tok>, i: usize, toan: Option<&'static str> }
impl Rut<'_, '_> {
    fn bat_toan(&mut self) -> bool {
        for (mo, dong) in [("$$", "$$"), ("$", "$"), ("\\(", "\\)"), ("\\[", "\\]")] {
            if self.d.co(self.i, mo) { self.toan = Some(dong); self.o.extend_from_slice(&self.t[self.i..self.i + mo.len()]); self.i += mo.len(); return true; }
        }
        false
    }
    fn trong_toan(&mut self, m: &'static str) {
        let n = if self.d.co(self.i, m) { self.toan = None; m.len() } else if self.t[self.i].c == '\\' { 2.min(self.t.len() - self.i) } else { 1 };
        self.o.extend(self.t[self.i..self.i + n].iter().map(|x| if x.trang() { Tok { c: ' ', la: La::Chu, ..x.clone() } } else { x.clone() }));
        self.i += n;
    }
    fn cheo(&mut self) -> bool {
        let (i, t, d, o) = (self.i, self.t, &self.d, &mut *self.o);
        let k = &t[i];
        for (l, the) in [("\\textbf", "b"), ("\\textit", "i"), ("\\emph", "i"), ("\\text", ""), ("\\textrm", ""), ("\\textnormal", ""), ("\\mbox", ""), ("\\makecell", "x"), ("\\shortstack", "x"), ("\\thead", "x")] {
            if d.lenh(i, l) {
                let mut n = i + l.len(); if the == "x" { d.tuy(&mut n) }
                let Some(r) = d.tham(&mut n) else { continue };
                let a = o.len(); rut(&t[r.0..r.1], self.xuong || the == "x", o, self.sau + 1);
                if the == "b" || the == "i" { for x in &mut o[a..] { x.rpr = them_kieu(&x.rpr, the) } }
                self.i = n; return true;
            }
        }
        for l in ["\\centering", "\\raggedright", "\\raggedleft", "\\arraybackslash"] { if d.lenh(i, l) { self.i += l.len(); return true; } }
        if self.xuong && d.co(i, "\\\\") { self.o.push(Tok { c: '\n', la: La::Xuong, ..k.clone() }); self.i += 2; return true; }
        if t.get(i + 1).is_some_and(|x| "%&#_".contains(x.c)) { self.o.push(Tok { ..t[i + 1].clone() }); self.i += 2; return true; }
        false
    }
}
/// Bo lenh trinh bay cua TeX ngoai cong thuc: \textbf, \makecell, \%... Trong cong thuc giu nguyen tung chu
fn rut(t: &[Tok], xuong: bool, o: &mut Vec<Tok>, sau: usize) {
    if sau > 100 { o.extend_from_slice(t); return; }
    let mut r = Rut { d: Doc { t }, t, xuong, sau, o, i: 0, toan: None };
    while r.i < t.len() {
        let k = &t[r.i];
        if !matches!(k.la, La::Chu | La::Het) { r.o.push(k.clone()); r.i += 1; continue; }
        if k.c.is_whitespace() { if r.o.last().is_none_or(|x| x.c != ' ') { r.o.push(Tok { c: ' ', la: La::Chu, ..k.clone() }) } r.i += 1; continue; }
        if let Some(m) = r.toan { r.trong_toan(m); continue; }
        if r.bat_toan() { continue; }
        if k.c == '\\' && r.cheo() { continue; }
        r.o.push(k.clone()); r.i += 1;
    }
}
/// Ruot { ... } trong khai bao cot
fn ruot_tham<'a>(s: &'a [char], i: &mut usize) -> Option<&'a [char]> {
    while s.get(*i).is_some_and(|x| x.is_whitespace()) { *i += 1; }
    if s.get(*i) != Some(&'{') { return None; }
    let (a, mut n) = (*i + 1, 0);
    while let Some(x) = s.get(*i) { *i += 1; match x { '{' => n += 1, '}' => { n -= 1; if n == 0 { return Some(&s[a..*i - 1]); } } _ => {} } }
    None
}
fn cot_di(s: &[char], c: &mut Vec<char>, v: &mut Vec<bool>, giua: &mut bool, sau: usize) -> Option<()> {
    let mut i = 0;
    while i < s.len() {
        let k = s[i]; i += 1;
        match k {
            '|' | ':' => *v.last_mut()? = true,
            'l' | 'c' | 'r' | 'L' | 'C' | 'R' | 'X' | 'J' | 'S' | 'p' | 'm' | 'b' => {
                if "pmb".contains(k) { ruot_tham(s, &mut i)?; }
                let a = match k { 'l' | 'c' | 'r' => k, 'L' => 'l', 'C' | 'S' => 'c', 'R' => 'r', _ => 'l' };
                c.push(if *giua { 'c' } else { a }); *giua = false; v.push(false);
                if c.len() > 63 { return None; }
            }
            '@' | '!' | '<' => { ruot_tham(s, &mut i)?; }
            '>' => *giua = ruot_tham(s, &mut i)?.iter().collect::<String>().contains("\\centering"),
            '*' => {
                let n: usize = ruot_tham(s, &mut i)?.iter().collect::<String>().trim().parse().ok()?;
                let r = ruot_tham(s, &mut i)?.to_vec();
                if n > 63 || sau > 3 { return None; }
                for _ in 0..n { cot_di(&r, c, v, giua, sau + 1)?; }
            }
            _ if k.is_whitespace() => {}
            _ => return None,
        }
    }
    Some(())
}
/// Khai bao cot "|c|l|p{3cm}|": (canh tung cot, duong ke doc truoc cot i)
fn cot(s: &str) -> Result<(Vec<char>, Vec<bool>), String> {
    let (mut c, mut v) = (vec![], vec![false]); cot_di(&s.chars().collect::<Vec<_>>(), &mut c, &mut v, &mut false, 0).filter(|_| !c.is_empty()).ok_or_else(|| format!("khai báo cột {{{s}}} không đọc được"))?; Ok((c, v))
}
impl Bang {
    /// O trong nam duoi \multirow thi nhap vao o tren. Co chu thi thoi, khong duoc nuot chu
    fn gop_doc(&mut self) {
        for i in 0..self.hang.len() { for j in 0..self.hang[i].len() {
            let (k, r, n) = { let o = &self.hang[i][j]; (o.cot, o.rong, o.cao) }; let mut cao = 1;
            while cao < n { let Some(o) = self.hang.get_mut(i + cao).and_then(|h| h.iter_mut().find(|o| o.cot == k && o.rong == r && o.t.is_empty() && o.cao == 1 && !o.noi)) else { break }; o.noi = true; cao += 1 }
            self.hang[i][j].cao = cao;
        } }
    }
    /// Trinh bay nhu Mathpix: can giua trang, vien 1 pt, o thoang, chu giua o theo chieu doc, hang khong bi cat doi khi sang trang
    fn viet(&self, dau: &str) -> String {
        let w = 1440.min(9000 / self.cot); let mut o = format!(r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/><w:jc w:val="center"/><w:tblCellMar><w:top w:w="80" w:type="dxa"/><w:left w:w="160" w:type="dxa"/><w:bottom w:w="80" w:type="dxa"/><w:right w:w="160" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>{}</w:tblGrid>"#, format!(r#"<w:gridCol w:w="{w}"/>"#).repeat(self.cot)); let mut dau = Some(dau);
        for (i, h) in self.hang.iter().enumerate() {
            o += "<w:tr><w:trPr><w:cantSplit/></w:trPr>";
            for x in h {
                let ngang = |k: usize| self.ke[k].iter().any(|r| r.0 < x.cot + x.rong && x.cot < r.1); let mut v = String::new();
                for (ten, co) in [("top", ngang(i) && !x.noi), ("left", x.trai), ("bottom", ngang(i + 1)), ("right", x.phai)] { if co { v += &format!(r#"<w:{ten} w:val="single" w:sz="8" w:space="0" w:color="000000"/>"#) } }
                let gop = if x.rong > 1 { format!(r#"<w:gridSpan w:val="{}"/>"#, x.rong) } else { String::new() }; let doc = if x.noi { "<w:vMerge/>" } else if x.cao > 1 { r#"<w:vMerge w:val="restart"/>"# } else { "" }; let vien = if v.is_empty() { v } else { format!("<w:tcBorders>{v}</w:tcBorders>") };
                o += &format!(r#"<w:tc><w:tcPr>{gop}{doc}{vien}<w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/><w:ind w:left="0" w:right="0" w:firstLine="0"/><w:jc w:val="{}"/></w:pPr>{}{}</w:p></w:tc>"#, match x.canh { 'l' => "left", 'r' => "right", _ => "center" }, dau.take().unwrap_or(""), chay(&x.t));
            }
            o += "</w:tr>";
        }
        o + "</w:tbl>"
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn doan(v: &[&str]) -> String { v.iter().map(|t| format!(r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#, thoat(t))).collect() }
    fn than(x: &str) -> String { format!("<w:body>{x}<w:sectPr/></w:body>") }
    fn lam(x: &str) -> Ket { let k = doi(&than(x)).unwrap().unwrap(); Cay::doc(&k.xml).unwrap(); k }
    /// Chu cua mot nut; xuong dong la /
    fn chu(c: &Cay, i: usize) -> String { c.chau(i).into_iter().map(|x| match c.ten(x) { "w:t" => giai(&c.s[c.n[x].mo_het..c.n[x].dong]), "w:br" => "/".into(), "w:object" | "m:oMath" => "♦".into(), _ => String::new() }).collect() }
    /// Than bai: doan la chu, bang la [a|b][c|d]
    fn xem(x: &str) -> Vec<String> { let c = Cay::doc(x).unwrap(); c.n[1].con.iter().filter(|&&i| c.ten(i) != "w:sectPr").map(|&i| if c.ten(i) == "w:tbl" { c.n[i].con.iter().filter(|&&h| c.ten(h) == "w:tr").map(|&h| format!("[{}]", c.n[h].con.iter().filter(|&&o| c.ten(o) == "w:tc").map(|&o| chu(&c, o)).collect::<Vec<_>>().join("|"))).collect() } else { chu(&c, i) }).collect() }
    fn ra(v: &[&str]) -> Vec<String> { let k = lam(&doan(v)); assert_eq!(k.loi, [""; 0]); xem(&k.xml) }
    /// Vien tung o: T tren, L trai, B duoi, R phai
    fn vien(x: &str) -> Vec<String> { let c = Cay::doc(x).unwrap(); (1..c.n.len()).filter(|&i| c.ten(i) == "w:tcPr").map(|i| c.con(i, "w:tcBorders").map_or(String::new(), |b| c.n[b].con.iter().map(|&y| c.ten(y)[2..3].to_uppercase()).collect())).collect() }

    #[test] fn khong_co_bang_thi_khong_dung_toi() { assert!(doi(&than(&doan(&["Cho $x$", r"$\begin{array}{l}a\\b\end{array}$"]))).unwrap().is_none()) }
    #[test] fn bang_dan_tu_ai() {
        let v = ["Câu 5: mẫu số liệu sau:", r"\begin{tabular}{|c|c|c|}", r"\hline Thời gian (phút) & $[0 ; 20)$ & $[20 ; 40)$ \\", r"\hline Số học sinh & $5$ & $9$ \\", r"\hline", r"\end{tabular}", "Hỏi gì?"];
        let dung = ["Câu 5: mẫu số liệu sau:", "[Thời gian (phút)|$[0 ; 20)$|$[20 ; 40)$][Số học sinh|$5$|$9$]", "Hỏi gì?"]; assert_eq!(ra(&v), dung);
        // ca khoi nam trong mot doan, xuong dong bang Shift+Enter
        let mot = format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", v.map(thoat).join("</w:t><w:br/><w:t>")); let k = lam(&mot); assert_eq!((k.so, xem(&k.xml)), (1, dung.map(String::from).to_vec()));
        assert_eq!(vien(&k.xml), ["TLBR"; 6]);
        // Word cat run giua chung
        assert_eq!(xem(&lam(&mot.replace("tabular", r#"tab</w:t></w:r><w:proofErr w:type="spellStart"/><w:r><w:t>ular"#)).xml), dung);
    }
    #[test] fn duong_ke_dung_nhu_khai_bao() {
        assert_eq!(vien(&lam(&doan(&[r"\begin{tabular}{l|c}a & b \\ \hline c & d\end{tabular}"])).xml), ["BR", "LB", "TR", "TL"]);
        assert_eq!(vien(&lam(&doan(&[r"\begin{tabular}{ccc}\toprule a & b & c \\ \cmidrule(lr){2-3} d & e & f \\ \bottomrule\end{tabular}"])).xml), ["T", "TB", "TB", "B", "TB", "TB"]);
        assert_eq!(vien(&lam(&doan(&[r"\begin{tabular}{*{2}{c}}a & b\end{tabular}"])).xml), ["", ""]);
    }
    #[test] fn dau_va_trong_cong_thuc_khong_tach_o() {
        for (t, o) in [(r"$\begin{array}{l}a & b \\ c\end{array}$ & \(x \& y\)", r"[$\begin{array}{l}a & b \\ c\end{array}$|\(x \& y\)]"), (r"A \& B & 50\%", "[A & B|50%]"), (r"$$a & b$$ & {c & d}", "[$$a & b$$|{c & d}]"), (r"a & [20;40) \\ [40;60) & c", "[a|[20;40)][[40;60)|c]"), (r"a & b \\[2pt] c & d", "[a|b][c|d]"), ("a & & c", "[a||c]")] { assert_eq!(ra(&[&format!(r"\begin{{tabular}}{{cc}}{t}\end{{tabular}}"), "sau"]), [o, "sau"], "{t}") }
    }
    #[test] fn o_gop() {
        let k = lam(&doan(&[r"\begin{tabular}{|c|c|c|}\hline \multirow{2}{*}{Lớp} & \multicolumn{2}{c|}{Số \textbf{học sinh}} \\ \cline{2-3} & Nam & Nữ \\ \hline\end{tabular}", "x"])); assert_eq!(xem(&k.xml)[0], "[Lớp|Số học sinh][|Nam|Nữ]");
        for t in [r#"<w:vMerge w:val="restart"/>"#, "<w:vMerge/>", r#"<w:gridSpan w:val="2"/>"#, "<w:rPr><w:b/></w:rPr>"] { assert_eq!(k.xml.matches(t).count(), 1, "{t}") }
        // hang duoi co chu thi khong duoc nuot
        let k = lam(&doan(&[r"\begin{tabular}{cc}\multirow{2}{*}{A} & b \\ C & d\end{tabular}", "x"])); assert!(!k.xml.contains("vMerge")); assert_eq!(xem(&k.xml)[0], "[A|b][C|d]");
    }
    #[test] fn xuong_dong_trong_o() { assert_eq!(ra(&[r"\begin{tabular}{cc}\makecell{Thời gian \\ (phút)} & b\end{tabular}", "x"])[0], "[Thời gian/(phút)|b]") }
    #[test] fn vo_boc_ngoai() {
        const B: &str = r"\begin{tabular}{c}a\end{tabular}";
        for v in [vec!["trước", r"\begin{center}", B, r"\end{center}", "sau"], vec!["trước", r"\begin{table}[h]", r"\centering", B, r"\end{table}", "sau"], vec!["trước", "$$", B, "$$", "sau"], vec!["trước", r"$$\begin{tabular}{c}a\end{tabular}$$", "sau"], vec![r"trước $\begin{tabular}{c}a\end{tabular}$ sau"]] { assert_eq!(ra(&v), ["trước", "[a]", "sau"], "{v:?}") }
        assert_eq!(ra(&[r"Cho $x$\begin{tabular}{c}a\end{tabular}$y$"]), ["Cho $x$", "[a]", "$y$"]);
    }
    #[test] fn nhieu_bang() {
        // hai bang lien nhau phai con mot doan o giua, cuoi than bai cung vay
        let b = |c: &str| format!(r"\begin{{tabular}}{{c}}{c}\end{{tabular}}"); assert_eq!(ra(&[&b("a"), &b("b")]), ["[a]", "", "[b]", ""]);
        let k = lam(&doan(&[&format!("{} và {}", b("a"), b("b"))])); assert_eq!((k.so, xem(&k.xml)), (2, ["[a]", "và", "[b]", ""].map(String::from).to_vec()));
    }
    #[test] fn doc_khong_chac_thi_giu_nguyen_va_bao() {
        for v in [vec![r"\begin{tabular}{cc}a & b", "Câu 2: gì"], vec![r"\begin{tabular}{cc}$a & b \\ c\end{tabular}"], vec![r"\begin{tabular}{q}a\end{tabular}"], vec![r"\begin{tabular}{c}\begin{tabular}{c}a\end{tabular}\end{tabular}"], vec![r"\begin{tabular}{c}\end{tabular}"], vec![r"\begin{tabular}{c}\multicolumn{2}{c}\end{tabular}"]] { let x = doan(&v); let k = lam(&x); assert_eq!((k.so, k.loi.len()), (0, 1), "{v:?} {:?}", k.loi); assert_eq!(k.xml, than(&x)) }
        // bang hong khong can bang sau
        let k = lam(&doan(&[r"\begin{tabular}{c}a", r"\begin{tabular}{c}b\end{tabular}", "x"])); assert_eq!((k.so, k.loi.len()), (1, 1)); assert_eq!(xem(&k.xml), [r"\begin{tabular}{c}a", "[b]", "x"]);
        let x = r"<w:p><w:r><w:t>\begin{tabular}{c}a</w:t></w:r><w:ins><w:r><w:t>b\end{tabular}</w:t></w:r></w:ins></w:p>"; let k = lam(x); assert_eq!((k.so, k.loi.len()), (0, 1)); assert!(k.loi[0].contains("Track Changes"));
    }
    #[test] fn khong_mat_gi() {
        let x = r#"<w:p><w:pPr><w:pStyle w:val="A"/></w:pPr><w:bookmarkStart w:id="1" w:name="m"/><w:r><w:rPr><w:color w:val="FF0000"/></w:rPr><w:t>Đề: \begin{tabular}{cc}đỏ &amp; </w:t></w:r><w:r><w:object><v:x/></w:object></w:r><w:r><w:t> \\ </w:t></w:r><m:oMath><m:r/></m:oMath><w:r><w:t>&amp;c\end{tabular}</w:t></w:r><w:bookmarkEnd w:id="1"/></w:p>"#; let k = lam(x);
        assert_eq!(xem(&k.xml), ["Đề:", "[đỏ|♦][♦|c]", ""]); for t in ["w:bookmarkStart", "w:bookmarkEnd", "<v:x/>"] { assert_eq!(k.xml.matches(t).count(), 1, "{t}") } assert!(k.xml.contains(r#"<w:rPr><w:color w:val="FF0000"/></w:rPr><w:t xml:space="preserve">đỏ</w:t>"#));
        // dau ngat phan nam trong doan cuoi cua bang: giu dung mot lan
        let k = lam(&format!(r#"<w:p><w:pPr><w:sectPr><w:cols/></w:sectPr></w:pPr><w:r><w:t>Đề {}</w:t></w:r></w:p>{}"#, r"\begin{tabular}{c}a\end{tabular}", doan(&["sau"]))); assert_eq!(k.xml.matches("<w:cols/>").count(), 1); assert_eq!(xem(&k.xml), ["Đề", "[a]", "", "sau"]);
    }
    #[test] fn bang_trong_o_cua_bang_word() { let k = lam(&format!("<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl><w:p/>", doan(&[r"\begin{tabular}{c}a\end{tabular}"]))); assert!(k.xml.contains("</w:tbl><w:p></w:p></w:tc>")) }
    /// smartTag long qua sau: khong tran stack, khong sua sai
    #[test] fn smarttag_long_khong_tran_stack() {
        let s = format!("<w:p>{}<w:r><w:t>{}</w:t></w:r>{}</w:p>", "<w:smartTag>".repeat(150), thoat(r"\begin{tabular}{c}a\end{tabular}"), "</w:smartTag>".repeat(150));
        let _ = doi(&than(&s)).unwrap();       // khong panic, khong tran stack
    }
}
