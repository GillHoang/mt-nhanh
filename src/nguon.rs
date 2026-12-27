//! Ghi nguon de vao dau moi cau: "Câu 1. (GK2 25-26 THPT Duy Tân) ...", chu dam mau xanh la. Chi them hoac thay dung cho do, phan con lai cua file giu nguyen.
use crate::{goi, loi::{Loi, Ma}, form::{doc_kieu, So}, xml::{ap_dung, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{io::{Cursor, Write}, sync::LazyLock};
use zip::{write::SimpleFileOptions, ZipWriter};

pub const MAU: &str = "00B050";
macro_rules! re { ($t:expr) => { LazyLock::new(|| Regex::new($t).unwrap()) } }
static NGOAC: LazyLock<Regex> = re!(r"^[\s\x{fffc}]*(\((?:[^()]|\([^()]*\))*\)|(?:GK|CK|HK)\s*(?:\d|I{1,2})\s+\d\d\s*[-–]\s*\d\d\b[^()]{0,60}\))");
static LA_NGUON: LazyLock<Regex> = re!(r"(?i)\b\d\d\s*[-–]\s*\d\d(?:\b|_)|\b(?:THPT|THCS|THPTQG|TNTHPT|SGK|SBT|SBD|KSCL|HSG|Sở|Chuyên|Trường|(?:GK|CK|HK)\s*(?:\d|I{1,2}))\b|^\((?:trích|đề|nguồn)\b");
static DIEM: LazyLock<Regex> = re!(r"(?i)^\(\s*[\d.,/]+\s*(?:điểm|đ)\s*\)");
static VI_DU: LazyLock<Regex> = re!(r"(?i)^\s*(?:(?:ví\s*dụ|vd|bài\s*(?:tập|toán)?|câu)\s*\d*\s*[.:)]*\s*)?");
static THE: LazyLock<Regex> = re!(r"(?i)^\s*\[\s*(?:NGUỒN|NGUON)\s*\]\s*:?\s*(.*)$");
static CAU: LazyLock<Regex> = re!(r"(?i)^\s*(?P<t1>\[\s*(?:TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*[:.]?\s*)?(?P<c>(?P<k>câu|bài)\s*(?:hỏi\s*)?\d+\s*(?P<d>[.:)]*)\s*)?(?P<t2>\[\s*(?:TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*[:.]?\s*)?");
static PA: LazyLock<Regex> = re!(r"^\s*(?:[A-D]\s*[.)]|[a-h]\s*\))");

/// Nguon da co o dau doan chu: vi tri byte cua cum "(...)"
pub fn tim(s: &str) -> Option<(usize, usize)> { let m = NGOAC.captures(s)?.get(1)?; (LA_NGUON.is_match(m.as_str()) && !DIEM.is_match(m.as_str())).then(|| (m.start(), m.end())) }

/// "GK2 - 2025 2026 - THPT Duy Tân" -> "GK2 25-26 THPT Duy Tân"
pub fn tu_ten(ten: &str) -> String {
    static DUOI: LazyLock<Regex> = re!(r"(?i)\s*(?:\(\d{4}-\d\d-\d\d[^)]*\)|\(\d+\)|- copy|[ _](?:format|mathtype))\s*$"); static DAU: LazyLock<Regex> = re!(r"(?i)^\s*đề\s+(?:thi\s+)?"); static NAM: LazyLock<Regex> = re!(r"\b(?:20)?(\d\d)\s*[-–\s]\s*(?:20)?(\d\d)\b");
    let mut s = ten.to_string(); while let Some(m) = DUOI.find(&s) { s.truncate(m.start()) } let s = DAU.replace(&s.replace('_', " "), "").into_owned();
    let gon = |x: &str| x.split_whitespace().collect::<Vec<_>>().join(" "); let bo = |x: &str| { let x = x.trim_matches([' ', '-', '–', ',', '.']); if x.contains(' ') { x.to_string() } else { x.replace('-', " ") } };
    let nam = NAM.captures_iter(&s).find(|m| m[2].parse::<u32>().ok() == m[1].parse::<u32>().ok().map(|x| x + 1)); let Some(m) = nam else { return gon(&bo(&s)) };
    gon(&format!("{} {}-{} {}", s[..m.get(0).unwrap().start()].replace(['-', '–'], " "), &m[1], &m[2], bo(&s[m.get(0).unwrap().end()..])))
}
/// Ten file co ghi nguon that khong ("Document1" thi khong)
pub fn ro(s: &str) -> bool { LA_NGUON.is_match(&format!("({s})")) }
/// Bo ngoac va khoang trang thua nguoi dung go kem
pub fn sach(s: &str) -> String { let s = s.trim(); let s = s.strip_prefix('(').and_then(|x| x.strip_suffix(')')).filter(|x| !x.contains('(')).unwrap_or(s); s.split_whitespace().collect::<Vec<_>>().join(" ") }

#[derive(Default, Debug, PartialEq)]
pub struct Bao { /// cau vua ghi nguon
    pub moi: usize, /// cau co san nguon, giu nguyen
    pub giu: usize, /// cau duoc thay (hoac xoa) nguon cu
    pub thay: usize, /// so dong the [NGUỒN]
    pub the: usize, /// cau chua co nguon
    pub chua: usize, /// cac nguon dang co trong file, theo thu tu gap, kem so cau
    pub ke: Vec<(String, usize)> }

/// Ghi vao nhung cau nao
#[derive(Clone, Debug, PartialEq)]
pub enum Che { /// chi cau chua co nguon
    Moi, /// moi cau, co san thi thay
    Het, /// chi thay o cau da co nguon
    Co, /// chi thay dung nguon nay (khoa)
    Cu(String) }
/// Hai nguon giong nhau khi chi khac hoa thuong, khoang trang, dau ngoac ngoai cung
pub fn khoa(s: &str) -> String { gon_ngoac(s).to_lowercase() }
fn gon_ngoac(s: &str) -> String { let s = s.trim(); let s = match s.strip_prefix('(') { Some(x) => x.strip_suffix(')').unwrap_or(x), None if s.matches(')').count() > s.matches('(').count() => s.strip_suffix(')').unwrap_or(s), None => s }; s.split_whitespace().collect::<Vec<_>>().join(" ") }
/// Xem file dang co nhung nguon nao, khong sua gi
pub fn xem(goc: &[u8]) -> Result<Bao, Loi> { ghi(goc, Some(""), &Che::Moi).map(|x| x.1) }

/// Mot ky tu cua doan: vi tri byte, nut chua no (w:t, hoac vat the khac khi c = U+FFFC, Tab)
struct Kt { c: char, a: usize, b: usize, nut: usize }

/// nguon: ghi cho cac cau dung truoc the [NGUỒN] dau tien; None thi chi lam theo the. Tra ve None neu file khong doi
pub fn ghi(goc: &[u8], nguon: Option<&str>, che: &Che) -> Result<(Option<Vec<u8>>, Bao), Loi> {
    let e = |e: zip::result::ZipError| e.to_string(); let mut z = goi::mo(goc)?;
    let mut lay = |t: &str| String::from_utf8(goi::lay(&mut z, t)?).ok();
    let xml = lay("word/document.xml").ok_or_else(|| Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính"))?; let kieu = doc_kieu(&lay("word/styles.xml").unwrap_or_default()); let mut so = So::doc(&lay("word/numbering.xml").unwrap_or_default());
    let (sua, bao) = tim_cho(&Cay::doc(&xml)?, &kieu.so, &mut so, nguon, che); if sua.is_empty() { return Ok((None, bao)); }
    let ra = ap_dung(&xml, sua)?; Cay::doc(&ra).map_err(|e| Loi::moi(Ma::FileHong, format!("lỗi khi ghép: {e}")))?;
    let mut o = ZipWriter::new(Cursor::new(vec![]));
    for i in 0..z.len() { let f = z.by_index_raw(i).map_err(e)?; if goi::ten(&f) == "word/document.xml" { drop(f); o.start_file("word/document.xml", SimpleFileOptions::default()).map_err(e)?; o.write_all(ra.as_bytes()).map_err(|e| e.to_string())? } else { o.raw_copy_file(f).map_err(e)? } }
    Ok((Some(o.finish().map_err(e)?.into_inner()), bao))
}

fn lay_kt(c: &Cay, p: usize) -> Vec<Kt> {
    let mut t: Vec<Kt> = vec![];
    for i in c.chau(p) {
        if c.to_tien(i, "w:p") != Some(p) || c.to_tien(i, "w:del").is_some() { continue; }
        match c.ten(i) {
            "w:t" => { let (mut a, b) = (c.n[i].mo_het, c.n[i].dong); while a < b { let (k, n) = ky_tu(&c.s[a..b]); t.push(Kt { c: k, a, b: a + n, nut: i }); a += n } }
            "w:tab" if c.ten(c.n[i].cha) == "w:r" => t.push(Kt { c: '\t', a: c.n[i].dau, b: c.n[i].dau, nut: i }),
            "w:br" => t.push(Kt { c: '\n', a: c.n[i].dau, b: c.n[i].dau, nut: i }),
            "w:object" | "w:drawing" | "w:pict" | "m:oMath" if t.last().is_none_or(|x| x.nut == i || c.n[x.nut].cuoi <= c.n[i].dau) => t.push(Kt { c: '\u{fffc}', a: c.n[i].dau, b: c.n[i].dau, nut: i }),
            _ => {}
        }
    }
    t
}
fn moc_nguon(c: &Cay, t: &[Kt], s: &str, tu_dong: bool, co_cau: bool) -> Option<(usize, usize, bool)> {
    let m = CAU.captures(s).unwrap(); let the = m.name("t1").or(m.name("t2")).is_some(); let het = m.get(0).unwrap().end();
    let go = m.name("c").is_some() && (m["k"].to_lowercase() == "câu" || the || co_cau) && (!m["d"].is_empty() || the || s[het..].starts_with('('));
    // "Ví dụ 1. (nguon)" khong phai cau de ghi them, nhung co nguon thi van doi, xoa duoc
    let cau = go || the || (tu_dong && !PA.is_match(s)); let vd = VI_DU.find(s).map_or(0, |x| x.end()); if !cau && tim(&s[vd..]).is_none() { return None; }
    let k = if !cau { vd } else if go || the { het } else { s.len() - s.trim_start().len() }; let vt = |b: usize| s[..b].chars().count(); let mut e = vt(k);
    // hinh noi dung truoc chu: ghi sau hinh
    while e < t.len() && t[e].c == '\u{fffc}' && c.ten(t[e].nut) != "m:oMath" && !c.tho(t[e].nut).contains("ProgID=\"Equation") && t[e + 1..].iter().any(|x| x.c.is_alphanumeric()) { e += 1 }
    let k = s.char_indices().nth(e).map_or(s.len(), |x| x.0);
    Some((e, k, cau))
}
fn giu_trang(c: &Cay, i: usize, sua: &mut Vec<Sua>) { if c.tt(i, "xml:space").is_none() { let x = (c.n[i].ten.1, c.n[i].ten.1, r#" xml:space="preserve""#.to_string()); if !sua.contains(&x) { sua.push(x) } } }
fn xoa_cu(t: &[Kt], e: usize, cu: Option<usize>) -> Vec<(usize, usize, usize)> {
    let mut xoa: Vec<(usize, usize, usize)> = vec![];
    if let Some(b) = cu { for x in &t[e..b] { match xoa.last_mut() { Some(l) if l.2 == x.nut => l.1 = x.b, _ => xoa.push((x.a, x.b, x.nut)) } } }
    xoa
}
fn dat_moi(c: &Cay, t: &[Kt], e: usize, moi: String, xoa: &mut Vec<(usize, usize, usize)>, sua: &mut Vec<Sua>) {
    if e >= t.len() { let r = c.to_tien(t[t.len() - 1].nut, "w:r").unwrap_or(t[t.len() - 1].nut); sua.push((c.n[r].cuoi, c.n[r].cuoi, moi)); return; }
    let x = &t[e]; let r = c.to_tien(x.nut, "w:r").filter(|&r| c.n[x.nut].cha == r || c.ten(x.nut) != "m:oMath");
    match r {
        None => sua.push((c.n[x.nut].dau, c.n[x.nut].dau, moi)),
        Some(r) if !t[..e].iter().any(|y| c.to_tien(y.nut, "w:r") == Some(r)) => sua.push((c.n[r].dau, c.n[r].dau, moi)),
        Some(r) => {
            let q = c.con(r, "w:rPr").map_or("", |q| c.tho(q)); let la_t = c.ten(x.nut) == "w:t"; if la_t { giu_trang(c, x.nut, sua) }
            let tach = if moi.is_empty() { String::new() } else if la_t { format!(r#"</w:t></w:r>{moi}<w:r>{q}<w:t xml:space="preserve">"#) } else { format!("</w:r>{moi}<w:r>{q}") };
            let den = if la_t { xoa.first().filter(|d| d.2 == x.nut).map(|d| d.1) } else { None }; if den.is_some() { xoa.remove(0); } sua.push((x.a, den.unwrap_or(x.a), tach))
        }
    }
}
struct Tim<'a, 'b> { c: &'a Cay<'a>, kieu_so: &'b std::collections::HashMap<String, (String, String)>, so: &'b mut So, che: &'b Che, doi: bool, sua: Vec<Sua>, bao: Bao, nay: Option<String>, co_cau: bool }
impl<'a, 'b> Tim<'a, 'b> {
    fn v(&self, i: usize, t: &str) -> Option<String> { self.c.con(i, t).and_then(|x| self.c.tt(x, "w:val")) }
    /// "Câu 6." khong co chu, de nam o dong a) ngay duoi: van ghi nguon. Dong trong Word tu danh so thi bo
    fn doan_trong(&mut self, p: usize, q: Option<usize>, tu_dong: bool) {
        let c = self.c;
        let ke = c.n[c.n[p].cha].con.iter().copied().find(|&x| x > p && c.ten(x) == "w:p").is_some_and(|x| c.chau(x).into_iter().any(|y| c.ten(y) == "w:t" && !c.s[c.n[y].mo_het..c.n[y].dong].trim().is_empty()) && c.con(x, "w:pPr").and_then(|q| c.con(q, "w:numPr")).and_then(|n| self.v(n, "w:numId")) != q.and_then(|q| c.con(q, "w:numPr")).and_then(|n| self.v(n, "w:numId")));
        if !(tu_dong && ke) { return; }
        let Some(ten) = self.nay.as_deref().filter(|x| !x.is_empty()) else { return };
        let k = q.map_or(c.n[p].mo_het, |q| c.n[q].cuoi);
        if c.n[p].dong < c.n[p].cuoi {
            let g = q.and_then(|q| c.con(q, "w:rPr")); let l = |k: &str| g.and_then(|q| c.con(q, k)).map_or("", |x| c.tho(x));
            self.sua.push((k, k, format!(r#"<w:r><w:rPr>{}<w:b/><w:bCs/><w:color w:val="{MAU}"/>{}{}</w:rPr><w:t xml:space="preserve">({}) </w:t></w:r>"#, l("w:rFonts"), l("w:sz"), l("w:szCs"), thoat(ten))));
            self.bao.moi += 1; self.co_cau = true;
        }
    }
    /// chu nguon lay font, co chu cua chu dung ngay sau
    fn chen(&mut self, t: &[Kt], e: usize, ten: &str, cu: Option<usize>) {
        let c = self.c;
        let rpr = |i: usize| c.to_tien(i, "w:r").and_then(|r| c.con(r, "w:rPr")); let mau_chu = t[e.min(t.len() - 1)..].iter().find(|x| c.ten(x.nut) == "w:t").or(t.iter().rfind(|x| c.ten(x.nut) == "w:t")).and_then(|x| rpr(x.nut));
        let lay = |k: &str| mau_chu.and_then(|q| c.con(q, k)).map_or("", |x| c.tho(x)); let truoc = e > 0 && !t[e - 1].c.is_whitespace();
        let moi = if ten.is_empty() { String::new() } else { format!(r#"<w:r><w:rPr>{}<w:b/><w:bCs/><w:color w:val="{MAU}"/>{}{}</w:rPr><w:t xml:space="preserve">{}({}) </w:t></w:r>"#, lay("w:rFonts"), lay("w:sz"), lay("w:szCs"), if truoc { " " } else { "" }, thoat(ten)) };
        // xoa nguon cu, moi w:t mot doan lien
        let mut xoa = xoa_cu(t, e, cu);
        dat_moi(c, t, e, moi, &mut xoa, &mut self.sua);
        for (a, b, i) in xoa { giu_trang(c, i, &mut self.sua); self.sua.push((a, b, String::new())) }
        if cu.is_some() { self.bao.thay += 1 } else { self.bao.moi += 1 }
    }
    fn doan(&mut self, p: usize) {
        let c = self.c; let q = c.con(p, "w:pPr");
        let num = q.and_then(|q| c.con(q, "w:numPr")).map(|n| (self.v(n, "w:numId").unwrap_or("0".into()), self.v(n, "w:ilvl").unwrap_or("0".into()))).or_else(|| q.and_then(|q| self.v(q, "w:pStyle")).and_then(|k| self.kieu_so.get(&k).cloned()));
        let tu_dong = num.and_then(|(a, b)| self.so.nhan(&a, &b)).is_some_and(|x| { let x = x.trim().to_lowercase(); x.starts_with("câu") || (self.co_cau && x.starts_with("bài")) });
        let t = lay_kt(c, p);
        if t.iter().all(|x| x.c.is_whitespace()) { self.doan_trong(p, q, tu_dong); return; }
        let s: String = t.iter().map(|x| x.c).collect();
        if let Some(m) = THE.captures(&s) {
            if self.doi { return; }
            self.nay = Some(sach(&m[1])).filter(|x| !x.is_empty()); self.bao.the += 1;
            if c.ten(c.n[p].cha) == "w:body" && !c.tho(p).contains("<w:sectPr") { self.sua.push((c.n[p].dau, c.n[p].cuoi, String::new())) }
            return;
        }
        let Some((e, k, cau)) = moc_nguon(c, &t, &s, tu_dong, self.co_cau) else { return };
        self.co_cau |= cau;
        let nhan = tim(&s[k..]).map(|(a, b)| gon_ngoac(&s[k + a..k + b]));
        match &nhan { Some(n) => match self.bao.ke.iter_mut().find(|x| khoa(&x.0) == khoa(n)) { Some(x) => x.1 += 1, None => self.bao.ke.push((n.clone(), 1)) }, None => self.bao.chua += 1 }
        if !cau && !self.doi { return; }
        let cu = tim(&s[k..]).map(|(_, b)| { let b = k + b; let r = &s[b..]; let t = r.trim_start_matches([' ', '\u{a0}']); s[..b].chars().count() + r[..r.len() - t.len()].chars().count() });
        let Some(ten) = self.nay.clone() else { if cu.is_some() { self.bao.giu += 1 } return };
        let duoc = match self.che { Che::Moi => cu.is_none(), Che::Het => true, Che::Co => cu.is_some(), Che::Cu(x) => nhan.as_deref().is_some_and(|n| khoa(n) == *x) };
        if !duoc || cu.is_some_and(|b| t[e..b].iter().any(|x| x.c == '\u{fffc}')) { if cu.is_some() { self.bao.giu += 1 } return; }
        if ten.is_empty() && cu.is_none() { return; }
        self.chen(&t, e, &ten, cu);
    }
}
fn tim_cho(c: &Cay, kieu_so: &std::collections::HashMap<String, (String, String)>, so: &mut So, nguon: Option<&str>, che: &Che) -> (Vec<Sua>, Bao) {
    let mut tim = Tim { c, kieu_so, so, che, doi: matches!(che, Che::Co | Che::Cu(_)), sua: vec![], bao: Bao::default(), nay: nguon.map(sach), co_cau: false };
    for p in 1..c.n.len() { if c.ten(p) != "w:p" || c.to_tien(p, "w:txbxContent").is_some() { continue; } tim.doan(p); }
    (tim.sua, tim.bao)
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn ten_file() {
        for (a, b) in [("GK2 - 2025 2026 - THPT Duy Tân", "GK2 25-26 THPT Duy Tân"), ("GK2 - 2025 - 2026 - THPT Chuyên Lương Thế Vinh", "GK2 25-26 THPT Chuyên Lương Thế Vinh"), ("GK2 2025-2026 Bùi Hữu Nghĩa - Cần Thơ", "GK2 25-26 Bùi Hữu Nghĩa - Cần Thơ"),
            ("GK2-2025-2026-THPT-An-Hải", "GK2 25-26 THPT An Hải"), ("CK2 25-26 THPT Tĩnh Gia", "CK2 25-26 THPT Tĩnh Gia"), ("Đề GK2_2025_2026_THPT Hoa Lư A (1)", "GK2 25-26 THPT Hoa Lư A"), ("GK2 25-26 THPT Duy Tân_Format - Copy", "GK2 25-26 THPT Duy Tân"), ("Document1", "Document1")] { assert_eq!(tu_ten(a), b) }
        assert!(ro("GK2 25-26 Yên Bái") && !ro("Document1")); assert_eq!(sach(" (GK2  25-26) "), "GK2 25-26");
    }
    #[test] fn nhan_nguon() { for s in ["(GK2 25-26 THPT Duy Tân) Cho", "(SGK – Luyện tập 1) Giải", "(THPT Nguyễn Du (Hà Nội)) Cho", "(25-26_PHÚ MỸ) Hàm", "GK2 25-26 THPT Trường Chinh) Cho"] { assert!(tim(s).is_some(), "{s}") } for s in ["(1,0 điểm) Cho", "(C) là đồ thị", "Cho (GK2 25-26)", "Cho hàm số (C)", "(0,5đ) Tính"] { assert!(tim(s).is_none(), "{s}") } }
    #[test] fn ghi_cau() {
        let p = |t: &str| format!("<w:p><w:r><w:t>{t}</w:t></w:r></w:p>"); let chay = |than: &str, n: Option<&str>, che: Che| { let x = format!("<w:document><w:body>{than}</w:body></w:document>"); let c = Cay::doc(&x).unwrap(); let (s, b) = tim_cho(&c, &Default::default(), &mut So::default(), n, &che); let r = ap_dung(&x, s).unwrap(); Cay::doc(&r).unwrap(); (Regex::new("<[^>]+>").unwrap().replace_all(&r.replace("</w:p>", "|"), "").into_owned(), b) };
        let than = p("Câu 1:Cho x") + &p("A. 1 B. 2") + &p("Câu 2: [TN] (GK1 24-25 THPT Cũ) Tính") + &p("Câu trắc nghiệm") + &p("Câu 3. (1,0 điểm) Giải");
        assert_eq!(chay(&than, Some("N"), Che::Moi), ("Câu 1: (N) Cho x|A. 1 B. 2|Câu 2: [TN] (GK1 24-25 THPT Cũ) Tính|Câu trắc nghiệm|Câu 3. (N) (1,0 điểm) Giải|".into(), Bao { moi: 2, giu: 1, chua: 2, ke: vec![("GK1 24-25 THPT Cũ".into(), 1)], ..Default::default() }));
        assert_eq!(chay(&than, Some("(N)"), Che::Het).0, "Câu 1: (N) Cho x|A. 1 B. 2|Câu 2: [TN] (N) Tính|Câu trắc nghiệm|Câu 3. (N) (1,0 điểm) Giải|"); assert_eq!(chay(&than, Some(""), Che::Het).0, "Câu 1:Cho x|A. 1 B. 2|Câu 2: [TN] Tính|Câu trắc nghiệm|Câu 3. (1,0 điểm) Giải|");
        assert_eq!(chay(&(p("[NGUỒN] Đề A") + &p("Câu 1: x") + &p("[Nguồn]: Đề B") + &p("Câu 1: y")), None, Che::Moi).0, "Câu 1: (Đề A) x|Câu 1: (Đề B) y|");
        // chi doi, xoa dung nguon duoc chon; cau khac va cau chua co nguon giu nguyen
        let than = p("Câu 1: (GKII 25-26 A) x") + &p("Câu 2: (GK2 25-26 B) y") + &p("Ví dụ 3. (gkii 25-26  A) z") + &p("Câu 4: t"); let cu = Che::Cu(khoa("(GKII 25-26 A)"));
        let (s, b) = chay(&than, Some("GK2 25-26 A"), cu.clone()); assert_eq!(s, "Câu 1: (GK2 25-26 A) x|Câu 2: (GK2 25-26 B) y|Ví dụ 3. (GK2 25-26 A) z|Câu 4: t|"); assert_eq!((b.thay, b.giu, b.moi, b.chua, b.ke), (2, 1, 0, 1, vec![("GKII 25-26 A".into(), 2), ("GK2 25-26 B".into(), 1)]));
        assert_eq!(chay(&than, Some(""), cu).0, "Câu 1: x|Câu 2: (GK2 25-26 B) y|Ví dụ 3. z|Câu 4: t|"); assert_eq!(chay(&than, Some(""), Che::Co).0, "Câu 1: x|Câu 2: y|Ví dụ 3. z|Câu 4: t|"); assert_eq!(khoa("GK2 25-26 X)"), "gk2 25-26 x");
    }
}
