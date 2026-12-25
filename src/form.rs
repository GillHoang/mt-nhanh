//! Format: tu file cau tho (Câu 1: [TN] ...) dung ra file dung form Tam Duc (khuon/form.docx, xem khuon/tao-form.py).
//! Doc tung doan thanh day ky tu + vat the (cong thuc, hinh), nhan cau va phuong an, roi viet lai tung khoi theo mau.
//! Chot an toan: moi chu cai, chu so, cong thuc, hinh cua file goc phai ra du trong file moi, thieu la bao loi va khong ghi.
use crate::{loi::{Loi, Ma}, goi::{self, ds_rels, duong, lay, lay_chu, ten_rels, Rel, Zip}, taicho::w, xml::{ap_dung, giai, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{collections::{HashMap, HashSet}, io::{Cursor, Write}, rc::Rc, sync::LazyLock};
use windows_sys::Win32::{Foundation::SIZE, Graphics::Gdi::*};
use zip::{write::SimpleFileOptions, ZipWriter};

type R<T> = Result<T, Loi>;
const FORM: &[u8] = include_bytes!("../khuon/form.docx");
const PAL: &str = r#"<w:rFonts w:ascii="Palatino Linotype" w:hAnsi="Palatino Linotype" w:cs="Times New Roman"/>"#;
/// Danh sach "Câu 1." va dau muc cua "Trả lời" trong form.docx. Word luu lai la doi ma nay va ma style, nen file goc phai nhan theo ten va noi dung
const SO_CAU: &str = "16"; const SO_TRA_LOI: &str = "15";
const VAT: char = '\u{fffc}';
macro_rules! re { ($t:expr) => { LazyLock::new(|| Regex::new($t).unwrap()) } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loai { Tn, Ds, Tln, Tl }
impl Loai {
    fn doc(s: &str) -> Option<Self> { Some(match s.to_uppercase().replace(['/', ' '], "").as_str() { "TN" => Self::Tn, "DS" | "ĐS" => Self::Ds, "TLN" => Self::Tln, "TL" => Self::Tl, _ => return None }) }
    fn ma(self) -> &'static str { ["TN", "DS", "TLN", "TL"][self as usize] }
    fn the(self) -> &'static str { ["[TN]", "[ĐS]", "[TLN]", "[TL]"][self as usize] }
}

/// Kieu chu duoc giu lai; font, co, mau cua file goc bo het
#[derive(Clone, Default, PartialEq)]
struct St { b: bool, i: bool, u: bool, gach: bool, an: bool, dung: u8, font: String, /// to do hay to nen: thuong la danh dau dap an dung
    dau: bool, /// nguon de "(GK2 25-26 THPT ...)" dau cau: dam, xanh la
    nguon: bool }
/// Cong thuc, hinh: XML da doi lien ket sang file moi
struct Vat { xml: String, rong: f64, hinh: bool, noi: bool, /// cong thuc MathType khong co chu nao: chi la may o vuong de dien dap an
    o_trong: bool }
#[derive(Clone)]
struct Tok { c: char, st: Rc<St>, vat: Option<Rc<Vat>> }
type Day = Vec<Tok>;
#[derive(Clone)]
enum Khoi { Doan { t: Day, giua: bool, loai: Option<Loai>, so: Option<String>, /// cau da dung form: de co nen hong (ĐS, TL) hay khong (TN, TLN)
    hong: Option<bool>, /// doan da dung form: XML chep nguyen neu cau khong co gi moi; rong la phan sau dau xuong dong cua doan truoc
    goc: Option<Rc<String>> }, Bang(String), /// khoi da dung form tu lan truoc: chep nguyen
    Nguyen { xml: String, tra_loi: bool } }
struct Cau { loai: Option<Loai>, hong: Option<bool>, /// XML de bai da dung form
    goc: Option<Rc<String>>, /// loai doc tu ten phan ("PHẦN III. ... TRẢ LỜI NGẮN")
    phan: Option<Loai>, dau_lai: bool, /// than[0] la de bai
    co_de: bool, than: Vec<Khoi> }
enum Muc { Cau(Cau), Chuong(String, String), Bai(String, Day), Dang(Day), LyThuyet(Vec<Khoi>), Khac(Khoi) }

#[derive(Default, Debug)]
pub struct Bao { pub dem: [usize; 4], /// so cau khong co the, tu doan loai
    pub doan: usize, pub canh: Vec<String> }

fn chu(t: &[Tok]) -> String { t.iter().map(|x| x.c).collect() }
fn dem_chu(t: &[Tok]) -> usize { t.iter().filter(|x| x.c.is_alphanumeric()).count() }
fn trong(t: &[Tok]) -> bool { t.iter().all(|x| x.vat.is_none() && x.c.is_whitespace()) }
fn cat_trang(t: &[Tok]) -> &[Tok] {
    let la = |x: &Tok| x.vat.is_none() && x.c.is_whitespace(); let Some(a) = t.iter().position(|x| !la(x)) else { return &[] }; let b = t.iter().rposition(|x| !la(x)).unwrap(); &t[a..=b]
}
fn chi_hinh(t: &[Tok]) -> bool { !trong(t) && t.iter().all(|x| x.vat.as_ref().map_or(x.c.is_whitespace(), |v| v.hinh)) }
/// Vi tri ky tu ung voi vi tri byte
fn vt(s: &str, b: usize) -> usize { s[..b].chars().count() }

// ---------------------------------------------------------------- do be rong chu
struct Thuoc { dc: HDC, f: [HFONT; 2] }
impl Thuoc {
    fn moi(ten: &str) -> Self { unsafe { let f = |dam: i32| CreateFontW(-1000, 0, 0, 0, dam, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, 0, 0, w(ten).as_ptr()); Thuoc { dc: CreateCompatibleDC(std::ptr::null_mut()), f: [f(400), f(700)] } } }
    /// Be rong o co 1 pt
    fn chu(&self, s: &str, dam: bool) -> f64 { let u: Vec<u16> = s.encode_utf16().collect(); let mut z = SIZE { cx: 0, cy: 0 }; unsafe { SelectObject(self.dc, self.f[dam as usize]); GetTextExtentPoint32W(self.dc, u.as_ptr(), u.len() as i32, &mut z); } z.cx as f64 / 1000.0 }
    fn day(&self, t: &[Tok]) -> f64 { let s: String = t.iter().filter(|x| x.vat.is_none()).map(|x| x.c).collect(); self.chu(&s, false) * 12.0 + t.iter().filter_map(|x| x.vat.as_ref()).filter(|v| !v.noi).map(|v| v.rong).sum::<f64>() }
}
impl Drop for Thuoc { fn drop(&mut self) { unsafe { DeleteDC(self.dc); for f in self.f { DeleteObject(f); } } } }

// ---------------------------------------------------------------- doc zip, chep cac phan sang file moi
struct Nhap<'a> { z: Zip<'a>, rels: HashMap<String, Rel>, da: HashMap<String, String>, rid: HashMap<String, String>, moi: Vec<(String, Vec<u8>)>, rel_moi: String, kieu: String, chen_kieu: Vec<(String, String)>, dem: usize }
impl<'a> Nhap<'a> {
    fn moi(goc: &'a [u8]) -> R<Self> {
        let mut z = goi::mo(goc)?;
        let rels = ds_rels(&lay_chu(&mut z, "word/_rels/document.xml.rels").unwrap_or_else(|| "<R/>".into()))?; let kieu = lay_chu(&mut z, "[Content_Types].xml").ok_or_else(|| Loi::moi(Ma::FileHong, "file hỏng"))?;
        Ok(Nhap { z, rels, da: HashMap::new(), rid: HashMap::new(), moi: vec![], rel_moi: String::new(), kieu, chen_kieu: vec![], dem: 0 })
    }
    fn kieu_cua(&self, p: &str) -> Option<String> {
        let c = Cay::doc(&self.kieu).ok()?; let d = p.rsplit('.').next().unwrap_or("");
        (1..c.n.len()).find(|&i| c.tt(i, "PartName").is_some_and(|x| x.trim_start_matches('/').eq_ignore_ascii_case(p))).or_else(|| (1..c.n.len()).find(|&i| c.tt(i, "Extension").is_some_and(|x| x.eq_ignore_ascii_case(d)))).and_then(|i| c.tt(i, "ContentType"))
    }
    /// Chep mot phan cung moi thu no tro toi. Tra ve ten moi
    fn phan(&mut self, p: &str) -> R<String> {
        if let Some(x) = self.da.get(p) { return Ok(x.clone()); }
        self.dem += 1; let duoi = p.rsplit('.').next().unwrap_or("bin").to_lowercase(); let ten = format!("word/{}/f{}.{duoi}", if p.contains("/embeddings/") { "embeddings" } else if p.contains("/media/") { "media" } else { "nhap" }, self.dem);
        self.da.insert(p.into(), ten.clone()); let b = lay(&mut self.z, p).ok_or_else(|| Loi::moi(Ma::FileHong, format!("file thiếu {p}")))?;
        if let Some(k) = self.kieu_cua(p) { self.chen_kieu.push((ten.clone(), k)) }
        if let Some(r) = lay_chu(&mut self.z, &ten_rels(p)) {
            let mut o = String::new();
            for (id, x) in ds_rels(&r)? { let d = if x.ngoai { x.dich.clone() } else { format!("/{}", self.phan(&duong(p, &x.dich))?) }; o += &format!(r#"<Relationship Id="{id}" Type="{}" Target="{}"{}/>"#, thoat(&x.kieu), thoat(&d), if x.ngoai { r#" TargetMode="External""# } else { "" }) }
            self.moi.push((ten_rels(&ten), format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{o}</Relationships>"#).into_bytes()));
        }
        self.moi.push((ten.clone(), b)); Ok(ten)
    }
    fn lien(&mut self, id: &str) -> R<String> {
        if let Some(x) = self.rid.get(id) { return Ok(x.clone()); }
        let (kieu, dich, ngoai) = match self.rels.get(id) { Some(r) => (r.kieu.clone(), r.dich.clone(), r.ngoai), None => return Ok(id.into()) };
        let d = if ngoai { dich } else { format!("/{}", self.phan(&duong("word/document.xml", &dich))?) }; let m = format!("rIdF{}", self.rid.len() + 1);
        self.rel_moi += &format!(r#"<Relationship Id="{m}" Type="{}" Target="{}"{}/>"#, thoat(&kieu), thoat(&d), if ngoai { r#" TargetMode="External""# } else { "" }); self.rid.insert(id.into(), m.clone()); Ok(m)
    }
    /// Anh WMF khong ghi chu nao
    fn anh_khong_chu(&mut self, id: &str) -> bool {
        let Some(p) = self.rels.get(id).map(|r| duong("word/document.xml", &r.dich)) else { return false }; let Some(b) = lay(&mut self.z, &p) else { return false };
        let u = |i: usize| b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize); let mut i = if b.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) { 22 } else { 0 }; if u(i) != 1 || u(i + 2) != 9 { return false; } i += 18;
        loop { let n = u(i) | u(i + 2) << 16; match u(i + 4) { _ if n < 3 => return true, 0x0a32 if b.get(i + 14..i + 14 + u(i + 10)).is_none_or(|t| t.iter().any(|&x| x > 32)) => return false, 0x0521 => return false, _ => i += n * 2 } if i >= b.len() { return true; } }
    }
    /// Doi moi lien ket trong mot manh XML
    fn doi(&mut self, x: &str) -> R<String> {
        static RE: LazyLock<Regex> = re!(r#"\br:[A-Za-z]+="([^"]+)""#);
        static BO: LazyLock<Regex> = re!(r"(?s)<w:(?:footnoteReference|endnoteReference|commentReference|commentRangeStart|commentRangeEnd|bookmarkStart|bookmarkEnd)\b[^>]*/>|<w:sectPr\b.*?</w:sectPr>");
        let x = &*BO.replace_all(x, ""); let mut s: Vec<Sua> = vec![]; for m in RE.captures_iter(x) { let g = m.get(1).unwrap(); s.push((g.start(), g.end(), self.lien(g.as_str())?)) } ap_dung(x, s)
    }
}

// ---------------------------------------------------------------- danh so tu dong cua Word
#[derive(Default)]
pub struct So { num: HashMap<String, (String, HashMap<String, i64>)>, cap: HashMap<(String, String), (String, String, i64)>, dem: HashMap<(String, u8), i64>, da: HashSet<String> }
impl So {
    pub fn doc(s: &str) -> Self {
        let mut o = So::default(); let Ok(c) = Cay::doc(s) else { return o }; let v = |i: usize, t: &str| c.con(i, t).and_then(|x| c.tt(x, "w:val"));
        for i in 1..c.n.len() { match c.ten(i) {
            "w:abstractNum" => { let a = c.tt(i, "w:abstractNumId").unwrap_or_default(); for &l in &c.n[i].con { if c.ten(l) == "w:lvl" { o.cap.insert((a.clone(), c.tt(l, "w:ilvl").unwrap_or_default()), (v(l, "w:numFmt").unwrap_or("decimal".into()), v(l, "w:lvlText").unwrap_or_default(), v(l, "w:start").and_then(|x| x.parse().ok()).unwrap_or(1))); } } }
            "w:num" => { let mut g = HashMap::new(); for &l in &c.n[i].con { if c.ten(l) == "w:lvlOverride" { if let Some(x) = v(l, "w:startOverride").and_then(|x| x.parse().ok()) { g.insert(c.tt(l, "w:ilvl").unwrap_or_default(), x); } } } o.num.insert(c.tt(i, "w:numId").unwrap_or_default(), (v(i, "w:abstractNumId").unwrap_or_default(), g)); }
            _ => {} } }
        o
    }
    /// Nhan cua doan ke tiep trong danh sach: "Câu 3.", "a)", "•"
    pub fn nhan(&mut self, id: &str, cap: &str) -> Option<String> {
        let (a, g) = self.num.get(id)?.clone(); let n: u8 = cap.parse().ok()?; let (kieu, mau, dau) = self.cap.get(&(a.clone(), cap.to_string()))?.clone();
        if self.da.insert(id.into()) { for (l, x) in g { if let Ok(l) = l.parse() { self.dem.insert((a.clone(), l), x - 1); } } }
        *self.dem.entry((a.clone(), n)).or_insert(dau - 1) += 1; for l in n + 1..9 { self.dem.remove(&(a.clone(), l)); }
        if kieu == "bullet" { return Some("•".into()); } if kieu == "none" { return None; }
        let mut s = mau; for l in 0..=n { let k = format!("%{}", l + 1); if s.contains(&k) { let (f, d) = self.cap.get(&(a.clone(), l.to_string())).map(|x| (x.0.clone(), x.2)).unwrap_or(("decimal".into(), 1)); s = s.replace(&k, &so_kieu(*self.dem.get(&(a.clone(), l)).unwrap_or(&d), &f)) } }
        (!s.trim().is_empty()).then_some(s)
    }
}
fn so_kieu(n: i64, f: &str) -> String {
    let chu = |a: u8| if n > 0 { ((a + ((n - 1) % 26) as u8) as char).to_string().repeat(((n - 1) / 26 + 1) as usize) } else { n.to_string() };
    let la = || { let (mut n, mut o) = (n.max(0), String::new()); for (v, s) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] { while n >= v { o += s; n -= v } } o };
    match f { "lowerLetter" => chu(b'a'), "upperLetter" => chu(b'A'), "upperRoman" => la(), "lowerRoman" => la().to_lowercase(), _ => n.to_string() }
}

// ---------------------------------------------------------------- doc file goc
#[derive(Default)]
pub struct Kieu { ten: HashMap<String, String>, pub so: HashMap<String, (String, String)> }
pub fn doc_kieu(s: &str) -> Kieu {
    let mut k = Kieu::default(); let Ok(c) = Cay::doc(s) else { return k }; let mut nen: HashMap<String, String> = HashMap::new(); let v = |i: usize, t: &str| c.con(i, t).and_then(|x| c.tt(x, "w:val"));
    for i in 1..c.n.len() { if c.ten(i) == "w:style" { let id = c.tt(i, "w:styleId").unwrap_or_default(); if let Some(t) = v(i, "w:name") { k.ten.insert(id.clone(), t.to_lowercase()); } if let Some(b) = v(i, "w:basedOn") { nen.insert(id.clone(), b); } if let Some(n) = c.con(i, "w:pPr").and_then(|p| c.con(p, "w:numPr")) { if let Some(x) = v(n, "w:numId") { k.so.insert(id, (x, v(n, "w:ilvl").unwrap_or("0".into()))); } } } }
    for id in k.ten.keys().cloned().collect::<Vec<_>>() { let mut x = id.clone(); for _ in 0..12 { if let Some(n) = k.so.get(&x).cloned() { k.so.insert(id.clone(), n); break; } match nen.get(&x) { Some(b) => x = b.clone(), None => break } } }
    k
}

struct Doc<'a, 'b> { c: &'b Cay<'b>, n: Nhap<'a>, kieu: Kieu, so: So, la_form: bool, /// style cua form theo ten
    form: HashMap<String, String>, mat: usize, truong: usize, bang_cau: usize, thuong: Rc<St> }
fn bat(c: &Cay, r: usize, t: &str) -> bool { c.con(r, t).is_some_and(|x| !matches!(c.tt(x, "w:val").as_deref(), Some("0" | "false" | "none" | "off"))) }
/// Bang ten chuong ve san bang khung chu: lay lai chu "CHƯƠNG VII" va ten chuong
fn bang_chuong(c: &Cay, p: usize) -> Option<(String, String)> {
    let ch = c.chau(p); let trong_fb = |mut i: usize| { while i != p { if c.ten(i) == "mc:Fallback" { return true; } i = c.n[i].cha } false };
    let v: Vec<String> = ch.iter().copied().filter(|&i| c.ten(i) == "w:txbxContent" && !trong_fb(i)).map(|i| c.chau(i).into_iter().filter(|&x| c.ten(x) == "w:t").map(|x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>().trim().to_string()).filter(|t| !t.is_empty()).collect();
    if v.len() != 2 { return None; } let k = v.iter().position(|t| CHUONG.captures(t).is_some_and(|m| m[2].is_empty()))?; Some((v[k].clone(), v[1 - k].clone()))
}
/// Be rong dong chu cua form (pt); hinh rong hon thi thu lai cho vua
const RONG: f64 = 550.0;
fn nho_hinh(x: &str, k: f64) -> String {
    static EMU: LazyLock<Regex> = re!(r#"<(wp:extent|a:ext) cx="(\d+)" cy="(\d+)""#); static VML: LazyLock<Regex> = re!(r"\b(width|height):([\d.]+)(pt|in|cm|px|mm)"); let (mut a, mut b) = (false, false);
    let x = EMU.replace_all(x, |m: &regex::Captures| { let d = if &m[1] == "a:ext" { &mut a } else { &mut b }; if std::mem::replace(d, true) { return m[0].to_string(); } let g = |i: usize| (m[i].parse::<f64>().unwrap_or(0.0) * k).round(); format!(r#"<{} cx="{}" cy="{}""#, &m[1], g(2), g(3)) }).into_owned();
    if a || b { x } else { VML.replacen(&x, 2, |m: &regex::Captures| format!("{}:{:.2}{}", &m[1], m[2].parse::<f64>().unwrap_or(0.0) * k, &m[3])).into_owned() }
}
fn cm_pt(s: &str, k: &str) -> Option<f64> {
    let x = s.split(';').find_map(|x| x.trim().strip_prefix(k)?.trim().strip_prefix(':').map(|x| x.trim().to_string()))?; let i = x.find(|c: char| c.is_alphabetic()).unwrap_or(x.len()); let v: f64 = x[..i].parse().ok()?;
    Some(v * match &x[i..] { "in" => 72.0, "cm" => 28.3465, "mm" => 2.83465, "px" => 0.75, _ => 1.0 })
}
impl Doc<'_, '_> {
    fn khoi(&mut self, cha: usize, o: &mut Vec<Khoi>) -> R<()> {
        for i in self.c.n[cha].con.clone() { match self.c.ten(i) {
            "w:p" => self.doan(i, o)?, "w:tbl" => { let x = self.bang(i)?; o.push(x) }
            "w:sdt" | "w:sdtContent" | "w:ins" | "w:moveTo" | "w:customXml" | "w:smartTag" => self.khoi(i, o)?,
            _ => {} } }
        Ok(())
    }
    fn doan(&mut self, i: usize, o: &mut Vec<Khoi>) -> R<()> {
        let c = self.c; let q = c.con(i, "w:pPr"); let v = |t: &str| q.and_then(|q| c.con(q, t)).and_then(|x| c.tt(x, "w:val")); let kieu = v("w:pStyle").unwrap_or_default();
        let num = q.and_then(|q| c.con(q, "w:numPr")).map(|n| { let g = |t: &str| c.con(n, t).and_then(|x| c.tt(x, "w:val")); (g("w:numId").unwrap_or("0".into()), g("w:ilvl").unwrap_or("0".into())) }).or_else(|| self.kieu.so.get(&kieu).cloned());
        let nhan = num.as_ref().and_then(|(a, b)| self.so.nhan(a, b));
        if self.la_form && (self.kieu.ten.get(&kieu).is_some_and(|x| x == "bài" || x == "dạng") || c.chau(i).into_iter().any(|x| c.ten(x) == "w:txbxContent")) { let xml = self.kieu_form(c.tho(i), "")?; o.push(Khoi::Nguyen { xml, tra_loi: false }); return Ok(()); }
        if !self.la_form { if let Some((a, b)) = bang_chuong(c, i) { let st = self.thuong.clone(); o.push(Khoi::Doan { t: format!("[CHƯƠNG] {a}|{b}").chars().map(|c| Tok { c, st: st.clone(), vat: None }).collect(), giua: false, loai: None, so: None, hong: None, goc: None }); return Ok(()); } }
        let mut t: Day = vec![]; let mut dau: Vec<String> = vec![]; self.di(i, &mut t, &mut dau)?;
        if self.la_form && num.is_some() && TRA_LOI.is_match(&chu(&t)) && !tl_trong(&t) { let xml = self.kieu_form(c.tho(i), &format!(r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="{SO_TRA_LOI}"/></w:numPr>"#))?; o.push(Khoi::Nguyen { xml, tra_loi: true }); return Ok(()); }
        // hoa van duoi ten bai
        if self.la_form && chi_hinh(&t) && matches!(o.last(), Some(Khoi::Nguyen { xml, tra_loi: false }) if !xml.is_empty()) { let xml = self.kieu_form(c.tho(i), "")?; o.push(Khoi::Nguyen { xml, tra_loi: false }); return Ok(()); }
        if chu(&t).trim_start().starts_with("KHUNG ĐỂ COPY") { o.push(Khoi::Nguyen { xml: String::new(), tra_loi: false }); return Ok(()); }       // dau hieu bat dau phan khung de copy cua lan truoc
        // dau hieu loai cau nam trong bookmark; chep, dan trong Word co the lam no troi sang dong khac nen phai khop voi nen cua de
        let hong = (self.la_form && nhan.as_ref().is_some_and(|x| x.starts_with("Câu") && x.ends_with('.'))).then(|| q.and_then(|q| c.con(q, "w:shd")).and_then(|x| c.tt(x, "w:fill")).is_some_and(|x| x == "FEECFA"));
        let goc = if self.la_form { let la_cau = hong.is_some(); let tho = c.tho(i); let ds_khac = nhan.is_some() && !la_cau;
            // tieu de go tran (khong mau, khong canh giua) thi con phai xep; danh so kieu khac thi doi thanh chu
            let tran = !tho.contains("<w:jc w:val=\"center\"") && !c.chau(i).into_iter().any(|x| c.ten(x) == "w:color" && !matches!(c.tt(x, "w:val").as_deref(), Some("auto" | "000000"))) && { let s = chu(&t); DANG.is_match(&s) || BAI.is_match(&s) || CHUONG.is_match(&s) };
            if ds_khac || tran || ["<w:ins ", "<w:del ", "<w:moveFrom", "<w:instrText"].iter().any(|k| tho.contains(k)) { None } else { Some(Rc::new(self.kieu_form(tho, if la_cau { r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="@SO@"/></w:numPr>"# } else { "" })?)) } } else { None };
        let loai = dau.iter().filter_map(|x| Loai::doc(x.strip_prefix("_TDE_")?.split('_').next()?)).find(|x| hong == Some(matches!(x, Loai::Ds | Loai::Tl))); let giua = v("w:jc").is_some_and(|x| x == "center");
        // nhan tu dong tinh rieng, khong tinh la chu cua file goc
        let so = nhan.clone(); let mut dong = t.split(|x| x.vat.is_none() && x.c == '\n').map(|x| x.to_vec()).collect::<Vec<_>>();
        if let Some(n) = nhan { let st = self.thuong.clone(); let mut d: Day = n.chars().chain([' ']).map(|c| Tok { c, st: st.clone(), vat: None }).collect(); d.append(&mut dong[0]); dong[0] = d }
        for (k, t) in dong.into_iter().enumerate() { o.push(Khoi::Doan { t, giua, loai: if k == 0 { loai } else { None }, so: if k == 0 { so.clone() } else { None }, hong: if k == 0 { hong } else { None }, goc: goc.as_ref().map(|g| if k == 0 { g.clone() } else { Rc::new(String::new()) }) }) }
        Ok(())
    }
    /// Chep nguyen mot khoi da dung form: doi ma style sang ma cua form theo ten, danh so thay bang so
    fn kieu_form(&mut self, x: &str, so: &str) -> R<String> {
        static KIEU: LazyLock<Regex> = re!(r#"<w:(pStyle|rStyle|tblStyle) w:val="([^"]*)"/>"#); static NUM: LazyLock<Regex> = re!(r"(?s)<w:numPr>.*?</w:numPr>");
        let y = KIEU.replace_all(x, |m: &regex::Captures| self.kieu.ten.get(&m[2]).and_then(|t| self.form.get(t)).map_or(String::new(), |id| format!(r#"<w:{} w:val="{id}"/>"#, &m[1]))).into_owned();
        self.n.doi(&NUM.replace_all(&y, regex::NoExpand(so)))
    }
    fn di(&mut self, cha: usize, o: &mut Day, dau: &mut Vec<String>) -> R<()> {
        let c = self.c;
        for i in c.n[cha].con.clone() { match c.ten(i) {
            "w:r" => {
                let q = c.con(i, "w:rPr"); let mut s = St::default(); let mut vtri = String::new();
                if let Some(q) = q {
                    let v = |t: &str| c.con(q, t).and_then(|x| c.tt(x, "w:val")); let mau = v("w:color").and_then(|x| u32::from_str_radix(&x, 16).ok()).unwrap_or(0);
                    s = St { b: bat(c, q, "w:b"), i: bat(c, q, "w:i"), u: bat(c, q, "w:u"), gach: bat(c, q, "w:strike"), an: bat(c, q, "w:vanish"), dung: match v("w:vertAlign").as_deref() { Some("superscript") => 1, Some("subscript") => 2, _ => 0 },
                        font: c.con(q, "w:rFonts").and_then(|x| c.tt(x, "w:ascii").or_else(|| c.tt(x, "w:hAnsi"))).filter(|x| ["symbol", "wingdings", "webdings", "font awesome", "mt extra"].iter().any(|k| x.to_lowercase().starts_with(k))).unwrap_or_default(),
                        nguon: false, dau: bat(c, q, "w:highlight") || (mau >> 16 >= 0xc0 && (mau >> 8 & 255) < 0x50 && (mau & 255) < 0x50) };
                    if let Some(p) = c.con(q, "w:position") { vtri = c.tho(p).into() }
                }
                let s = Rc::new(s); let ky = |c: char| Tok { c, st: s.clone(), vat: None };
                for j in c.n[i].con.clone() { match c.ten(j) {
                    "w:t" => { let (mut a, b) = (c.n[j].mo_het, c.n[j].dong); while a < b { let (k, n) = ky_tu(&c.s[a..b]); o.push(ky(if k == '\n' || k == '\r' { ' ' } else { k })); a += n } }
                    "w:tab" | "w:ptab" => o.push(ky('\t')),
                    "w:br" => if !matches!(c.tt(j, "w:type").as_deref(), Some("page" | "column")) { o.push(ky('\n')) },
                    "w:cr" => o.push(ky('\n')), "w:noBreakHyphen" => o.push(ky('-')),
                    "w:sym" | "w:object" | "w:pict" | "w:drawing" | "mc:AlternateContent" => {
                        let ch = c.chau(j); let kieu = |t: &str| ch.iter().copied().find(|&x| c.ten(x) == t); let ole = kieu("o:OLEObject").and_then(|x| c.tt(x, "ProgID")).unwrap_or_default(); let hinh = c.ten(j) != "w:sym" && !ole.starts_with("Equation");
                        let kho = kieu("v:shape").or_else(|| kieu("v:group")).or_else(|| kieu("v:rect")).and_then(|x| c.tt(x, "style")).unwrap_or_default();
                        let rong = kieu("wp:extent").and_then(|x| c.tt(x, "cx")).and_then(|x| x.parse::<f64>().ok()).map(|x| x / 12700.0).or_else(|| cm_pt(&kho, "width")).unwrap_or(if hinh { 50.0 } else { 8.0 });
                        let noi = kieu("wp:anchor").is_some() || (kieu("wp:inline").is_none() && kho.contains("position:absolute"));
                        let (goc, rong) = if hinh && !noi && rong > RONG { (nho_hinh(c.tho(j), RONG / rong), RONG) } else { (c.tho(j).to_string(), rong) };
                        let o_trong = !hinh && c.ten(j) == "w:object" && TRA_LOI.is_match(&(chu(o) + "\u{fffc}")) && kieu("v:imagedata").and_then(|x| c.tt(x, "r:id")).is_some_and(|id| self.n.anh_khong_chu(&id));
                        let xml = format!("<w:r><w:rPr>{PAL}{vtri}</w:rPr>{}</w:r>", self.n.doi(&goc)?); o.push(Tok { c: VAT, st: self.thuong.clone(), vat: Some(Rc::new(Vat { xml, rong, hinh, noi, o_trong })) })
                    }
                    "w:footnoteReference" | "w:endnoteReference" => self.mat += 1,
                    "w:instrText" => { let t = giai(&c.s[c.n[j].mo_het..c.n[j].dong]); if t.trim_start().to_lowercase().starts_with("eq ") { self.truong += 1 } }
                    _ => {} } }
            }
            "m:oMath" => { let xml = self.n.doi(c.tho(i))?; let n = c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:t").map(|x| c.n[x].dong - c.n[x].mo_het).sum::<usize>(); o.push(Tok { c: VAT, st: self.thuong.clone(), vat: Some(Rc::new(Vat { xml, rong: n as f64 * 6.5 + 4.0, hinh: false, noi: false, o_trong: false })) }) }
            "w:bookmarkStart" => dau.extend(c.tt(i, "w:name")),
            "w:ins" | "w:moveTo" | "w:hyperlink" | "w:smartTag" | "w:sdt" | "w:sdtContent" | "w:fldSimple" | "w:customXml" | "m:oMathPara" => self.di(i, o, dau)?,
            _ => {} } }
        Ok(())
    }
    /// Bang giu nguyen o va vien, chi doi font, gian dong, style va can giua
    fn bang(&mut self, i: usize) -> R<Khoi> {
        let c = self.c; let goc = c.tho(i); let chau = c.chau(i); let t: String = chau.iter().filter(|&&x| c.ten(x) == "w:t").map(|&x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect();
        if self.la_form { let xml = self.kieu_form(goc, "")?; return Ok(if t.trim().is_empty() && !xml.contains("<w:drawing") { Khoi::Nguyen { xml, tra_loi: true } } else { Khoi::Bang(xml) }); }
        static CAU: LazyLock<Regex> = re!(r"(?i)^\s*câu\s*\d+\s*[.:]"); if CAU.is_match(&t) { self.bang_cau += 1 }
        let b0 = c.n[i].dau; let mut s: Vec<Sua> = vec![]; let bo = |x: usize| (c.n[x].dau - b0, c.n[x].cuoi - b0, String::new());
        const SAU: [&str; 14] = ["w:ind", "w:contextualSpacing", "w:mirrorIndents", "w:suppressOverlap", "w:jc", "w:textDirection", "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange"]; const GIAN: &str = r#"<w:spacing w:after="0" w:line="276" w:lineRule="auto"/>"#;
        for &x in std::iter::once(&i).chain(&chau) { let (d, m) = (c.n[x].dau - b0, c.n[x].mo_het - b0); match c.ten(x) {
            "w:tblStyle" | "w:pStyle" | "w:rStyle" => match c.tt(x, "w:val").and_then(|v| self.kieu.ten.get(&v)).and_then(|t| self.form.get(t)) { Some(id) => { let (a, b) = c.vt(x, "w:val").unwrap(); s.push((a - b0, b - b0, id.clone())) } None => s.push(bo(x)) },
            "w:numPr" | "w:tblInd" => s.push(bo(x)),
            "w:tblW" if c.con(c.n[x].cha, "w:jc").is_none() => s.push((c.n[x].cuoi - b0, c.n[x].cuoi - b0, r#"<w:jc w:val="center"/>"#.into())),
            "w:p" => match c.con(x, "w:pPr") {
                None if c.n[x].dong < c.n[x].cuoi => s.push((m, m, format!("<w:pPr>{GIAN}</w:pPr>"))),
                Some(q) if c.n[q].dong < c.n[q].cuoi && c.con(q, "w:spacing").is_none() => { let k = c.n[q].con.iter().find(|&&y| SAU.contains(&c.ten(y))).map_or(c.n[q].dong, |&y| c.n[y].dau) - b0; s.push((k, k, GIAN.into())) } _ => {} },
            "w:r" => match c.con(x, "w:rPr") {
                None if c.n[x].dong < c.n[x].cuoi => s.push((m, m, format!("<w:rPr>{PAL}</w:rPr>"))),
                Some(q) => match c.con(q, "w:rFonts") {
                    Some(f) => if !c.tt(f, "w:ascii").is_some_and(|t| ["symbol", "wingdings", "mt extra"].iter().any(|k| t.to_lowercase().starts_with(k))) { s.push((c.n[f].dau - b0, c.n[f].cuoi - b0, PAL.into())) },
                    None if c.n[q].dong < c.n[q].cuoi => { let k = c.con(q, "w:rStyle").map_or(c.n[q].mo_het, |y| c.n[y].cuoi) - b0; s.push((k, k, PAL.into())) } _ => {} }, _ => {} },
            _ => { let _ = d; } } }
        let x = ap_dung(goc, s)?; Ok(Khoi::Bang(self.n.doi(&x)?))
    }
}

// ---------------------------------------------------------------- chia cau
static THE: LazyLock<Regex> = re!(r"(?i)\[\s*(TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*[:.]?");
static CAU: LazyLock<Regex> = re!(r"(?i)^\s*(?:\[\s*(?:TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*)?(?:(câu|bài|ví dụ)\s*(?:hỏi\s*)?(\d+)\s*([.:)]*))?\s*");
static MUC_THE: LazyLock<Regex> = re!(r"(?i)^\s*\[\s*(CHƯƠNG|CHUONG|BÀI|BAI|DẠNG|DANG|PHẦN|PHAN|LT|LÝ THUYẾT)\s*\]\s*");
static CHUONG: LazyLock<Regex> = re!(r"(?i)^\s*((?:chương|chuyên đề)\s+(?:[IVX]+|\d+))\s*[|.:–-]?\s*(.*?)\s*$");
static BAI: LazyLock<Regex> = re!(r"(?i)^\s*(?:§\s*|bài\s+)(\d+)\s*[.:–-]\s*");
static DANG: LazyLock<Regex> = re!(r"(?i)^\s*(?:phần|dạng|chủ đề)\s+(?:[IVX]+|\d+|[A-D])\s*[.:)–-]|^\s*(?:trắc nghiệm|đúng sai|trả lời ngắn|tự luận)\s*[.:]?\s*$");
/// "Trả lời:" con trong (chi co o vuong, dau cham): thay bang khung cua form
static TRA_LOI: LazyLock<Regex> = re!(r"(?i)^\W*trả lời\s*(?::|\x{fffc}|$)"); static TL_TRONG: LazyLock<Regex> = re!(r"(?i)^\W*trả lời\s*:?[\s\x{fffc}.…_□|]*$"); const KHUNG_TL: &str = "@TL@";
fn tl_trong(t: &[Tok]) -> bool { TL_TRONG.is_match(&chu(t)) && t.iter().all(|x| x.vat.as_ref().is_none_or(|v| v.hinh || v.o_trong)) }
fn loai_phan(s: &str) -> Option<Loai> { let s = s.to_lowercase(); let co = |v: &[&str]| v.iter().any(|x| s.contains(x)); Some(if co(&["trả lời ngắn"]) { Loai::Tln } else if co(&["đúng sai", "đúng/sai", "đúng / sai", "đúng, sai", "đúng – sai", "đúng - sai", "đúng hoặc sai"]) { Loai::Ds } else if co(&["tự luận"]) { Loai::Tl } else if co(&["nhiều phương án", "nhiều lựa chọn", "khách quan"]) { Loai::Tn } else { return None }) }
static HET: LazyLock<Regex> = re!(r"(?i)^[\s\-–—_.*=]*hết[\s\-–—_.*=]*$");
static GIAI: LazyLock<Regex> = re!(r"(?i)^\s*(?:lời giải(?: chi tiết)?|hướng dẫn giải|hướng dẫn|bài giải|giải|đáp án)\s*(?:[.:]|$)");

fn tu(t: &[Tok], s: &str, b: usize) -> Day { t[vt(s, b)..].to_vec() }
/// Tra ve cac muc, so chu da bo (the, "Câu 1:" vi form tu danh so), so hinh da bo (khung de copy cua lan truoc)
fn chia(ds: Vec<Khoi>) -> (Vec<Muc>, usize, usize) {
    let mut o: Vec<Muc> = vec![]; let (mut bo, mut bo_vat) = (0, 0); let mut khung = false; let (mut co_cau, mut co_bai, mut co_chuong) = (false, false, false); let mut ly = false; let mut phan = None;
    let mut ds = ds.into_iter().peekable();
    while let Some(k) = ds.next() {
        let Khoi::Doan { mut t, giua, loai, mut so, hong, goc } = k else {
            if let Khoi::Nguyen { xml, tra_loi } = &k { if xml.is_empty() { khung = true; continue; } if khung && *tra_loi { continue; } if !tra_loi { khung = false; ly = false; static XML: LazyLock<Regex> = re!("<[^>]*>"); phan = loai_phan(&XML.replace_all(xml, "")).or(phan); o.push(Muc::Khac(k)); continue; } } else { khung = false }
            match o.last_mut() { Some(Muc::Cau(c)) => c.than.push(k), Some(Muc::LyThuyet(v)) if ly => v.push(k), _ => o.push(Muc::Khac(k)) } continue
        };
        if trong(&t) {
            // dong trong, ngat trang trong phan da dung form: giu
            if goc.is_some() && !khung { let k = Khoi::Doan { t, giua, loai: None, so: None, hong: None, goc }; match o.last_mut() { Some(Muc::Cau(c)) => c.than.push(k), Some(Muc::LyThuyet(_)) | None => {} _ => o.push(Muc::Khac(k)) } }
            continue;
        }
        if khung { if chi_hinh(&t) || tl_trong(&t) { bo += dem_chu(&t); bo_vat += t.iter().filter(|x| x.vat.is_some()).count(); continue; } khung = false }
        // nhan Enter sau mot cau thi Word tu them "Câu 6." vao dong ke: dong trong hoac dong phuong an thi khong phai cau moi
        if so.as_ref().is_some_and(|x| x.trim().to_lowercase().starts_with("câu")) && matches!(o.last(), Some(Muc::Cau(_))) {
            static AUTO: LazyLock<Regex> = re!(r"(?i)^\s*câu\s*\d+\s*[.:)]*\s*"); static PA: LazyLock<Regex> = re!(r"^\s*(?:([A-D])\s*[.)]|([a-h])\s*\))"); let nhan = |s: &str| PA.captures(s).map(|m| m[0].trim_start().chars().next().unwrap());
            let s = chu(&t); let r = tu(&t, &s, AUTO.find(&s).map_or(0, |m| m.end())); let ke = match ds.peek() { Some(Khoi::Doan { t, so, .. }) => Some((so.is_some(), chu(t))), _ => None };
            if trong(&r) { if !ke.is_some_and(|(so, t)| !so && !t.trim().is_empty()) { bo += dem_chu(&t); continue; } }
            else if let Some(n) = nhan(&chu(&r)) {
                let Some(Muc::Cau(c)) = o.last() else { unreachable!() }; let co: Vec<char> = c.than.iter().filter_map(|k| if let Khoi::Doan { t, .. } = k { nhan(&chu(t)) } else { None }).collect();
                let tiep = if n == 'a' { !co.contains(&'a') && ke.is_some_and(|(_, t)| nhan(&t[AUTO.find(&t).map_or(0, |m| m.end())..]) == Some('b')) } else { n == 'A' && !co.contains(&'A') || co.last().is_some_and(|&x| x as u32 + 1 == n as u32) };
                if tiep { bo += dem_chu(&t) - dem_chu(&r); t = r; so = None }
            }
        }
        let s = chu(&t);
        if let Some(m) = MUC_THE.captures(&s) {
            let r = tu(&t, &s, m[0].len()); bo += dem_chu(&t) - dem_chu(&r); let rs = chu(&r); ly = false;
            match m[1].to_uppercase().as_str() {
                "CHƯƠNG" | "CHUONG" => { let (a, b) = rs.split_once(['|', ':']).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).or_else(|| CHUONG.captures(&rs).map(|m| (m[1].to_string(), m[2].to_string()))).unwrap_or((String::new(), rs.trim().into())); let a = if !a.is_empty() && a.chars().all(|c| "IVXivx0123456789".contains(c)) { format!("CHƯƠNG {a}") } else { a }; o.push(Muc::Chuong(a, b)); co_chuong = true }
                "BÀI" | "BAI" => { let (n, r) = match BAI.captures(&rs) { Some(m) => { let x = tu(&r, &rs, m[0].len()); bo += dem_chu(&r) - dem_chu(&x); (m[1].to_string(), x) } None => (String::new(), r) }; o.push(Muc::Bai(n, r)); co_bai = true }
                "LT" | "LÝ THUYẾT" => { ly = true; o.push(Muc::LyThuyet(vec![Khoi::Doan { t: r, giua: false, loai: None, so: None, hong: None, goc: None }])) }
                _ => { phan = loai_phan(&rs).or(phan); o.push(Muc::Dang(r)) } }
            continue;
        }
        // cau moi
        let m = CAU.captures(&s).unwrap(); let the = THE.captures(&s).and_then(|x| Loai::doc(&x[1]));
        let la_cau = // "Bài 1: ..." dau file la ten bai, khong phai cau
            m.get(1).is_some_and(|x| x.as_str().to_lowercase() != "bài" || the.is_some() || loai.is_some() || co_cau || co_bai) && m.get(1).is_some_and(|_| !m[3].is_empty() || the.is_some() || s[m[0].len()..].starts_with(['(', '[']) || s[m[0].len()..].trim().is_empty());
        if la_cau || the.is_some() || loai.is_some() {
            let n = m.get(2).and_then(|x| x.as_str().parse::<u32>().ok()); let mut r = tu(&t, &s, m[0].len()); let mut rs = chu(&r);
            let mut go_lai = false;
            // go "Câu 5:" vao dong Word da tu danh so: bo not nhan go tay
            if so.is_some() { static LAI: LazyLock<Regex> = re!(r"(?i)^câu\s*\d+\s*[.:)]+\s*"); if let Some(x) = LAI.find(&rs) { go_lai = true; r = tu(&r, &rs, x.end()); rs = chu(&r) } }
            let r = match THE.find(&rs) { Some(x) => { let (a, b) = (vt(&rs, x.start()), vt(&rs, x.end())); [cat_trang(&r[..a]).to_vec(), if a > 0 && !trong(&r[..a]) { vec![Tok { c: ' ', st: r[0].st.clone(), vat: None }] } else { vec![] }, cat_trang(&r[b..]).to_vec()].concat() } None => r };
            bo += dem_chu(&t) - dem_chu(&r); let mut than = vec![]; let co_de = !trong(&r); if co_de { than.push(Khoi::Doan { t: r, giua: false, loai: None, so: None, hong: None, goc: None }) }
            o.push(Muc::Cau(Cau { loai: the.or(loai), hong, goc: if the.is_none() && !go_lai && hong.is_some() { goc } else { None }, phan, dau_lai: n == Some(1) && co_cau, co_de, than })); co_cau = true; ly = false; continue;
        }
        let dai = s.trim().chars().count();
        if goc.is_none() && !co_cau && !co_chuong && dai <= 80 && !t.iter().any(|x| x.vat.is_some()) { if let Some(m) = CHUONG.captures(&s) { o.push(Muc::Chuong(m[1].into(), m[2].into())); co_chuong = true; continue; } }
        if goc.is_none() && !co_cau && !co_bai && dai <= 100 { if let Some(m) = BAI.captures(&s) { let r = tu(&t, &s, m[0].len()); bo += dem_chu(&t) - dem_chu(&r); o.push(Muc::Bai(m[1].into(), r)); co_bai = true; ly = false; continue; } }
        if DANG.is_match(&s) { ly = false; if let Some(x) = loai_phan(&s) { phan = Some(x) } else if s.trim_start().to_lowercase().starts_with("phần") { phan = None } if goc.is_some() { o.push(Muc::Khac(Khoi::Doan { t, giua, loai: None, so: None, hong: None, goc })) } else if dai <= 70 { o.push(Muc::Dang(cat_trang(&t).to_vec())) } else { o.push(Muc::Khac(Khoi::Doan { t: dam(&t, 0, t.len(), false), giua, loai: None, so: None, hong: None, goc: None })) } continue; }
        if matches!(o.last(), Some(Muc::Cau(_))) && tl_trong(&t) {
            bo += dem_chu(&t); bo_vat += t.iter().filter(|x| x.vat.is_some()).count(); if let Some(Muc::Cau(c)) = o.last_mut() { c.than.push(Khoi::Nguyen { xml: KHUNG_TL.into(), tra_loi: true }) } continue;
        }
        let k = Khoi::Doan { t, giua, loai: None, so, hong: None, goc };
        if HET.is_match(&s) { o.push(Muc::Khac(k)); continue; }
        match o.last_mut() { Some(Muc::Cau(c)) => c.than.push(k), Some(Muc::LyThuyet(v)) if ly => v.push(k), _ => o.push(Muc::Khac(k)) }
    }
    (o, bo, bo_vat)
}
fn dem_khoi(v: &[Khoi]) -> (usize, usize) { v.iter().fold((0, 0), |a, k| if let Khoi::Doan { t, .. } = k { (a.0 + dem_chu(t), a.1 + t.iter().filter(|x| x.vat.is_some()).count()) } else { a }) }
fn dem_muc(m: &Muc) -> (usize, usize) {
    let d = |t: &Day| (dem_chu(t), t.iter().filter(|x| x.vat.is_some()).count());
    match m { Muc::Cau(c) => dem_khoi(&c.than), Muc::Chuong(a, b) => (a.chars().chain(b.chars()).filter(|c| c.is_alphanumeric()).count(), 0), Muc::Bai(_, t) | Muc::Dang(t) => d(t), Muc::LyThuyet(v) => dem_khoi(v), Muc::Khac(k) => dem_khoi(std::slice::from_ref(k)) }
}
fn dam(t: &[Tok], a: usize, b: usize, gach: bool) -> Day { t.iter().enumerate().map(|(i, x)| if i >= a && i < b && x.vat.is_none() { Tok { st: Rc::new(St { b: true, u: gach || x.st.u, ..(*x.st).clone() }), ..x.clone() } } else { x.clone() }).collect() }

// ---------------------------------------------------------------- tim phuong an A. B. C. D. va y a) b) c) d)
type Cho = (usize, usize);
/// muc 0: nhan dau dong; 1: sau Tab hay hai dau cach; 2: sau mot dau cach
fn la_nhan(t: &[Tok], j: usize, c: char, muc: u8) -> bool {
    if t[j].vat.is_some() || t[j].c != c { return false; } let Some(n) = t.get(j + 1) else { return false }; let dau = trong(&t[..j]);
    if n.vat.is_some() || !(n.c == ')' || (n.c == '.' && (c.is_uppercase() || dau)) || (n.c == ':' && dau)) { return false; }
    dau || (muc >= 1 && (t[j - 1].c == '\t' || (j > 1 && t[j - 1].c.is_whitespace() && t[j - 2].c.is_whitespace()))) || (muc >= 2 && t[j - 1].c.is_whitespace())
}
fn tim(ds: &[Khoi], nhan: &[char], muc: u8, cuoi: bool, it_nhat: usize) -> Option<Vec<Cho>> {
    let mut vt: Vec<(Cho, char)> = vec![]; for (k, x) in ds.iter().enumerate() { if let Khoi::Doan { t, .. } = x { for j in 0..t.len() { if nhan.contains(&t[j].c) && la_nhan(t, j, t[j].c, muc) { vt.push(((k, j), t[j].c)) } } } }
    let dau: Vec<usize> = (0..vt.len()).filter(|&i| vt[i].1 == nhan[0]).collect(); let thu: Box<dyn Iterator<Item = usize>> = if cuoi { Box::new(dau.into_iter().rev()) } else { Box::new(dau.into_iter()) };
    for d in thu { let mut o = vec![vt[d].0]; let mut i = d + 1; for &c in &nhan[1..] { match (i..vt.len()).find(|&x| vt[x].1 == c) { Some(x) => { o.push(vt[x].0); i = x + 1 } None => break } } if o.len() >= it_nhat { return Some(o); } }
    None
}
struct Y { nhan: char, t: Day, phu: Vec<Khoi>, dung: bool }
/// Tach than cau thanh (de, cac y, phan con lai)
fn tach(ds: Vec<Khoi>, cho: &[Cho]) -> (Vec<Khoi>, Vec<Y>, Vec<Khoi>) {
    let lay = |k: usize, a: usize, b: usize| -> Option<Khoi> { let Khoi::Doan { t, giua, .. } = &ds[k] else { return Some(ds[k].clone()) }; let x = cat_trang(&t[a.min(t.len())..b.min(t.len())]); (!x.is_empty()).then(|| Khoi::Doan { t: x.to_vec(), giua: *giua, loai: None, so: None, hong: None, goc: None }) };
    let het = usize::MAX; let (k0, j0) = cho[0]; let mut de: Vec<Khoi> = (0..k0).filter_map(|k| lay(k, 0, het)).collect(); de.extend(lay(k0, 0, j0));
    let mut y = vec![];
    for (n, &(k, j)) in cho.iter().enumerate() {
        let Khoi::Doan { t, .. } = &ds[k] else { continue }; let mut v: Vec<Khoi> = vec![];
        match cho.get(n + 1) { Some(&(k2, j2)) if k2 == k => v.extend(lay(k, j + 2, j2)), Some(&(k2, j2)) => { v.extend(lay(k, j + 2, het)); for x in k + 1..k2 { v.extend(lay(x, 0, het)) } v.extend(lay(k2, 0, j2)) } None => v.extend(lay(k, j + 2, het)) }
        let dau = t[j].st.dau || t[j].st.u; let mut it = v.into_iter(); let mut phu = vec![]; let mut d = vec![];
        if let Some(x) = it.next() { match x { Khoi::Doan { t, .. } => d = t, x => phu.push(x) } } phu.extend(it);
        let to = dem_chu(&d) > 0 && d.iter().filter(|x| x.c.is_alphanumeric()).all(|x| x.st.dau); y.push(Y { nhan: t[j].c, dung: dau || to, t: d, phu });
    }
    let kc = cho[cho.len() - 1].0; let sau = ds[kc + 1..].to_vec(); (de, y, sau)
}
fn hoa_dau(t: &mut Day) {
    let s: String = t.iter().take_while(|x| x.vat.is_none() && x.c.is_alphabetic()).map(|x| x.c).collect();
    if s.chars().count() > 1 && s.chars().next().is_some_and(|c| c.is_lowercase()) && !["sin", "cos", "tan", "cot", "log", "ln", "lim", "max", "min", "cm", "km", "kg", "mm", "dm"].contains(&s.as_str()) { let mut u = t[0].c.to_uppercase(); if let (Some(c), None) = (u.next(), u.next()) { t[0].c = c } }
}

// ---------------------------------------------------------------- viet ra theo form
struct Viet { do_: Thuoc, m: Vec<String>, sect: String, o: String, chu: usize, vat: usize, dau: usize, so: usize, /// numId dang dung cho "Câu n."
    dau_so: usize, num: String, bao: Bao }
#[derive(Clone, Copy, Default)]
struct Pp { hong: bool, gian: u32, truoc: u32, trai: u32, kieu: bool, so: usize, giu: bool, giua: bool, tabs: &'static str, treo: bool, /// cau, doan da dung form: chep nguyen
    nguyen: bool }
impl Pp {
    fn xml(&self) -> String {
        let mut s = String::from("<w:pPr>"); if self.kieu { s += r#"<w:pStyle w:val="oancuaDanhsach"/>"# } if self.giu { s += "<w:keepNext/>" } s += "<w:keepLines/>";
        if self.so > 0 { s += &format!(r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="{}"/></w:numPr>"#, self.so) }
        if self.hong { s += r#"<w:shd w:val="clear" w:color="auto" w:fill="FEECFA"/>"# } if !self.tabs.is_empty() { s += &format!("<w:tabs>{}</w:tabs>", self.tabs) }
        s += &format!(r#"<w:spacing w:before="{}" w:after="0" w:line="{}" w:lineRule="auto"/>"#, self.truoc, self.gian);
        if self.so == 0 && !self.giua { s += &format!(r#"<w:ind w:left="{}"{}/>"#, self.trai, if self.treo { format!(r#" w:hanging="{}""#, self.trai) } else { String::new() }) } else if self.giua { s += r#"<w:ind w:left="0" w:firstLine="0"/>"# }
        s + &format!(r#"<w:jc w:val="{}"/><w:rPr>{PAL}</w:rPr></w:pPr>"#, if self.giua { "center" } else { "both" })
    }
}
const T992: &str = r#"<w:tab w:val="left" w:pos="992"/>"#;
const T_CHAM: &str = r#"<w:tab w:val="left" w:pos="992"/><w:tab w:val="left" w:leader="dot" w:pos="11022"/>"#;
const T4: &str = r#"<w:tab w:val="left" w:pos="3402"/><w:tab w:val="left" w:pos="5669"/><w:tab w:val="left" w:pos="7937"/>"#;
const T2: &str = r#"<w:tab w:val="left" w:pos="5670"/>"#;
const TAB: &str = "<w:r><w:tab/></w:r>";
fn nhan_xml(n: char, sau: &str, dung: bool) -> String { let r = |t: &str, u: bool| format!(r#"<w:r><w:rPr>{PAL}<w:b/><w:bCs/><w:color w:val="0000FF"/>{}</w:rPr><w:t xml:space="preserve">{t}</w:t></w:r>"#, if u { r#"<w:u w:val="single"/>"# } else { "" }); if dung { r(&n.to_string(), true) + &r(sau, false) } else { r(&format!("{n}{sau}"), false) } }

impl Viet {
    /// rpr: None la chu thuong Palatino 12; Some la kieu chu cua tieu de
    fn chay(&mut self, t: &[Tok], rpr: Option<&str>) -> String {
        let mut o = String::new(); let mut i = 0; self.chu += dem_chu(t);
        while i < t.len() {
            if let Some(v) = &t[i].vat { o += &v.xml; self.vat += 1; i += 1; continue; }
            if t[i].c == '\t' { o += TAB; i += 1; continue; }
            let mut j = i; while j < t.len() && t[j].vat.is_none() && t[j].c != '\t' && (rpr.is_some() || t[j].st == t[i].st) { j += 1 }
            let s = &t[i].st; let p = rpr.map_or_else(|| format!("<w:rPr>{}{}{}{}{}{}{}</w:rPr>", if s.font.is_empty() { PAL.into() } else { format!(r#"<w:rFonts w:ascii="{0}" w:hAnsi="{0}"/>"#, thoat(&s.font)) }, if s.b || s.nguon { "<w:b/><w:bCs/>" } else { "" }, if s.i { "<w:i/><w:iCs/>" } else { "" }, if s.gach { "<w:strike/>" } else { "" }, if s.an { "<w:vanish/>" } else if s.nguon { XANH } else { "" }, if s.u { r#"<w:u w:val="single"/>"# } else { "" }, ["", r#"<w:vertAlign w:val="superscript"/>"#, r#"<w:vertAlign w:val="subscript"/>"#][s.dung as usize]), |x| x.into());
            o += &format!(r#"<w:r>{p}<w:t xml:space="preserve">{}</w:t></w:r>"#, thoat(&chu(&t[i..j]))); i = j;
        }
        o
    }
    fn p(&mut self, pp: Pp, trong: &str) { self.o += &format!("<w:p>{}{trong}</w:p>", pp.xml()) }
    fn danh_dau(&mut self, ten: &str) -> String { self.dau += 1; format!(r#"<w:bookmarkStart w:id="{0}" w:name="_TDE_{ten}"/><w:bookmarkEnd w:id="{0}"/>"#, 90000 + self.dau) }
    fn khoi(&mut self, k: &Khoi, pp: Pp) {
        match k {
            Khoi::Doan { t, goc: Some(x), .. } if pp.nguyen => { self.chu += dem_chu(t); self.vat += t.iter().filter(|x| x.vat.is_some()).count(); self.o += x }
            Khoi::Nguyen { xml, .. } if xml == KHUNG_TL => { let x = self.m[6].clone(); self.o += &x }
            Khoi::Bang(x) | Khoi::Nguyen { xml: x, .. } => { self.o += x }
            Khoi::Doan { t, giua, .. } => { let hinh = chi_hinh(t) && !t.iter().any(|x| x.vat.as_ref().is_some_and(|v| v.noi)); let r = self.chay(cat_trang(t), None); if hinh || *giua { self.p(Pp { giua: true, gian: 276, giu: pp.giu, truoc: 60, ..Pp::default() }, &r) } else if pp.treo { self.p(pp, &(TAB.to_string() + &r)) } else { self.p(pp, &r) } }
        }
    }
    fn cau(&mut self, c: Cau) {
        self.so += 1; let n = self.so; let mut than = c.than;
        // cau da dung form tu truoc va khong co phuong an go tran: de yen, chi danh so lai
        let nguyen = c.goc.clone().filter(|_| than.iter().skip(1).all(|k| if let Khoi::Doan { t, goc, .. } = k { goc.is_some() && { let mut i = t.iter().skip_while(|x| x.vat.is_none() && x.c.is_whitespace()); !matches!((i.next(), i.next()), (Some(a), Some(b)) if !a.st.b && a.vat.is_none() && matches!(a.c, 'A'..='D' | 'a'..='h') && matches!(b.c, '.' | ')')) } } else { true })); let g = than.iter().position(|k| matches!(k, Khoi::Doan { t, .. } if GIAI.is_match(&chu(t)))); let giai = g.map_or(vec![], |g| than.split_off(g));
        let hoa = ['A', 'B', 'C', 'D']; let thg = ['a', 'b', 'c', 'd']; let ds4 = |v: &[Khoi]| (0..3).find_map(|m| tim(v, &thg, m, false, 4)); let tn4 = |v: &[Khoi]| (0..3).find_map(|m| tim(v, &hoa, m, true, 4));
        let co_tl = than.iter().any(|k| match k { Khoi::Nguyen { tra_loi: true, xml } => xml == KHUNG_TL || xml.contains("<w:numPr>"), Khoi::Doan { t, .. } => TRA_LOI.is_match(&chu(t)), _ => false });
        let loai = c.loai.unwrap_or_else(|| {
            if let Some(h) = c.hong { return if tn4(&than).is_some() { Loai::Tn } else if !h { Loai::Tln } else if ds4(&than).is_some() && tim(&than, &['e'], 0, false, 1).is_none() { Loai::Ds } else { Loai::Tl }; }
            if tn4(&than).is_some() { if c.phan != Some(Loai::Tn) { self.bao.doan += 1 } return Loai::Tn; } if let Some(x @ (Loai::Tln | Loai::Tl)) = c.phan { return x; }
            let bon = tim(&than, &thg, 0, false, 4).is_some_and(|x| x.len() == 4) && tim(&than, &['e'], 0, false, 1).is_none(); if bon && c.phan == Some(Loai::Ds) { return Loai::Ds; }
            self.bao.doan += 1; if co_tl { Loai::Tln } else if bon { Loai::Ds } else { Loai::Tl } });
        self.bao.dem[loai as usize] += 1;
        if c.dau_lai { let id = 900 + n; self.num += &format!(r#"<w:num w:numId="{id}"><w:abstractNumId w:val="@A@"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num>"#); self.dau_so = id } let so = self.dau_so;
        if let Some(g) = nguyen {
            than.extend(giai); let x = g.replace("@SO@", &so.to_string()); let d = self.danh_dau(&format!("{}_{n}", loai.ma())); let mut k0 = 0; if let Some(Khoi::Doan { t, .. }) = than.first().filter(|_| c.co_de) { self.chu += dem_chu(t); self.vat += t.iter().filter(|x| x.vat.is_some()).count(); k0 = 1 }
            self.o += &x.replacen("</w:pPr>", &format!("</w:pPr>{d}"), 1); for k in &than[k0..] { self.khoi(k, Pp { gian: 276, trai: 992, nguyen: true, ..Pp::default() }) } return;
        }
        let cho = match loai { Loai::Tn => tn4(&than), Loai::Ds => ds4(&than), Loai::Tl => tim(&than, &['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'], 1, false, 2), Loai::Tln => None };
        let the = c.loai.map_or(String::new(), |x| format!(" {}", x.the()));
        if cho.is_none() { match loai { Loai::Tn => self.bao.canh.push(format!("Câu {n}{the}: không tìm đủ bốn phương án A. B. C. D.")), Loai::Ds => self.bao.canh.push(format!("Câu {n}{the}: không tìm đủ bốn ý a) b) c) d)")), _ => {} } }
        let (de, mut y, sau) = match cho { Some(x) => tach(than, &x), None => (than, vec![], vec![]) };
        for x in &mut y { hoa_dau(&mut x.t) }
        // tat ca y deu danh dau thi khong phai danh dau dap an
        if y.iter().all(|x| x.dung) { for x in &mut y { x.dung = false } }

        // de
        let hong = matches!(loai, Loai::Ds | Loai::Tl); let gian = if loai == Loai::Tln { 360 } else { 276 }; let con_sau = !y.is_empty() || !sau.is_empty();
        let (dau, them): (Day, &[Khoi]) = match de.first() { Some(Khoi::Doan { t, .. }) if !chi_hinh(t) => (to_nguon(goi_y(cat_trang(t))), &de[1..]), _ => (vec![], &de[..]) };
        let mot_dong = loai == Loai::Tn && !dau.is_empty() && them.is_empty() && !chu(&dau).trim_end().ends_with('?') && self.do_.day(&dau) < 460.0 && !dau.iter().any(|x| x.vat.as_ref().is_some_and(|v| v.hinh));
        let mut r = self.danh_dau(&format!("{}_{n}", loai.ma())) + &self.chay(&dau, None); if mot_dong { r += r#"<w:r><w:rPr><w:color w:val="ADADAD" w:themeColor="background2" w:themeShade="BF"/></w:rPr><w:tab/></w:r>"# }
        self.p(Pp { hong, gian, truoc: if loai == Loai::Tln { 120 } else { 0 }, kieu: true, so, giu: con_sau || !them.is_empty(), tabs: if mot_dong { T_CHAM } else { T992 }, ..Pp::default() }, &r);
        for (i, k) in them.iter().enumerate() { let k = if let Khoi::Doan { t, giua, .. } = k { &Khoi::Doan { t: goi_y(cat_trang(t)), giua: *giua, loai: None, so: None, hong: None, goc: None } } else { k }; self.khoi(k, Pp { hong, gian, trai: 992, treo: true, giu: con_sau || i + 1 < them.len(), tabs: T992, ..Pp::default() }) }

        // phuong an, cac y
        let phu = y.iter().any(|x| !x.phu.is_empty()); let sau_con = !sau.is_empty(); let rong: Vec<f64> = y.iter().map(|x| self.do_.day(&x.t) + self.do_.chu(&format!("{}. ", x.nhan), true) * 12.0 + 5.0).collect();
        let nhom = match loai {
            Loai::Tn if y.len() == 4 => { let noi = de.iter().any(|k| matches!(k, Khoi::Doan { t, .. } if t.iter().any(|x| x.vat.as_ref().is_some_and(|v| v.noi)))); if phu || noi { 1 } else if rong[0] < 120.5 && rong[1] < 113.3 && rong[2] < 113.4 && rong[3] < 154.0 { 4 } else if rong[0].max(rong[2]) < 233.9 && rong[1].max(rong[3]) < 267.0 { 2 } else { 1 } }
            Loai::Tl => if !phu && y.iter().zip(&rong).enumerate().all(|(i, (_, &w))| w < if i % 2 == 0 { 233.8 } else { 267.0 }) { 2 } else { 1 }, _ => 1 };
        let so_y = y.len();
        for (d, v) in y.chunks(nhom).enumerate() {
            let cuoi = (d + 1) * nhom >= so_y; let mut r = String::new();
            for (i, x) in v.iter().enumerate() { if i > 0 { r += TAB } self.chu += 1; r += &nhan_xml(x.nhan, if loai == Loai::Tn { ". " } else { ") " }, x.dung); r += &self.chay(&x.t, None) }
            let co_phu = v.iter().any(|x| !x.phu.is_empty());
            self.p(Pp { gian: 360, truoc: if loai == Loai::Ds && d == 0 { 240 } else { 0 }, trai: if loai == Loai::Tl { 993 } else { 992 }, kieu: loai == Loai::Tn, giu: !cuoi || sau_con || co_phu, tabs: match nhom { 4 => T4, 2 => T2, _ => "" }, ..Pp::default() }, &r);
            for x in v { for k in &x.phu { self.khoi(k, Pp { gian: 360, trai: 992, giu: !cuoi || sau_con, ..Pp::default() }) } }
        }
        for (i, k) in sau.iter().enumerate() { self.khoi(k, Pp { gian: 276, trai: 992, giu: i + 1 < sau.len(), ..Pp::default() }) }
        for (i, k) in giai.iter().enumerate() { let k = match k { Khoi::Doan { t, giua, .. } if i == 0 => { let s = chu(t); let e = GIAI.find(&s).map_or(0, |m| vt(&s, m.end())); &Khoi::Doan { t: dam(t, 0, e, false), giua: *giua, loai: None, so: None, hong: None, goc: None } } k => k }; self.khoi(k, Pp { gian: 276, trai: 992, ..Pp::default() }) }
    }
    fn tieu_de(&mut self, m: Muc) {
        match m {
            Muc::Chuong(a, b) => { self.chu += [&a, &b].iter().map(|x| x.chars().filter(|c| c.is_alphanumeric()).count()).sum::<usize>(); let x = banner(&self.m[0], &a.to_uppercase(), &b.to_uppercase()); self.o += &x }
            Muc::Bai(n, t) => {
                let x = self.m[1].clone(); let c = Cay::doc(&x).unwrap(); let r: Vec<&str> = c.n[1].con.iter().filter(|&&i| c.ten(i) == "w:r").map(|&i| c.tho(c.con(i, "w:rPr").unwrap())).collect(); let q = c.tho(c.con(1, "w:pPr").unwrap());
                let s = self.chay(cat_trang(&t), Some(r[1])); let so = if n.is_empty() { String::new() } else { format!(r#"<w:r>{}<w:t xml:space="preserve">§{n}: </w:t></w:r>"#, r[0]) }; self.o += &format!("<w:p>{q}{so}{s}</w:p>{}", self.m[2]);
            }
            Muc::Dang(t) => { let x = self.m[3].clone(); let c = Cay::doc(&x).unwrap(); let q = c.tho(c.con(1, "w:pPr").unwrap()).replacen("<w:spacing ", "<w:keepNext/><w:spacing ", 1); let r = c.tho(c.con(c.con(1, "w:r").unwrap(), "w:rPr").unwrap()); let s = self.chay(cat_trang(&t), Some(r)); self.o += &format!("<w:p>{q}{s}</w:p>") }
            Muc::LyThuyet(v) => {
                let x = self.m[4].clone(); let c = Cay::doc(&x).unwrap(); let p = c.chau(1).into_iter().find(|&i| c.ten(i) == "w:p").unwrap(); let con = c.n[p].con.clone();
                // doan mau: but, tieu de gach chan, dau hai cham, cac Tab cham
                let run: Vec<usize> = con.iter().copied().filter(|&i| c.ten(i) == "w:r").collect(); let co_chu = |i: usize| c.con(i, "w:t").map(|t| giai(&c.s[c.n[t].mo_het..c.n[t].dong])).unwrap_or_default();
                let td = run.iter().copied().find(|&i| co_chu(i).chars().any(char::is_alphabetic)).unwrap(); let cuoi_td = run.iter().copied().rfind(|&i| co_chu(i).chars().any(char::is_alphabetic)).unwrap();
                let Some(Khoi::Doan { t, .. }) = v.first() else { return }; let mut t = cat_trang(t).to_vec(); while t.last().is_some_and(|x| x.c == ':') { t.pop(); } for x in &mut t { let mut u = x.c.to_uppercase(); if let (Some(c), None) = (u.next(), u.next()) { x.c = c } }
                let s = self.chay(&t, Some(c.tho(c.con(td, "w:rPr").unwrap()))); let mut d = format!("{}{s}", &x[c.n[p].dau..c.n[td].dau]);
                for &i in run.iter().filter(|&&i| i > cuoi_td) { if v.len() == 1 || c.con(i, "w:tab").is_none() { d += c.tho(i) } } d += "</w:p>";
                self.o += &x[..c.n[p].dau]; self.o += &d; for k in &v[1..] { self.khoi(k, Pp { gian: 276, trai: 142, ..Pp::default() }) } if matches!(v.last(), Some(Khoi::Bang(_) | Khoi::Nguyen { .. })) { self.o += "<w:p/>" } self.o += &x[c.n[p].cuoi..];
            }
            Muc::Khac(k) => self.khoi(&k, Pp { gian: 276, nguyen: true, ..Pp::default() }),
            Muc::Cau(c) => self.cau(c),
        }
    }
    /// Cuoi file: cac khung de giao vien copy vao cau can
    fn khung(&mut self) {
        let rp = format!(r#"<w:rPr>{PAL}<w:b/><w:bCs/><w:color w:val="EE0000"/></w:rPr>"#);
        self.o += &format!(r#"<w:p><w:pPr><w:keepNext/><w:pageBreakBefore/><w:spacing w:before="120" w:after="120"/><w:jc w:val="center"/></w:pPr><w:r>{rp}<w:t>KHUNG ĐỂ COPY (chép vào câu cần dùng, xoá trang này trước khi in)</w:t></w:r></w:p>"#); let x = format!("{}{}{}", self.m[6], self.m[5], self.m[7]); self.o += &x;
    }
}
const XANH: &str = r#"<w:color w:val="00B050"/>"#;
fn to_nguon(mut t: Day) -> Day { let s = chu(&t); if let Some((a, b)) = crate::nguon::tim(&s) { for x in &mut t[vt(&s, a)..vt(&s, b)] { x.st = Rc::new(St { nguon: true, ..(*x.st).clone() }) } } t }
/// "Gợi ý:" trong de: dam, gach chan nhu mau
fn goi_y(t: &[Tok]) -> Day { static RE: LazyLock<Regex> = re!(r"Gợi ý\s*:"); let s = chu(t); match RE.find(&s) { Some(m) => { let (a, b) = (vt(&s, m.start()), vt(&s, m.end())); dam(&dam(t, a, a + 5, true), a, b, false) } None => t.to_vec() } }

/// Dat ten chuong vao banner, chu dai thi thu nho cho vua khung
fn banner(x: &str, a: &str, b: &str) -> String {
    let d = Thuoc::moi("Segoe UI Black"); // mau "CHƯƠNG V" co 30 vua kin khung: ten dai hon thi nho lai theo ti le
    let co = |s: &str, rong: f64, goc: f64| ((rong / d.chu(s, false).max(0.01)).min(goc).max(12.0) * 2.0).floor() as u32; let khung = d.chu("CHƯƠNG V", false) * 30.0;
    static HOP: LazyLock<Regex> = re!(r"(?s)<w:txbxContent>.*?</w:txbxContent>"); static CO: LazyLock<Regex> = re!(r#"<w:(sz|szCs) w:val="\d+"/>"#); static CHU: LazyLock<Regex> = re!(r"<w:t(?: [^>]*)?>[^<]*</w:t>"); static GIAN: LazyLock<Regex> = re!(r"<w:spacing [^>]*/>");
    let x = HOP.replace_all(x, |m: &regex::Captures| {
        let la_ten = m[0].contains("GIỚI HẠN"); let (s, c) = if la_ten { (b, co(b, 245.0, 36.0)) } else { (a, co(a, khung, 30.0)) };
        let y = CO.replace_all(&m[0], |k: &regex::Captures| format!(r#"<w:{} w:val="{c}"/>"#, &k[1])); let y = CHU.replace_all(&y, regex::NoExpand(&format!(r#"<w:t xml:space="preserve">{}</w:t>"#, thoat(s)))).into_owned();
        let g = r#"<w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/>"#; if GIAN.is_match(&y) { GIAN.replace(&y, regex::NoExpand(g)).into_owned() } else { y.replacen("<w:pPr>", &format!("<w:pPr>{g}"), 1) }
    }).into_owned();
    x.replace(r#"anchor="t" anchorCtr="0""#, r#"anchor="ctr" anchorCtr="0""#).replace("v-text-anchor:top", "v-text-anchor:middle")
}

/// goc: noi dung file .docx (cong thuc nen doi sang MathType truoc, de biet be rong that)
pub fn dung(goc: &[u8]) -> R<(Vec<u8>, Bao)> {
    let mut n = Nhap::moi(goc)?; let xml = lay_chu(&mut n.z, "word/document.xml").ok_or_else(|| Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính"))?; let c = Cay::doc(&xml)?;
    let mut f = goi::mo(FORM)?; let fx = lay_chu(&mut f, "word/document.xml").unwrap(); let fc = Cay::doc(&fx)?; let than = |c: &Cay| (1..c.n.len()).find(|&i| c.ten(i) == "w:body");
    let fb = than(&fc).unwrap(); let fcon = &fc.n[fb].con; let kieu = doc_kieu(&lay_chu(&mut n.z, "word/styles.xml").unwrap_or_default()); let so = So::doc(&lay_chu(&mut n.z, "word/numbering.xml").unwrap_or_default());
    let form = doc_kieu(&lay_chu(&mut f, "word/styles.xml").unwrap()).ten.into_iter().map(|(a, b)| (b, a)).collect();
    // file da qua Format hay soan san tren file mau: cac khoi dung form duoc giu nguyen
    let la_form = xml.contains(r#"w:name="_TDE_"#) || (["bài", "dạng"].iter().all(|x| kieu.ten.values().any(|t| t == x)) && xml.contains(r#"w:fill="FEECFA""#) && so.cap.values().any(|x| x.1 == "Câu %1."));
    let mut d = Doc { c: &c, n, kieu, so, la_form, form, mat: 0, truong: 0, bang_cau: 0, thuong: Rc::new(St::default()) }; let mut ds = vec![]; d.khoi(than(&c).ok_or_else(|| Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính"))?, &mut ds)?;
    let tong = dem_khoi(&ds); let (muc, bo, bo_vat) = chia(ds);
    if !muc.iter().any(|m| matches!(m, Muc::Cau(_))) { return Err("không thấy câu nào. Mỗi câu phải bắt đầu bằng \"Câu 1:\" hoặc có thẻ [TN], [DS], [TLN], [TL]".into()); }
    let mut v = Viet { do_: Thuoc::moi("Palatino Linotype"), m: fcon[..8].iter().map(|&i| fc.tho(i).to_string()).collect(), sect: fc.tho(fcon[8]).into(), o: String::new(), chu: 0, vat: 0, dau: 0, so: 0, num: String::new(), bao: Bao::default(), dau_so: 16 };
    let can = muc.iter().map(dem_muc).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    for m in muc { v.tieu_de(m) } v.khung();
    if v.chu < can.0 || v.vat != can.1 || can.0 + bo < tong.0 || can.1 + bo_vat != tong.1 { return Err(format!("có chỗ chưa đọc được nên dừng lại để không mất nội dung ({}/{}/{} chữ, {}/{}/{} công thức và hình). Hãy gửi file này để sửa", v.chu, can.0, tong.0 - bo.min(tong.0), v.vat, can.1, tong.1 - bo_vat).into()); }
    if d.mat > 0 { v.bao.canh.push(format!("Có {} chú thích cuối trang không đưa vào form được, hãy chép lại từ bản cũ.", d.mat)) }
    if d.truong > 0 { v.bao.canh.push(format!("Có {} công thức kiểu trường EQ của Word không đưa vào được, hãy gõ lại bằng $...$.", d.truong)) }
    if d.bang_cau > 0 { v.bao.canh.push(format!("Có {} câu nằm trong bảng: bảng được giữ nguyên, câu bên trong chưa format.", d.bang_cau)) }
    let mut n = d.n;

    // ghep vao goi form
    let goc_mo = |c: &Cay, x: &str| { let i = (1..c.n.len()).find(|&i| c.ten(i) == "w:document").unwrap(); x[c.n[i].dau..c.n[i].mo_het].to_string() }; let (mf, mg) = (goc_mo(&fc, &fx), goc_mo(&c, &xml));
    static NS: LazyLock<Regex> = re!(r#"\s(xmlns:([\w.]+)="[^"]*")"#); static IG: LazyLock<Regex> = re!(r#"mc:Ignorable="([^"]*)""#); let co: HashSet<String> = NS.captures_iter(&mf).map(|m| m[2].to_string()).collect(); let them: String = NS.captures_iter(&mg).filter(|m| !co.contains(&m[2])).map(|m| format!(" {}", &m[1])).collect();
    let mut mo = mf.trim_end_matches('>').to_string() + &them + ">"; if let (Some(a), Some(b)) = (IG.captures(&mf), IG.captures(&mg)) { let mut l: Vec<&str> = a[1].split_whitespace().collect(); for x in b[1].split_whitespace() { if !l.contains(&x) { l.push(x) } } mo = mo.replacen(&a[0], &format!(r#"mc:Ignorable="{}""#, l.join(" ")), 1) }
    let ra = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>{mo}<w:body>{}{}</w:body></w:document>"#, v.o, v.sect); Cay::doc(&ra).map_err(|e| Loi::moi(Ma::FileHong, format!("lỗi khi ghép: {e}")))?;
    let mut ct = lay_chu(&mut f, "[Content_Types].xml").unwrap(); let mut chen = String::new(); for (t, k) in &n.chen_kieu { chen += &format!(r#"<Override PartName="/{t}" ContentType="{}"/>"#, thoat(k)) } ct = ct.replacen("</Types>", &format!("{chen}</Types>"), 1);
    if !ct.contains(r#"Extension="rels""#) { return Err("form hỏng".into()); }
    let rel = lay_chu(&mut f, "word/_rels/document.xml.rels").unwrap().replacen("</Relationships>", &format!("{}</Relationships>", n.rel_moi), 1); let mut nu = lay_chu(&mut f, "word/numbering.xml").unwrap();
    if !v.num.is_empty() { let a = So::doc(&nu).num[SO_CAU].0.clone(); nu = nu.replacen("</w:numbering>", &format!("{}</w:numbering>", v.num.replace("@A@", &a)), 1) }
    let mut o = ZipWriter::new(Cursor::new(vec![])); let op = SimpleFileOptions::default(); let e = |e: zip::result::ZipError| e.to_string(); let thay = [("[Content_Types].xml", ct), ("word/document.xml", ra), ("word/_rels/document.xml.rels", rel), ("word/numbering.xml", nu)];
    for i in 0..f.len() { let x = f.by_index_raw(i).map_err(e)?; match thay.iter().find(|t| t.0 == goi::ten(&x)) { Some((t, b)) => { drop(x); o.start_file(*t, op).map_err(e)?; o.write_all(b.as_bytes()).map_err(|e| e.to_string())? } None => o.raw_copy_file(x).map_err(e)? } }
    for (t, b) in std::mem::take(&mut n.moi) { o.start_file(t, op).map_err(e)?; o.write_all(&b).map_err(|e| e.to_string())? }
    Ok((o.finish().map_err(e)?.into_inner(), v.bao))
}

#[cfg(test)]
mod thu {
    use super::*;
    /// File Word nho nhat: moi dong mot doan, dong bat dau bang '<' la XML cho san
    fn goi(dong: &[&str], phan: &[(&str, &[u8])]) -> Vec<u8> {
        let p: String = dong.iter().map(|d| if d.starts_with('<') { d.to_string() } else { format!(r#"<w:p><w:r><w:t xml:space="preserve">{d}</w:t></w:r></w:p>"#) }).collect(); let xml = format!(r#"<w:document xmlns:w="w" xmlns:r="r"><w:body>{p}</w:body></w:document>"#);
        let mut z = ZipWriter::new(Cursor::new(vec![])); let ct = r#"<Types><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/></Types>"#;
        for (t, b) in [("[Content_Types].xml", ct.as_bytes()), ("word/document.xml", xml.as_bytes())].iter().chain(phan) { z.start_file(*t, SimpleFileOptions::default()).unwrap(); z.write_all(b).unwrap() } z.finish().unwrap().into_inner()
    }
    fn phan(b: &[u8], t: &str) -> String { lay_chu(&mut goi::mo(b).unwrap(), t).unwrap() }
    /// Chu cua tung doan, bo khung de copy o cuoi file
    fn chu_ra(b: &[u8]) -> Vec<String> {
        let x = phan(b, "word/document.xml"); let c = Cay::doc(&x).unwrap(); let v: Vec<String> = (1..c.n.len()).filter(|&i| c.ten(i) == "w:p").map(|i| c.chau(i).into_iter().filter_map(|j| match c.ten(j) { "w:t" => Some(giai(&c.s[c.n[j].mo_het..c.n[j].dong])), "w:tab" if c.ten(c.n[j].cha) == "w:r" => Some("\t".into()), _ => None }).collect::<String>()).collect();
        v.into_iter().take_while(|t| !t.starts_with("KHUNG ĐỂ COPY")).filter(|t| !t.trim().is_empty()).collect()
    }
    const BON: [&str; 13] = ["Câu 1: [TN] Số nào chẵn?", "A. một B. hai C. ba D. năm", "Câu 2: [DS] Xét các ý sau", "a) ý thứ nhất", "b) ý thứ hai", "c) ý thứ ba", "d) ý thứ tư", "Câu 3: [TLN] Tính tổng", "Câu 4: [TL] Giải bài toán", "a) phần đầu", "b) phần sau", "Lời giải.", "Ta có điều cần tìm"];
    #[test] fn bon_loai() {
        let (b, bao) = dung(&goi(&BON, &[])).unwrap(); assert_eq!((bao.dem, bao.doan, bao.canh.len()), ([1; 4], 0, 0), "{:?}", bao.canh); let v = chu_ra(&b);
        assert_eq!(v[0].trim_end(), "Số nào chẵn?"); assert_eq!(v[1], "A. Một\tB. Hai\tC. Ba\tD. Năm"); assert!(v.iter().all(|t| !t.contains("Câu ") && !t.contains('[')), "{v:?}"); for t in ["Xét các ý sau", "Tính tổng", "Giải bài toán", "Ta có điều cần tìm"] { assert!(v.iter().any(|x| x == t), "{t} {v:?}") }
        let x = phan(&b, "word/document.xml"); for t in ["_TDE_TN_1", "_TDE_DS_2", "_TDE_TLN_3", "_TDE_TL_4"] { assert!(x.contains(t), "{t}") }
    }
    /// Format lai file da format: khong doi chu, khong doi loai
    #[test] fn lam_hai_lan() { let (a, x) = dung(&goi(&BON, &[])).unwrap(); let (b, y) = dung(&a).unwrap(); assert_eq!(x.dem, y.dem); assert_eq!(chu_ra(&a), chu_ra(&b)); }
    #[test] fn khong_co_cau() { let e = dung(&goi(&["Chỉ có chữ thường"], &[])).unwrap_err(); assert!(e.chu.contains("không thấy câu nào"), "{e}"); assert!(dung(b"khong phai zip").is_err()); }
    #[test] fn thieu_phuong_an_thi_nhac() { let (b, bao) = dung(&goi(&["Câu 1: [TN] Hỏi", "A. một B. hai C. ba"], &[])).unwrap(); assert_eq!(bao.canh.len(), 1); assert!(bao.canh[0].contains("Câu 1 [TN]")); assert!(chu_ra(&b).concat().contains("ba")); }
    #[test] fn tu_doan_loai() {
        let (_, bao) = dung(&goi(&["Câu 1. Hỏi", "A. một B. hai C. ba D. bốn", "Câu 2. Xét", "a) một", "b) hai", "c) ba", "d) bốn", "Câu 3. Chứng minh"], &[])).unwrap(); assert_eq!((bao.dem, bao.doan), ([1, 1, 0, 1], 3));
        // ten phan cho biet loai thi khong phai doan
        let (_, bao) = dung(&goi(&["PHẦN III. Câu trắc nghiệm trả lời ngắn", "Câu 1. Tính"], &[])).unwrap(); assert_eq!((bao.dem, bao.doan), ([0, 0, 1, 0], 0));
    }
    #[test] fn dap_an_to_mau() {
        let r = |t: &str, do_: bool| format!(r#"<w:r>{}<w:t xml:space="preserve">{t}</w:t></w:r>"#, if do_ { r#"<w:rPr><w:color w:val="FF0000"/></w:rPr>"# } else { "" }); let p = |x: String| format!("<w:p>{x}</w:p>"); let gach = |x: &str| x.matches(r#"<w:u w:val="single"/>"#).count();
        let mot = p(r("A. một ", false) + &r("B. hai ", true) + &r("C. ba D. bốn", false)); let het = p(r("A. một B. hai C. ba D. bốn", true)); let ra = |x: &str| { let x = phan(&dung(&goi(&["Câu 1: [TN] Hỏi", x], &[])).unwrap().0, "word/document.xml"); let i = x.find("KHUNG ĐỂ COPY").unwrap(); gach(&x[..i]) };
        assert_eq!((ra(&mot), ra(&het)), (1, 0));        // to ca bon thi khong phai danh dau dap an
    }
    #[test] fn dem_lai_tu_mot() { let (b, _) = dung(&goi(&["Câu 1: [TLN] Tính", "Câu 2: [TLN] Tính", "Câu 1: [TLN] Tính"], &[])).unwrap(); let n = phan(&b, "word/numbering.xml"); assert_eq!(n.matches(r#"<w:num w:numId="903">"#).count(), 1); assert_eq!(phan(&b, "word/document.xml").matches(r#"<w:numId w:val="903"/>"#).count(), 1); }
    #[test] fn dau_muc() { let (b, _) = dung(&goi(&["[CHƯƠNG] II | Giới hạn", "[BÀI] Bài 3. Hàm số", "[LT] Kiến thức", "Nội dung cần nhớ", "[DẠNG] Tính giới hạn", "Câu 1: [TL] Tính"], &[])).unwrap(); let t = chu_ra(&b).join("|"); for x in ["CHƯƠNG II", "GIỚI HẠN", "§3: Hàm số", "KIẾN THỨC", "Nội dung cần nhớ", "Tính giới hạn"] { assert!(t.contains(x), "{x} {t}") } }
    const HINH: &str = r#"<w:p><w:r><w:drawing><wp:inline><wp:extent cx="1270000" cy="1270000"/><a:blip r:embed="rId1"/></wp:inline></w:drawing></w:r></w:p>"#; const LK: &[u8] = br#"<Relationships><Relationship Id="rId1" Type="t/image" Target="media/a.png"/></Relationships>"#;
    #[test] fn hinh_theo_sang_file_moi() {
        let (b, _) = dung(&goi(&["Câu 1: [TL] Xem hình", HINH], &[("word/_rels/document.xml.rels", LK), ("word/media/a.png", b"anh")])).unwrap(); let mut z = goi::mo(&b).unwrap(); let r = ds_rels(&lay_chu(&mut z, "word/_rels/document.xml.rels").unwrap()).unwrap();
        let x = lay_chu(&mut z, "word/document.xml").unwrap(); let id = Regex::new(r#"r:embed="(rIdF\d+)""#).unwrap().captures(&x).unwrap()[1].to_string(); assert_eq!(lay(&mut z, &duong("word/document.xml", &r[&id].dich)).unwrap(), b"anh");
        assert!(dung(&goi(&["Câu 1: [TL] Xem hình", HINH], &[("word/_rels/document.xml.rels", LK)])).unwrap_err().chu.contains("file thiếu"));
    }
    #[test] fn danh_so_cua_word() {
        assert_eq!([(1, "lowerLetter"), (27, "upperLetter"), (4, "upperRoman"), (1994, "lowerRoman"), (7, "decimal")].map(|(n, f)| so_kieu(n, f)), ["a", "AA", "IV", "mcmxciv", "7"]);
        let l = |c: u8, f: &str, t: &str| format!(r#"<w:lvl w:ilvl="{c}"><w:start w:val="1"/><w:numFmt w:val="{f}"/><w:lvlText w:val="{t}"/></w:lvl>"#);
        let mut s = So::doc(&format!(r#"<w:numbering><w:abstractNum w:abstractNumId="0">{}{}</w:abstractNum><w:num w:numId="5"><w:abstractNumId w:val="0"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="3"/></w:lvlOverride></w:num></w:numbering>"#, l(0, "decimal", "Câu %1."), l(1, "lowerLetter", "%1.%2)")));
        assert_eq!([("0"), ("1"), ("1"), ("0"), ("1")].map(|c| s.nhan("5", c).unwrap()), ["Câu 3.", "3.a)", "3.b)", "Câu 4.", "4.a)"]); assert!(s.nhan("6", "0").is_none());
    }
}
