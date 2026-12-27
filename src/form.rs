//! Format: tu file cau tho (Câu 1: [TN] ...) dung ra file dung mot trong ba format chuan cua trung tam (khuon/form*.docx, xem khuon/tao-form.py).
//! Doc tung doan thanh day ky tu + vat the (cong thuc, hinh), nhan cau va phuong an, roi viet lai tung khoi theo mau.
//! Chot an toan: moi chu cai, chu so, cong thuc, hinh cua file goc phai ra du trong file moi, thieu la bao loi va khong ghi.
use crate::{loi::{Loi, Ma}, goi::{self, ds_rels, duong, lay, lay_chu, ten_rels, Rel, Zip}, taicho::w, xml::{ap_dung, giai, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{collections::{HashMap, HashSet}, io::{Cursor, Write}, rc::Rc, sync::LazyLock};
use windows_sys::Win32::{Foundation::SIZE, Graphics::Gdi::*};
use zip::{write::SimpleFileOptions, ZipWriter};

type R<T> = Result<T, Loi>;
macro_rules! re { ($t:expr) => { LazyLock::new(|| Regex::new($t).unwrap()) } }
const FORM: &[u8] = include_bytes!("../khuon/form.docx");
/// Bề rộng dòng chữ (1/20 pt) của ba khuôn: Soạn sách, Form Tâm Đức, Đề ôn
const TRANG_RONG: [f64; 3] = [11027.0, 11792.0, 10206.0];
/// Ngưỡng bề rộng phương án (pt) để xếp 4 hoặc 2 phương án một dòng, đo theo file mẫu
const PA_4: [f64; 3] = [120.5, 113.3, 113.4];
const PA_2: [f64; 2] = [233.9, 113.3];
/// Ba format chuan cua trung tam, moi cai lay nguyen tu mot file mau
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mau { /// FORMAT-SOAN-SACH.docx
    #[default] Sach, /// Form_Tam_Duc.docx
    TamDuc, /// FORMAT-DE-ON.docx
    DeOn }
impl Mau {
    pub const HET: [Mau; 3] = [Mau::Sach, Mau::TamDuc, Mau::DeOn];
    pub fn ma(self) -> &'static str { ["sach", "tam-duc", "de-on"][self as usize] }
    pub fn ten(self) -> &'static str { ["Soạn sách", "Form Tâm Đức", "Đề ôn"][self as usize] }
    pub fn doc(s: &str) -> Option<Self> { Self::HET.into_iter().find(|m| m.ma() == s.to_lowercase()) }
    fn khuon(self) -> &'static [u8] { match self { Mau::Sach => FORM, Mau::TamDuc => include_bytes!("../khuon/form-tam-duc.docx"), Mau::DeOn => include_bytes!("../khuon/form-de-on.docx") } }
    /// Be rong dong chu (1/20 pt) cua ba khuon, do tu file mau
    fn trang(self) -> f64 { TRANG_RONG[self as usize] }
    /// De cua loai cau nay co nen hong
    fn hong(self, l: Loai) -> bool { matches!(l, Loai::Ds | Loai::Tl) || self == Mau::DeOn && l == Loai::Tln }
}
/// File dang mang format nao: xem kieu danh so "Câu n" ma nhieu cau dung nhat. Sach "Câu 1." co gach chan, Form Tam Duc "Câu 1:" co gach chan, De on "Câu 1:" khong gach
fn mau_cua(than: &str, so: &str) -> Option<Mau> {
    static ID: LazyLock<Regex> = re!(r#"<w:numId w:val="(\d+)""#); let c = Cay::doc(so).ok()?; let mut kieu: HashMap<String, Mau> = HashMap::new(); let mut dem = [0usize; 3];
    for i in (1..c.n.len()).filter(|&i| c.ten(i) == "w:abstractNum") { let Some(l) = c.con(i, "w:lvl") else { continue }; let gach = c.con(l, "w:rPr").is_some_and(|q| bat(&c, q, "w:u"));
        let m = match c.con(l, "w:lvlText").and_then(|x| c.tt(x, "w:val")).as_deref() { Some("Câu %1.") => Mau::Sach, Some("Câu %1:") => if gach { Mau::TamDuc } else { Mau::DeOn }, _ => continue }; kieu.insert(c.tt(i, "w:abstractNumId").unwrap_or_default(), m); }
    let so = So::doc(so); for m in ID.captures_iter(than) { if let Some(k) = so.num.get(&m[1]).and_then(|n| kieu.get(&n.0)) { dem[*k as usize] += 1 } }
    Mau::HET.into_iter().filter(|m| dem[*m as usize] > 0).max_by_key(|m| dem[*m as usize])
}
/// Anh trang tri cua cac khuon (thanh dau trang, hoa van, thanh phan), rieng khung thong tin hoc sinh o cuoi
static TRANG_TRI: LazyLock<Vec<u32>> = LazyLock::new(|| { let mut v = vec![]; for (m, a) in [(Mau::Sach, "image1.png"), (Mau::Sach, "image3.png"), (Mau::TamDuc, "tamduc_image1.png"), (Mau::DeOn, "deon_image1.png"), (Mau::DeOn, "deon_image3.png"), (Mau::Sach, "image23.png")] { v.push(crc32fast::hash(&lay(&mut goi::mo(m.khuon()).unwrap(), &format!("word/media/{a}")).unwrap())) } v });
const PAL: &str = r#"<w:rFonts w:ascii="Palatino Linotype" w:hAnsi="Palatino Linotype" w:cs="Times New Roman"/>"#;
/// Danh sach "Câu 1." va dau muc cua "Trả lời" trong form.docx. Word luu lai la doi ma nay va ma style, nen file goc phai nhan theo ten va noi dung
const SO_CAU: &str = "16"; const SO_TRA_LOI: &str = "15";
const VAT: char = '\u{fffc}';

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
enum Muc { Cau(Cau), Chuong(String, String), Bai(String, Day), Dang(Day), /// tieu de phan, va loi dan theo sau tren cung dong
    Phan(Day, Day), /// the [P_TN]...: tieu de phan de chuong trinh tu viet, kem chu go sau the ("2 điểm")
    PhanThe(Loai, Day), LyThuyet(Vec<Khoi>), Khac(Khoi) }

#[derive(Default, Debug)]
pub struct Bao { pub dem: [usize; 4], /// so cau khong co the, tu doan loai
    pub doan: usize, pub canh: Vec<String>, /// tieu de phan go tay da sua lai so cau hay so La Ma
    pub phan: usize }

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
/// Anh WMF khong ghi chu nao
pub fn khong_chu(b: &[u8]) -> bool {
    let u = |i: usize| b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize); let mut i = if b.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) { 22 } else { 0 }; if u(i) != 1 || u(i + 2) != 9 { return false; } i += 18;
    loop { let n = u(i) | u(i + 2) << 16; match u(i + 4) { _ if n < 3 => return true, 0x0a32 if b.get(i + 14..i + 14 + u(i + 10)).is_none_or(|t| t.iter().any(|&x| x > 32)) => return false, 0x0521 => return false, _ => i += n * 2 } if i >= b.len() { return true; } }
}
fn doc_kieu_ct(xml: &str) -> (HashMap<String, String>, HashMap<String, String>) {
    let (mut part, mut ext) = (HashMap::new(), HashMap::new());
    let Ok(c) = Cay::doc(xml) else { return (part, ext) };
    for i in 1..c.n.len() {
        let Some(t) = c.tt(i, "ContentType") else { continue };
        if let Some(p) = c.tt(i, "PartName") { part.insert(p.trim_start_matches('/').to_ascii_lowercase(), t.to_string()); }
        else if let Some(e) = c.tt(i, "Extension") { ext.insert(e.to_ascii_lowercase(), t.to_string()); }
    }
    (part, ext)
}
struct Nhap<'a> { z: Zip<'a>, rels: HashMap<String, Rel>, da: HashMap<String, String>, rid: HashMap<String, String>, moi: Vec<(String, Vec<u8>)>, rel_moi: String, part_ct: HashMap<String, String>, ext_ct: HashMap<String, String>, chen_kieu: Vec<(String, String)>, dem: usize, ngan: u64, /// anh da co san trong khuon (CRC -> ten): khong chep them ban nua
    san: HashMap<u32, String> }
impl<'a> Nhap<'a> {
    fn moi(goc: &'a [u8]) -> R<Self> {
        let mut z = goi::mo(goc)?;
        let rels = ds_rels(&lay_chu(&mut z, "word/_rels/document.xml.rels").unwrap_or_else(|| "<R/>".into()))?;
        let kieu = lay_chu(&mut z, "[Content_Types].xml").ok_or_else(|| Loi::moi(Ma::FileHong, "file hỏng"))?;
        let (part_ct, ext_ct) = doc_kieu_ct(&kieu);
        Ok(Nhap { z, rels, da: HashMap::new(), rid: HashMap::new(), moi: vec![], rel_moi: String::new(), part_ct, ext_ct, chen_kieu: vec![], dem: 0, ngan: goi::TONG_TOI_DA, san: HashMap::new() })
    }
    fn kieu_cua(&self, p: &str) -> Option<String> {
        let d = p.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        self.part_ct.get(&p.trim_start_matches('/').to_ascii_lowercase()).or_else(|| self.ext_ct.get(&d)).cloned()
    }
    /// Chep mot phan cung moi thu no tro toi. Tra ve ten moi
    fn phan(&mut self, p: &str) -> R<String> { self.phan_sau(p, 0) }
    fn phan_sau(&mut self, p: &str, sau: usize) -> R<String> {
        if sau > SAU { return Err(Loi::moi(Ma::FileHong, "quan hệ giữa các phần trong file lồng nhau quá sâu")); }
        if let Some(x) = self.da.get(p) { return Ok(x.clone()); }
        if p.contains("/media/") { if let Some(x) = lay(&mut self.z, p).and_then(|b| self.san.get(&crc32fast::hash(&b)).cloned()) { self.da.insert(p.into(), x.clone()); return Ok(x); } }
        if self.dem >= goi::SO_PHAN_TOI_DA { return Err(Loi::moi(Ma::FileHong, "file có quá nhiều phần liên quan nên không xử lý được")); }
        self.dem += 1; let duoi = p.rsplit('.').next().unwrap_or("bin").to_lowercase(); let ten = format!("word/{}/f{}.{duoi}", if p.contains("/embeddings/") { "embeddings" } else if p.contains("/media/") { "media" } else { "nhap" }, self.dem);
        self.da.insert(p.into(), ten.clone()); let mut b = goi::lay_loi(&mut self.z, p).map_err(|e| Loi::moi(Ma::FileHong, e))?;
        if b.len() as u64 > self.ngan { return Err(Loi::moi(Ma::FileHong, "file có quá nhiều dữ liệu phần nhúng nên không xử lý được")); }
        self.ngan -= b.len() as u64;
        if duoi == "wmf" { crate::viet::sua_bang_ma(&mut b) }
        if let Some(k) = self.kieu_cua(p) { self.chen_kieu.push((ten.clone(), k)) }
        if let Some(r) = lay_chu(&mut self.z, &ten_rels(p)) {
            let mut o = String::new();
            for (id, x) in ds_rels(&r)? { let d = if x.ngoai { x.dich.clone() } else { format!("/{}", self.phan_sau(&duong(p, &x.dich), sau + 1)?) }; o += &format!(r#"<Relationship Id="{id}" Type="{}" Target="{}"{}/>"#, thoat(&x.kieu), thoat(&d), if x.ngoai { r#" TargetMode="External""# } else { "" }) }
            self.moi.push((ten_rels(&ten), format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{o}</Relationships>"#).into_bytes()));
        }
        self.moi.push((ten.clone(), b)); Ok(ten)
    }
    fn lien(&mut self, id: &str) -> R<String> {
        if let Some(x) = self.rid.get(id) { return Ok(x.clone()); }
        let (kieu, dich, ngoai) = match self.rels.get(id) { Some(r) => (r.kieu.clone(), r.dich.clone(), r.ngoai), None => return Err(Loi::moi(Ma::FileHong, format!("file thiếu liên kết {id}"))) };
        let d = if ngoai { dich } else { format!("/{}", self.phan(&duong("word/document.xml", &dich))?) }; let m = format!("rIdF{}", self.rid.len() + 1);
        self.rel_moi += &format!(r#"<Relationship Id="{m}" Type="{}" Target="{}"{}/>"#, thoat(&kieu), thoat(&d), if ngoai { r#" TargetMode="External""# } else { "" }); self.rid.insert(id.into(), m.clone()); Ok(m)
    }
    /// Ma CRC cua anh, de nhan ra anh trang tri cua khuon
    fn ma_anh(&mut self, id: &str) -> Option<u32> { let p = self.rels.get(id).filter(|r| !r.ngoai).map(|r| duong("word/document.xml", &r.dich))?; lay(&mut self.z, &p).map(|b| crc32fast::hash(&b)) }
    fn anh_khong_chu(&mut self, id: &str) -> bool {
        let Some(p) = self.rels.get(id).map(|r| duong("word/document.xml", &r.dich)) else { return false }; lay(&mut self.z, &p).is_some_and(|b| khong_chu(&b))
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
        if kieu == "bullet" { return Some("•".into()); }
        if kieu == "none" { return None; }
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
    for i in 1..c.n.len() {
        if c.ten(i) != "w:style" { continue; }
        let id = c.tt(i, "w:styleId").unwrap_or_default();
        if let Some(t) = v(i, "w:name") { k.ten.insert(id.clone(), t.to_lowercase()); }
        if let Some(b) = v(i, "w:basedOn") { nen.insert(id.clone(), b); }
        if let Some(x) = c.con(i, "w:pPr").and_then(|p| c.con(p, "w:numPr")).and_then(|n| v(n, "w:numId")) {
            k.so.insert(id, (x, c.con(i, "w:pPr").and_then(|p| c.con(p, "w:numPr")).and_then(|n| v(n, "w:ilvl")).unwrap_or("0".into())));
        }
    }
    for id in k.ten.keys().cloned().collect::<Vec<_>>() { let mut x = id.clone(); for _ in 0..12 { if let Some(n) = k.so.get(&x).cloned() { k.so.insert(id.clone(), n); break; } match nen.get(&x) { Some(b) => x = b.clone(), None => break } } }
    k
}

struct Doc<'a, 'b> { c: &'b Cay<'b>, n: Nhap<'a>, kieu: Kieu, so: So, la_form: bool, /// dung form nhung la format khac: doc lai chu roi xep theo format moi
    chuyen: bool, cu: Option<Mau>, /// bo qua anh trang tri; dang o trang khung de copy; da co khung thong tin hoc sinh
    bo_tt: bool, khung: bool, co_tt: bool, rong: f64, /// style cua form theo ten
    form: HashMap<String, String>, mat: usize, truong: usize, bang_cau: usize, thuong: Rc<St> }
fn bat(c: &Cay, r: usize, t: &str) -> bool { c.con(r, t).is_some_and(|x| !matches!(c.tt(x, "w:val").as_deref(), Some("0" | "false" | "none" | "off"))) }
/// Bang ten chuong ve san bang khung chu: lay lai chu "CHƯƠNG VII" va ten chuong
/// mot: thanh chi co mot khung chu cung nhan; tt: doan co anh thanh dau trang cua khuon, nen hai khung chu ghi gi cung la thanh dau trang
fn bang_chuong(c: &Cay, p: usize, mot: bool, tt: bool) -> Option<(String, String)> {
    let ch = c.chau(p); let trong_fb = |mut i: usize| { while i != p { if c.ten(i) == "mc:Fallback" { return true; } i = c.n[i].cha } false };
    let ngang = |i: usize| { let mut k = i; while k != p && c.ten(k) != "wps:wsp" { k = c.n[k].cha } c.chau(k).into_iter().find(|&x| c.ten(x) == "a:off").and_then(|x| c.tt(x, "x")).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0) };
    let (v, x): (Vec<String>, Vec<i64>) = ch.iter().copied().filter(|&i| c.ten(i) == "w:txbxContent" && !trong_fb(i)).map(|i| (c.chau(i).into_iter().filter(|&x| c.ten(x) == "w:t").map(|x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>().trim().to_string(), ngang(i))).filter(|t| !t.0.is_empty()).unzip();
    if (mot || tt) && v.len() == 1 { return Some(v[0].split_once(": ").filter(|x| x.0.chars().count() <= 14).map_or((String::new(), v[0].clone()), |(a, b)| (a.into(), b.into()))); }          // thanh dau trang cua de on chi co ten de
    if v.len() != 2 { return None; } let k = v.iter().position(|t| CHUONG.captures(t).is_some_and(|m| m[2].is_empty())).or_else(|| (tt && x[0] != x[1]).then_some((x[1] < x[0]) as usize))?; Some((v[k].clone(), v[1 - k].clone()))
}
fn nho_hinh(x: &str, k: f64) -> String {
    static EMU: LazyLock<Regex> = re!(r#"<(wp:extent|a:ext) cx="(\d+)" cy="(\d+)""#); static VML: LazyLock<Regex> = re!(r"\b(width|height):([\d.]+)(pt|in|cm|px|mm)"); let (mut a, mut b) = (false, false);
    let x = EMU.replace_all(x, |m: &regex::Captures| { let d = if &m[1] == "a:ext" { &mut a } else { &mut b }; if std::mem::replace(d, true) { return m[0].to_string(); } let g = |i: usize| (m[i].parse::<f64>().unwrap_or(0.0) * k).round(); format!(r#"<{} cx="{}" cy="{}""#, &m[1], g(2), g(3)) }).into_owned();
    if a || b { x } else { VML.replacen(&x, 2, |m: &regex::Captures| format!("{}:{:.2}{}", &m[1], m[2].parse::<f64>().unwrap_or(0.0) * k, &m[3])).into_owned() }
}
fn cm_pt(s: &str, k: &str) -> Option<f64> {
    let x = s.split(';').find_map(|x| x.trim().strip_prefix(k)?.trim().strip_prefix(':').map(|x| x.trim().to_string()))?; let i = x.find(|c: char| c.is_alphabetic()).unwrap_or(x.len()); let v: f64 = x[..i].parse().ok()?;
    Some(v * match &x[i..] { "in" => 72.0, "cm" => 28.3465, "mm" => 2.83465, "px" => 0.75, _ => 1.0 })
}
/// Do sau toi da cua XML long nhau: file la khong lam tran stack
const SAU: usize = 100;
impl Doc<'_, '_> {
    fn khoi(&mut self, cha: usize, o: &mut Vec<Khoi>, sau: usize) -> R<()> {
        if sau > SAU { return Err(Loi::moi(Ma::FileHong, "XML lồng nhau quá sâu")); }
        for i in self.c.n[cha].con.clone() { match self.c.ten(i) {
            "w:p" => self.doan(i, o)?, "w:tbl" => o.extend(self.bang(i)?),
            "w:sdt" | "w:sdtContent" | "w:ins" | "w:moveTo" | "w:customXml" | "w:smartTag" => self.khoi(i, o, sau + 1)?,
            _ => {} } }
        Ok(())
    }
    fn doan_form(&mut self, i: usize, o: &mut Vec<Khoi>, ten_kieu: &str, phan_cu: bool) -> R<bool> {
        let c = self.c;
        if self.la_form && !self.khung && !self.co_tt { self.co_tt = c.chau(i).into_iter().filter(|&x| c.ten(x) == "a:blip").any(|x| c.tt(x, "r:embed").and_then(|id| self.n.ma_anh(&id)) == TRANG_TRI.last().copied()) }
        if self.la_form && !phan_cu && (ten_kieu == "bài" || ten_kieu == "dạng" || c.chau(i).into_iter().any(|x| c.ten(x) == "w:txbxContent")) { let xml = self.kieu_form(c.tho(i), "")?; o.push(Khoi::Nguyen { xml, tra_loi: false }); return Ok(true); }
        let anh: Vec<u32> = if self.la_form { vec![] } else { c.chau(i).into_iter().filter(|&x| c.ten(x) == "a:blip").filter_map(|x| c.tt(x, "r:embed")).filter_map(|id| self.n.ma_anh(&id)).collect() };
        // khung thong tin hoc sinh cua format cu: dat khung cua format moi vao dung cho do. De on tu them khung nay cho moi file nen khi roi de on thi bo
        if self.chuyen && self.cu != Some(Mau::DeOn) && !self.khung && !self.co_tt && anh.iter().any(|m| Some(m) == TRANG_TRI.last()) { self.co_tt = true; o.push(Khoi::Nguyen { xml: KHUNG_TT.into(), tra_loi: false }) }
        if !self.la_form { if let Some((a, b)) = bang_chuong(c, i, self.chuyen, anh.iter().any(|m| TRANG_TRI.contains(m))) { if self.chuyen && b.trim() == TEN_TAM { return Ok(true); } let st = self.thuong.clone(); o.push(Khoi::Doan { t: format!("[CHƯƠNG] {a}|{b}").chars().map(|c| Tok { c, st: st.clone(), vat: None }).collect(), giua: false, loai: None, so: None, hong: None, goc: None }); return Ok(true); } }
        Ok(false)
    }
    fn doan_dac_biet(&mut self, i: usize, o: &mut Vec<Khoi>, ten_kieu: &str, co_num: bool, t: &mut Day) -> R<bool> {
        let c = self.c;
        if self.chuyen && !trong(t) && !PHAN.is_match(&chu(t)) { if let Some(k) = match ten_kieu { "bài" => Some("[BÀI] "), "dạng" => Some("[DẠNG] "), _ => None } { let st = self.thuong.clone(); t.splice(0..0, k.chars().map(|c| Tok { c, st: st.clone(), vat: None })); } }
        if self.la_form && co_num && TRA_LOI.is_match(&chu(t)) && !tl_trong(t) { let xml = self.kieu_form(c.tho(i), &format!(r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="{SO_TRA_LOI}"/></w:numPr>"#))?; o.push(Khoi::Nguyen { xml, tra_loi: true }); return Ok(true); }
        // hoa van duoi ten bai
        if self.la_form && chi_hinh(t) && matches!(o.last(), Some(Khoi::Nguyen { xml, tra_loi: false }) if !xml.is_empty()) { let xml = self.kieu_form(c.tho(i), "")?; o.push(Khoi::Nguyen { xml, tra_loi: false }); return Ok(true); }
        // de on: o vuong la mot bang noi dung ngay truoc dong "Trả lời". O con trong thi bo de dat lai ca cum, o da dien so thi giu ca hai
        if self.la_form && self.cu == Some(Mau::DeOn) && tl_trong(t) { match o.last() { Some(Khoi::Nguyen { xml, tra_loi: true }) if xml.contains("<w:tblpPr") => { o.pop(); } Some(Khoi::Bang(x)) if x.contains("<w:tblpPr") => { let xml = self.kieu_form(c.tho(i), "")?; o.push(Khoi::Nguyen { xml, tra_loi: true }); return Ok(true); } _ => {} } }
        if chu(t).trim_start().starts_with("KHUNG ĐỂ COPY") { self.khung = true; o.push(Khoi::Nguyen { xml: String::new(), tra_loi: false }); return Ok(true); }       // dau hieu bat dau phan khung de copy cua lan truoc
        Ok(false)
    }
    fn doan_goc(&mut self, i: usize, nhan: &Option<String>, hong: Option<bool>, phan_cu: bool, t: &Day) -> R<Option<Rc<String>>> {
        if !self.la_form { return Ok(None); }
        let c = self.c; let la_cau = hong.is_some(); let tho = c.tho(i); let ds_khac = nhan.is_some() && !la_cau;
        // tieu de go tran (khong mau, khong canh giua) thi con phai xep; danh so kieu khac thi doi thanh chu
        let tran = !tho.contains("<w:jc w:val=\"center\"") && !c.chau(i).into_iter().any(|x| c.ten(x) == "w:color" && !matches!(c.tt(x, "w:val").as_deref(), Some("auto" | "000000"))) && { let s = chu(t); DANG.is_match(&s) || BAI.is_match(&s) || CHUONG.is_match(&s) };
        if ds_khac || tran || phan_cu || ["<w:ins ", "<w:del ", "<w:moveFrom", "<w:instrText"].iter().any(|k| tho.contains(k)) { return Ok(None); }
        Ok(Some(Rc::new(self.kieu_form(tho, if la_cau { r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="@SO@"/></w:numPr>"# } else { "" })?)))
    }
    fn doan(&mut self, i: usize, o: &mut Vec<Khoi>) -> R<()> {
        let c = self.c; let q = c.con(i, "w:pPr"); let v = |t: &str| q.and_then(|q| c.con(q, t)).and_then(|x| c.tt(x, "w:val")); let kieu = v("w:pStyle").unwrap_or_default();
        let num = q.and_then(|q| c.con(q, "w:numPr")).map(|n| { let g = |t: &str| c.con(n, t).and_then(|x| c.tt(x, "w:val")); (g("w:numId").unwrap_or("0".into()), g("w:ilvl").unwrap_or("0".into())) }).or_else(|| self.kieu.so.get(&kieu).cloned());
        let nhan = num.as_ref().and_then(|(a, b)| self.so.nhan(a, b));
        // tieu de phan ban cu la thanh den: xep lai thanh chu dam
        let ten_kieu = self.kieu.ten.get(&kieu).cloned().unwrap_or_default(); let phan_cu = self.la_form && ten_kieu == "dạng" && PHAN.is_match(&c.chau(i).into_iter().filter(|&x| c.ten(x) == "w:t").map(|x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>());
        if self.doan_form(i, o, &ten_kieu, phan_cu)? { return Ok(()); }
        let mut t: Day = vec![]; let mut dau: Vec<String> = vec![]; self.bo_tt = self.chuyen || phan_cu; self.di(i, &mut t, &mut dau, 0)?;
        if self.doan_dac_biet(i, o, &ten_kieu, num.is_some(), &mut t)? { return Ok(()); }
        // dau hieu loai cau nam trong bookmark; chep, dan trong Word co the lam no troi sang dong khac nen phai khop voi nen cua de
        let hong = (self.cu.is_some() && nhan.as_ref().is_some_and(|x| x.starts_with("Câu") && x.ends_with(['.', ':']))).then(|| q.and_then(|q| c.con(q, "w:shd")).and_then(|x| c.tt(x, "w:fill")).is_some_and(|x| x == "FEECFA"));
        let goc = self.doan_goc(i, &nhan, hong, phan_cu, &t)?;
        let loai = dau.iter().filter_map(|x| Loai::doc(x.strip_prefix("_TDE_")?.split('_').next()?)).find(|&x| self.cu.is_some_and(|m| hong == Some(m.hong(x)))); let giua = v("w:jc").is_some_and(|x| x == "center");
        // nhan tu dong tinh rieng, khong tinh la chu cua file goc
        let so = nhan.clone(); let mut dong = t.split(|x| x.vat.is_none() && x.c == '\n').map(<[Tok]>::to_vec).collect::<Vec<_>>();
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
    fn doc_rpr(&mut self, q: usize) -> (St, String) {
        let c = self.c; let v = |t: &str| c.con(q, t).and_then(|x| c.tt(x, "w:val")); let mau = v("w:color").and_then(|x| u32::from_str_radix(&x, 16).ok()).unwrap_or(0);
        let s = St { b: bat(c, q, "w:b"), i: bat(c, q, "w:i"), u: bat(c, q, "w:u"), gach: bat(c, q, "w:strike"), an: bat(c, q, "w:vanish"), dung: match v("w:vertAlign").as_deref() { Some("superscript") => 1, Some("subscript") => 2, _ => 0 },
            font: c.con(q, "w:rFonts").and_then(|x| c.tt(x, "w:ascii").or_else(|| c.tt(x, "w:hAnsi"))).filter(|x| ["symbol", "wingdings", "webdings", "font awesome", "mt extra"].iter().any(|k| x.to_lowercase().starts_with(k))).unwrap_or_default(),
            nguon: false, dau: bat(c, q, "w:highlight") || !(self.cu == Some(Mau::DeOn) && mau == 0xee0000) && (mau >> 16 >= 0xc0 && (mau >> 8 & 255) < 0x50 && (mau & 255) < 0x50) };
        let vtri = c.con(q, "w:position").map_or(String::new(), |p| c.tho(p).into());
        (s, vtri)
    }
    fn doc_vat(&mut self, j: usize, vtri: &str, o: &mut Day) -> R<()> {
        let c = self.c; let ch = c.chau(j); let kieu = |t: &str| ch.iter().copied().find(|&x| c.ten(x) == t); let ole = kieu("o:OLEObject").and_then(|x| c.tt(x, "ProgID")).unwrap_or_default(); let hinh = c.ten(j) != "w:sym" && !ole.starts_with("Equation");
        if self.bo_tt && hinh && ch.iter().filter(|&&x| c.ten(x) == "a:blip").any(|&x| c.tt(x, "r:embed").and_then(|id| self.n.ma_anh(&id)).is_some_and(|m| TRANG_TRI.contains(&m))) && !ch.iter().any(|&x| c.ten(x) == "w:txbxContent" && c.chau(x).into_iter().any(|x| c.ten(x) == "w:t" && !c.s[c.n[x].mo_het..c.n[x].dong].trim().is_empty())) { return Ok(()); }
        let kho = kieu("v:shape").or_else(|| kieu("v:group")).or_else(|| kieu("v:rect")).and_then(|x| c.tt(x, "style")).unwrap_or_default();
        let rong = kieu("wp:extent").and_then(|x| c.tt(x, "cx")).and_then(|x| x.parse::<f64>().ok()).map(|x| x / 12700.0).or_else(|| cm_pt(&kho, "width")).unwrap_or(if hinh { 50.0 } else { 8.0 });
        let noi = kieu("wp:anchor").is_some() || (kieu("wp:inline").is_none() && kho.contains("position:absolute"));
        let (goc, rong) = if hinh && !noi && rong > self.rong { (nho_hinh(c.tho(j), self.rong / rong), self.rong) } else { (c.tho(j).to_string(), rong) };
        let o_trong = !hinh && c.ten(j) == "w:object" && TRA_LOI.is_match(&(chu(o) + "\u{fffc}")) && kieu("v:imagedata").and_then(|x| c.tt(x, "r:id")).is_some_and(|id| self.n.anh_khong_chu(&id));
        let xml = format!("<w:r><w:rPr>{PAL}{vtri}</w:rPr>{}</w:r>", self.n.doi(&goc)?); o.push(Tok { c: VAT, st: self.thuong.clone(), vat: Some(Rc::new(Vat { xml, rong, hinh, noi, o_trong })) });
        Ok(())
    }
    fn doc_run(&mut self, i: usize, o: &mut Day) -> R<()> {
        let c = self.c; let q = c.con(i, "w:rPr"); let (s, vtri) = q.map_or((St::default(), String::new()), |q| self.doc_rpr(q));
        let s = Rc::new(s); let ky = |c: char| Tok { c, st: s.clone(), vat: None };
        for j in c.n[i].con.clone() { match c.ten(j) {
            "w:t" => { let (mut a, b) = (c.n[j].mo_het, c.n[j].dong); while a < b { let (k, n) = ky_tu(&c.s[a..b]); o.push(ky(if k == '\n' || k == '\r' { ' ' } else { k })); a += n } }
            "w:tab" | "w:ptab" => o.push(ky('\t')),
            "w:br" => if !matches!(c.tt(j, "w:type").as_deref(), Some("page" | "column")) { o.push(ky('\n')) },
            "w:cr" => o.push(ky('\n')), "w:noBreakHyphen" => o.push(ky('-')),
            "w:sym" | "w:object" | "w:pict" | "w:drawing" | "mc:AlternateContent" => self.doc_vat(j, &vtri, o)?,
            "w:footnoteReference" | "w:endnoteReference" => self.mat += 1,
            "w:instrText" => { let t = giai(&c.s[c.n[j].mo_het..c.n[j].dong]); if t.trim_start().to_lowercase().starts_with("eq ") { self.truong += 1 } }
            _ => {} } }
        Ok(())
    }
    fn di(&mut self, cha: usize, o: &mut Day, dau: &mut Vec<String>, sau: usize) -> R<()> {
        if sau > SAU { return Err(Loi::moi(Ma::FileHong, "XML lồng nhau quá sâu")); }
        let c = self.c;
        for i in c.n[cha].con.clone() { match c.ten(i) {
            "w:r" => self.doc_run(i, o)?,
            "m:oMath" => { let xml = self.n.doi(c.tho(i))?; let n = c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:t").map(|x| c.n[x].dong - c.n[x].mo_het).sum::<usize>(); o.push(Tok { c: VAT, st: self.thuong.clone(), vat: Some(Rc::new(Vat { xml, rong: n as f64 * 6.5 + 4.0, hinh: false, noi: false, o_trong: false })) }) }
            "w:bookmarkStart" => dau.extend(c.tt(i, "w:name")),
            "w:ins" | "w:moveTo" | "w:hyperlink" | "w:smartTag" | "w:sdt" | "w:sdtContent" | "w:fldSimple" | "w:customXml" | "m:oMathPara" => self.di(i, o, dau, sau + 1)?,
            _ => {} } }
        Ok(())
    }
    fn bang_p(&self, c: &Cay, x: usize, b0: usize, m: usize, s: &mut Vec<Sua>) {
        const SAU: [&str; 14] = ["w:ind", "w:contextualSpacing", "w:mirrorIndents", "w:suppressOverlap", "w:jc", "w:textDirection", "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange"]; const GIAN: &str = r#"<w:spacing w:after="0" w:line="276" w:lineRule="auto"/>"#;
        match c.con(x, "w:pPr") {
            None if c.n[x].dong < c.n[x].cuoi => s.push((m, m, format!("<w:pPr>{GIAN}</w:pPr>"))),
            Some(q) if c.n[q].dong < c.n[q].cuoi && c.con(q, "w:spacing").is_none() => { let k = c.n[q].con.iter().find(|&&y| SAU.contains(&c.ten(y))).map_or(c.n[q].dong, |&y| c.n[y].dau) - b0; s.push((k, k, GIAN.into())) }
            _ => {}
        }
    }
    fn bang_r(&self, c: &Cay, x: usize, b0: usize, m: usize, s: &mut Vec<Sua>) {
        match c.con(x, "w:rPr") {
            None if c.n[x].dong < c.n[x].cuoi => s.push((m, m, format!("<w:rPr>{PAL}</w:rPr>"))),
            Some(q) => match c.con(q, "w:rFonts") {
                Some(f) => if !c.tt(f, "w:ascii").is_some_and(|t| ["symbol", "wingdings", "mt extra"].iter().any(|k| t.to_lowercase().starts_with(k))) { s.push((c.n[f].dau - b0, c.n[f].cuoi - b0, PAL.into())) },
                None if c.n[q].dong < c.n[q].cuoi => { let k = c.con(q, "w:rStyle").map_or(c.n[q].mo_het, |y| c.n[y].cuoi) - b0; s.push((k, k, PAL.into())) }
                _ => {}
            },
            _ => {}
        }
    }
    fn bang_them(&self, c: &Cay, x: usize, b0: usize, s: &mut Vec<Sua>) {
        let m = c.n[x].mo_het - b0; let bo = |x: usize| (c.n[x].dau - b0, c.n[x].cuoi - b0, String::new());
        match c.ten(x) {
            "w:tblStyle" | "w:pStyle" | "w:rStyle" => match c.tt(x, "w:val").and_then(|v| self.kieu.ten.get(&v)).and_then(|t| self.form.get(t)) { Some(id) => { let (a, b) = c.vt(x, "w:val").unwrap(); s.push((a - b0, b - b0, id.clone())) } None => s.push(bo(x)) },
            "w:numPr" | "w:tblInd" => s.push(bo(x)),
            "w:tblW" if c.con(c.n[x].cha, "w:jc").is_none() => s.push((c.n[x].cuoi - b0, c.n[x].cuoi - b0, r#"<w:jc w:val="center"/>"#.into())),
            "w:p" => self.bang_p(c, x, b0, m, s),
            "w:r" => self.bang_r(c, x, b0, m, s),
            _ => {}
        }
    }
    /// Bang giu nguyen o va vien, chi doi font, gian dong, style va can giua
    fn bang(&mut self, i: usize) -> R<Option<Khoi>> {
        let c = self.c; let goc = c.tho(i); let chau = c.chau(i); let t: String = chau.iter().filter(|&&x| c.ten(x) == "w:t").map(|&x| giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect();
        if self.cu.is_some() { let rong = t.trim().is_empty() && !goc.contains("<w:drawing"); if rong && self.chuyen { return Ok(None); } let xml = self.kieu_form(goc, "")?; return Ok(Some(if rong { Khoi::Nguyen { xml, tra_loi: true } } else { Khoi::Bang(xml) })); }
        static CAU: LazyLock<Regex> = re!(r"(?i)^\s*câu\s*\d+\s*[.:]"); if CAU.is_match(&t) { self.bang_cau += 1 }
        let b0 = c.n[i].dau; let mut s: Vec<Sua> = vec![];
        for &x in std::iter::once(&i).chain(&chau) { self.bang_them(c, x, b0, &mut s); }
        let x = ap_dung(goc, s)?; Ok(Some(Khoi::Bang(self.n.doi(&x)?)))
    }
}

// ---------------------------------------------------------------- chia cau
static THE: LazyLock<Regex> = re!(r"(?i)\[\s*(TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*[:.]?");
static CAU: LazyLock<Regex> = re!(r"(?i)^\s*(?:\[\s*(?:TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*)?(?:(câu|bài|ví dụ)\s*(?:hỏi\s*)?(\d+)\s*([.:)]*))?\s*");
/// Word co the tu them "Câu 6." truoc the khi nhan Enter sau mot cau
static P_THE: LazyLock<Regex> = re!(r"(?i)^\s*(?:câu\s*\d+\s*[.:)]*\s*)?\[\s*P\s*[_-]?\s*(TN|ĐS|DS|Đ/S|TLN|TL)\s*\]\s*[:.]?\s*");
static MUC_THE: LazyLock<Regex> = re!(r"(?i)^\s*\[\s*(CHƯƠNG|CHUONG|BÀI|BAI|DẠNG|DANG|PHẦN|PHAN|LT|LÝ THUYẾT)\s*\]\s*");
static CHUONG: LazyLock<Regex> = re!(r"(?i)^\s*((?:chương|chuyên đề)\s+(?:[IVX]+|\d+))\s*[|.:–-]?\s*(.*?)\s*$");
static BAI: LazyLock<Regex> = re!(r"(?i)^\s*(?:§\s*|bài\s+)(\d+(?:\s*[-–]\s*\d+)?)\s*[.:–-]\s*");
static DANG: LazyLock<Regex> = re!(r"(?i)^\s*(?:phần|dạng|chủ đề)\s+(?:[IVX]+|\d+|[A-D])\s*[.:)–-]|^\s*(?:trắc nghiệm|đúng sai|trả lời ngắn|tự luận)\s*[.:]?\s*$");
/// Tieu de phan cua de (Phần I, TỰ LUẬN...), khac voi "Dạng 1", "Chủ đề 1"
static PHAN: LazyLock<Regex> = re!(r"(?i)^\s*(?:phần\s|(?:trắc nghiệm|đúng sai|trả lời ngắn|tự luận)\s*[.:]?\s*$)");
/// Dong nay la tieu de phan cua de
pub fn la_phan(s: &str) -> bool { P_THE.is_match(s) || DANG.is_match(s) && PHAN.is_match(s) }
/// Tach "Phần II. Câu trắc nghiệm đúng sai. Thí sinh trả lời..." thanh ten phan va loi dan. Dong ngan thi ca dong la ten
fn tach_phan(t: &[Tok]) -> Muc {
    static TEN: LazyLock<Regex> = re!(r"(?i)^\s*phần\s+\S+?\s*[.:)–-]\s*[^.]*(?:\.\S[^.]*)*?\.(?:\s|$)"); let t = cat_trang(t); let s = chu(t);
    static LOI_DAN: LazyLock<Regex> = re!(r"(?i)\sthí sinh\s"); if let Some(m) = LOI_DAN.find(&s) { let k = vt(&s, m.start()); return Muc::Phan(cat_trang(&t[..k]).to_vec(), dam(cat_trang(&t[k..]), 0, t.len(), false)); }
    let k = if s.chars().count() <= 70 { t.len() } else { TEN.find(&s).map_or(t.len(), |m| vt(&s, m.as_str().trim_end().len())) }; Muc::Phan(t[..k].to_vec(), dam(cat_trang(&t[k..]), 0, t.len(), false))
}
/// Ten phan ngan nhu trong file mau: "PHẦN II: ĐÚNG SAI (2 điểm)". Ten co chu rieng ("Câu vận dụng") thi giu nguyen
fn ten_ngan(t: &[Tok]) -> Option<String> {
    static QUEN: LazyLock<Regex> = re!(r"(?i)^\s*phần\s+\w+|câu(?:\s+hỏi)?|trắc nghiệm|nhiều\s+(?:phương án|lựa chọn)(?:\s+(?:lựa\s+)?chọn)?|khách quan|đúng\s*(?:[/,–-]|hoặc)?\s*sai|trả lời ngắn|tự luận|\(?\s*[\d.,]*\d\s*(?:điểm|đ\b)\s*\)?"); static SO: LazyLock<Regex> = re!(r"(?i)^\s*phần\s+(\w+)"); static DIEM: LazyLock<Regex> = re!(r"(?i)([\d.,]*\d)\s*(?:điểm|đ\b)");
    let s = chu(t); let l = loai_phan(&s)?; if t.iter().any(|x| x.vat.is_some()) || QUEN.replace_all(&s, "").chars().any(char::is_alphanumeric) { return None; }
    Some(format!("{}{}{}", SO.captures(&s).map_or(String::new(), |m| format!("PHẦN {}: ", m[1].to_uppercase())), ["TRẮC NGHIỆM", "ĐÚNG SAI", "TRẢ LỜI NGẮN", "TỰ LUẬN"][l as usize], DIEM.captures(&s).map_or(String::new(), |m| format!(" ({} điểm)", &m[1]))))
}
const LA_SO: [&str; 11] = ["0", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
fn la_so(k: usize) -> String { LA_SO.get(k).map_or(k.to_string(), ToString::to_string) }
fn khoang_cau((a, b): (usize, usize)) -> String { if a == b { format!("câu {a}") } else { format!("từ câu {a} đến câu {b}") } }
fn toks(s: &str) -> Day { s.chars().map(|c| Tok { c, st: Rc::new(St::default()), vat: None }).collect() }
fn thay_doan(t: &mut Day, a: usize, b: usize, moi: &str) { let s = chu(t); let v = vt(&s, a)..vt(&s, b); t.splice(v, toks(moi)); }
fn dong_bo_the(l: Loai, them: &mut Day, r: Option<(usize, usize)>, roi: bool, k: &mut usize, da: &mut Vec<Loai>, bao: &mut Bao) -> (Day, Day) {
    static DIEM: LazyLock<Regex> = re!(r"(?i)^\(?\s*([\d.,]+\s*(?:điểm|đ))\s*\)?\.?$");
    let ten = ["Câu trắc nghiệm nhiều phương án lựa chọn", "Câu trắc nghiệm đúng sai", "Câu trắc nghiệm trả lời ngắn", "Câu tự luận"][l as usize];
    if da.contains(&l) { *k = 0; da.clear(); }
    *k += 1; da.push(l); let s = chu(them);
    let mut t = toks(&format!("PHẦN {}. ", la_so(*k)));
    if let Some(m) = DIEM.captures(s.trim()) { t.extend(toks(&format!("{ten} ({})", &m[1]))) }
    else if trong(them) { t.extend(toks(ten)) }
    else { t.append(them); while t.last().is_some_and(|x| x.vat.is_none() && x.c == '.') { t.pop(); } }
    let dan = r.filter(|_| l != Loai::Tl).map_or(vec![], |r| dam(&toks(&format!("Thí sinh trả lời {}.", khoang_cau(r))), 0, 99, false));
    if r.is_none() && !roi { bao.canh.push(format!("PHẦN {}: chưa có câu nào bên dưới thẻ {}.", la_so(*k), l.the().replace('[', "[P_"))); }
    (t, dan)
}
fn dong_bo_thuong(a: &mut Day, b: &mut Day, r: Option<(usize, usize)>, k: &mut usize, da: &mut Vec<Loai>, co_the: bool, bao: &mut Bao) {
    static SO: LazyLock<Regex> = re!(r"(?i)^\s*phần\s+([IVX]+|\d+)\b"); static KHOANG: LazyLock<Regex> = re!(r"(?i)trả lời\s+((?:từ\s+)?câu\s+(\d+)(?:\s+đến\s+(?:câu\s+)?(\d+))?)");
    let s = chu(a); let mut doi = false;
    if let Some(m) = SO.captures(&s) {
        let m = m.get(1).unwrap(); let v = LA_SO.iter().position(|x| x.eq_ignore_ascii_case(m.as_str())).or(m.as_str().parse().ok()).unwrap_or(*k + 1);
        if v == 1 { *k = 1; da.clear(); } else if co_the { *k += 1; } else { *k = v; }
        if let Some(l) = loai_phan(&(s.clone() + &chu(b))) { da.push(l); }
        if v != *k && !m.as_str().starts_with(|c: char| c.is_ascii_digit()) { thay_doan(a, m.start(), m.end(), &la_so(*k)); doi = true; }
    }
    if let Some(r) = r { for t in [a, b] {
        let s = chu(t);
        if let Some(m) = KHOANG.captures(&s) {
            let so = |i: usize| m.get(i).and_then(|x| x.as_str().parse::<usize>().ok());
            if (so(2), so(3).or(so(2))) != (Some(r.0), Some(r.1)) { let g = m.get(1).unwrap(); thay_doan(t, g.start(), g.end(), &khoang_cau(r)); doi = true; }
        }
    } }
    bao.phan += doi as usize;
}
/// Viet tieu de cho the [P_TN]..., va sua "từ câu 1 đến câu 4" trong tieu de go tay cho khop so cau that cua phan.
/// Co the [P_...] thi so La Ma danh lai lien nhau; gap lai loai da co (de thu hai trong file) thi ve I
fn dong_bo_phan(muc: &mut [Muc], bao: &mut Bao) {
    // cau dau, cau cuoi cua tung phan; dem lai tu 1 giua phan thi khong biet noi the nao cho dung
    let mut n = 0; let mut vung: Vec<(usize, Option<(usize, usize)>, bool)> = vec![];
    for (i, m) in muc.iter().enumerate() { match m { Muc::Cau(c) => { n = if c.dau_lai { 1 } else { n + 1 }; if let Some(v) = vung.last_mut() { v.2 |= c.dau_lai && v.1.is_some(); v.1 = Some((v.1.map_or(n, |x| x.0), n)) } } Muc::Phan(..) | Muc::PhanThe(..) => vung.push((i, None, false)), _ => {} } }
    let co_the = muc.iter().any(|m| matches!(m, Muc::PhanThe(..))); let (mut k, mut da): (usize, Vec<Loai>) = (0, vec![]);
    for (i, r, roi) in vung {
        let r = r.filter(|_| !roi);
        if matches!(muc[i], Muc::PhanThe(..)) {
            let (l, mut them) = match &mut muc[i] { Muc::PhanThe(l, t) => (*l, std::mem::take(t)), _ => unreachable!() };
            let (t, dan) = dong_bo_the(l, &mut them, r, roi, &mut k, &mut da, bao);
            muc[i] = Muc::Phan(t, dan);
        } else if let Muc::Phan(a, b) = &mut muc[i] { dong_bo_thuong(a, b, r, &mut k, &mut da, co_the, bao); }
        if let Muc::Phan(a, _) = &mut muc[i] { if let Some(s) = ten_ngan(a) { *a = toks(&s) } }
    }
}
/// "Trả lời:" con trong (chi co o vuong, dau cham): thay bang khung cua form
static TRA_LOI: LazyLock<Regex> = re!(r"(?i)^\W*trả lời\s*(?::|\x{fffc}|$)"); static TL_TRONG: LazyLock<Regex> = re!(r"(?i)^\W*trả lời\s*:?[\s\x{fffc}.…_□|]*$"); const KHUNG_TL: &str = "@TL@"; const KHUNG_TT: &str = "@TT@";
fn tl_trong(t: &[Tok]) -> bool { TL_TRONG.is_match(&chu(t)) && t.iter().all(|x| x.vat.as_ref().is_none_or(|v| v.hinh || v.o_trong)) }
fn loai_phan(s: &str) -> Option<Loai> { let s = s.to_lowercase(); let co = |v: &[&str]| v.iter().any(|x| s.contains(x)); Some(if co(&["trả lời ngắn"]) { Loai::Tln } else if co(&["đúng sai", "đúng/sai", "đúng / sai", "đúng, sai", "đúng – sai", "đúng - sai", "đúng hoặc sai"]) { Loai::Ds } else if co(&["tự luận"]) { Loai::Tl } else if co(&["nhiều phương án", "nhiều lựa chọn", "khách quan", "trắc nghiệm"]) { Loai::Tn } else { return None }) }
static HET: LazyLock<Regex> = re!(r"(?i)^[\s\-–—_.*=]*hết[\s\-–—_.*=]*$");
static GIAI: LazyLock<Regex> = re!(r"(?i)^\s*(?:lời giải(?: chi tiết)?|hướng dẫn giải|hướng dẫn|bài giải|giải|đáp án)\s*(?:[.:]|$)");

fn tu(t: &[Tok], s: &str, b: usize) -> Day { t[vt(s, b)..].to_vec() }
/// Tra ve cac muc, so chu da bo (the, "Câu 1:" vi form tu danh so), so hinh da bo (khung de copy cua lan truoc)
fn chia(ds: Vec<Khoi>, mau: Mau) -> (Vec<Muc>, usize, usize) { // NOSONAR: máy trạng thái một lượt qua các khối của form, tách ra phải chuyền cả chục biến
    let mut moi_phan = false;          // vua qua the phan: cau ke khong ghi so thi dem lai tu 1
    let mut o: Vec<Muc> = vec![]; let (mut bo, mut bo_vat) = (0, 0); let mut khung = false; let (mut co_cau, mut co_bai, mut co_chuong) = (false, false, false); let mut ly = false; let mut phan = None;
    let mut ds = ds.into_iter().peekable();
    while let Some(k) = ds.next() {
        let Khoi::Doan { mut t, giua, loai, mut so, hong, goc } = k else {
            if let Khoi::Nguyen { xml, tra_loi } = &k {
                if xml.is_empty() { khung = true; continue; }
                if khung && *tra_loi { continue; }
                if !tra_loi { khung = false; ly = false; static XML: LazyLock<Regex> = re!("<[^>]*>"); phan = loai_phan(&XML.replace_all(xml, "")).or(phan); o.push(Muc::Khac(k)); continue; }
            } else { khung = false }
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
        if let Some((m, l)) = P_THE.captures(&s).and_then(|m| Some((m.get(0)?.end(), Loai::doc(&m[1])?))) { let r = tu(&t, &s, m); bo += dem_chu(&t) - dem_chu(&r); phan = Some(l); ly = false; moi_phan = true; o.push(Muc::PhanThe(l, cat_trang(&r).to_vec())); continue; }
        if let Some(m) = MUC_THE.captures(&s) {
            let r = tu(&t, &s, m[0].len()); bo += dem_chu(&t) - dem_chu(&r); let rs = chu(&r); ly = false;
            match m[1].to_uppercase().as_str() {
                "CHƯƠNG" | "CHUONG" => { let (a, b) = rs.split_once(['|', ':']).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).or_else(|| CHUONG.captures(&rs).map(|m| (m[1].to_string(), m[2].to_string()))).unwrap_or((String::new(), rs.trim().into())); let a = if !a.is_empty() && a.chars().all(|c| "IVXivx0123456789".contains(c)) { format!("CHƯƠNG {a}") } else { a }; o.push(Muc::Chuong(a, b)); co_chuong = true }
                "BÀI" | "BAI" => { let (n, r) = match BAI.captures(&rs) { Some(m) => { let x = tu(&r, &rs, m[0].len()); bo += dem_chu(&r) - dem_chu(&x); (m[1].to_string(), x) } None => (String::new(), r) }; o.push(Muc::Bai(n, r)); co_bai = true }
                "LT" | "LÝ THUYẾT" => { ly = true; o.push(Muc::LyThuyet(vec![Khoi::Doan { t: r, giua: false, loai: None, so: None, hong: None, goc: None }])) }
                x => { phan = loai_phan(&rs).or(phan); o.push(if x.starts_with("PH") { tach_phan(&r) } else { Muc::Dang(r) }) } }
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
            o.push(Muc::Cau(Cau { loai: the.or(loai), hong, goc: if the.is_none() && !go_lai && hong.is_some() { goc } else { None }, phan, dau_lai: (n == Some(1) || n.is_none() && moi_phan) && co_cau, co_de, than })); co_cau = true; moi_phan = false; ly = false; continue;
        }
        let dai = s.trim().chars().count();
        // de on: dong "ĐỀ ÔN TẬP CUỐI KÌ 1" dau file len thanh dau trang; loi dan go o dong rieng duoi ten phan thi di cung ten phan
        static TEN_DE: LazyLock<Regex> = re!(r"(?i)^\s*đề\s+(?:ôn|thi|kiểm tra|cương|khảo sát|minh họa|minh hoạ|tham khảo|luyện|số|giữa|cuối|học)\s"); static LOI_DAN: LazyLock<Regex> = re!(r"(?i)^\s*thí sinh\s+(?:trả lời|chọn|chỉ|ghi|điền|trình bày|làm)\s");
        if mau == Mau::DeOn && goc.is_none() && !co_cau && !co_chuong && dai <= 70 && !t.iter().any(|x| x.vat.is_some()) && TEN_DE.is_match(&(s.clone() + " ")) { o.push(Muc::Chuong(String::new(), s.trim().into())); co_chuong = true; continue; }
        if LOI_DAN.is_match(&s) { if let Some(Muc::Phan(_, b)) = o.last_mut() { if b.is_empty() { *b = dam(cat_trang(&t), 0, t.len(), false); continue; } } }
        if goc.is_none() && !co_cau && !co_chuong && dai <= 80 && !t.iter().any(|x| x.vat.is_some()) { if let Some(m) = CHUONG.captures(&s) { o.push(Muc::Chuong(m[1].into(), m[2].into())); co_chuong = true; continue; } }
        if goc.is_none() && !co_cau && !co_bai && dai <= 100 { if let Some(m) = BAI.captures(&s) { let r = tu(&t, &s, m[0].len()); bo += dem_chu(&t) - dem_chu(&r); o.push(Muc::Bai(m[1].into(), r)); co_bai = true; ly = false; continue; } }
        if DANG.is_match(&s) { ly = false; if let Some(x) = loai_phan(&s) { phan = Some(x) } else if s.trim_start().to_lowercase().starts_with("phần") { phan = None } if goc.is_some() { o.push(Muc::Khac(Khoi::Doan { t, giua, loai: None, so: None, hong: None, goc })) } else if PHAN.is_match(&s) { o.push(tach_phan(&t)) } else if dai <= 70 { o.push(Muc::Dang(cat_trang(&t).to_vec())) } else { o.push(Muc::Khac(Khoi::Doan { t: dam(&t, 0, t.len(), false), giua, loai: None, so: None, hong: None, goc: None })) } continue; }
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
    match m { Muc::Cau(c) => dem_khoi(&c.than), Muc::Chuong(a, b) => (a.chars().chain(b.chars()).filter(|c| c.is_alphanumeric()).count(), 0), Muc::Bai(_, t) | Muc::Dang(t) | Muc::PhanThe(_, t) => d(t), Muc::Phan(a, b) => { let (a, b) = (d(a), d(b)); (a.0 + b.0, a.1 + b.1) } Muc::LyThuyet(v) => dem_khoi(v), Muc::Khac(k) => dem_khoi(std::slice::from_ref(k)) }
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
    if s.chars().count() > 1 && s.chars().next().is_some_and(char::is_lowercase) && !["sin", "cos", "tan", "cot", "log", "ln", "lim", "max", "min", "cm", "km", "kg", "mm", "dm"].contains(&s.as_str()) { let mut u = t[0].c.to_uppercase(); if let (Some(c), None) = (u.next(), u.next()) { t[0].c = c } }
}

// ---------------------------------------------------------------- bang so lieu trong cau hoi
/// Nen o tieu de cua bang theo mau "ĐỊNH DẠNG BẢNG.docx", va khoang cach trong o: khong cach truoc sau
const NEN_COT: &str = "FDDFF6"; const KHIT: &str = r#"<w:spacing w:before="0" w:after="0" w:line="276" w:lineRule="auto"/>"#;
/// Dong cao hon muc nay (pt) la dong nhieu chu: de rieng, khong keo cac dong khac cao theo
const CAO_NHAT: f64 = 60.0;
/// Bang ngang (tieu de o cot dau) thut vao thang le chu cua cau
const LUI: f64 = 988.0;
/// Vien bang cua file mau: den, manh 0,5 pt, du sau canh
const VIEN: &str = r#"<w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="000000"/><w:left w:val="single" w:sz="4" w:space="0" w:color="000000"/><w:bottom w:val="single" w:sz="4" w:space="0" w:color="000000"/><w:right w:val="single" w:sz="4" w:space="0" w:color="000000"/><w:insideH w:val="single" w:sz="4" w:space="0" w:color="000000"/><w:insideV w:val="single" w:sz="4" w:space="0" w:color="000000"/></w:tblBorders>"#;
/// Theo file mau "ĐỊNH DẠNG BẢNG.docx". Bang ngang: cot dau dam, nen hong, canh trai; cac cot sau deu nhau, canh giua; tu le chu cua cau den het le phai. Bang doc (tieu de o dong dau): dong dau dam, nen hong,
/// ca bang canh giua. Ca ba loai format chung mot kieu: vien VIEN, bo vien va nen rieng cua file goc (bang co y khong ke vien thi khong them). Cac dong cao bang nhau, tru dong cao hon CAO_NHAT.
/// Bang co hinh, bang long nhau, bang chua phuong an A. B. hay a) b) dung de dan trang, o tra loi noi ben phai thi de yen
fn bang_so_lieu(x: &str, d: &Thuoc, mau: Mau) -> String { // NOSONAR: dàn lại từng ô của bảng theo bề rộng thật, các bước gắn liền nhau
    let Ok(c) = Cay::doc(x) else { return x.into() }; if x.contains("<w:tblpPr") && x.matches("<w:tr>").count() + x.matches("<w:tr ").count() == 1 || c.chau(1).iter().any(|&i| matches!(c.ten(i), "w:drawing" | "w:pict" | "w:tbl" | "mc:AlternateContent")) { return x.into(); }
    let so = |i: usize, cha: &str, t: &str| c.con(i, cha).and_then(|q| c.con(q, t)).and_then(|y| c.tt(y, "w:val")).and_then(|v| v.parse::<usize>().ok());
    // (o, cot dau tien, so cot)
    let mut o: Vec<(usize, usize, usize)> = vec![]; let mut n = 0; let mut hang: Vec<(usize, std::ops::Range<usize>)> = vec![];
    for &h in c.n[1].con.iter().filter(|&&i| c.ten(i) == "w:tr") { let mut k = so(h, "w:trPr", "w:gridBefore").unwrap_or(0); let tu = o.len(); for &i in c.n[h].con.iter().filter(|&&i| c.ten(i) == "w:tc") { let r = so(i, "w:tcPr", "w:gridSpan").unwrap_or(1).max(1); o.push((i, k, r)); k += r } n = n.max(k); hang.push((h, tu..o.len())) }
    static NHAN: LazyLock<Regex> = re!(r"^\s*(?:[A-D]\s*[.)]|[a-d]\s*\))"); let co_nhan = |i: usize| NHAN.is_match(&c.chau(i).into_iter().filter(|&e| c.ten(e) == "w:t").map(|e| giai(&c.s[c.n[e].mo_het..c.n[e].dong])).collect::<String>());
    if n < 2 || o.iter().filter(|x| co_nhan(x.0)).count() > 1 { return x.into(); }
    // so trong rPr tinh bang nua pt: co chu, do nang
    let nua = |r: usize, t: &str| c.con(r, "w:rPr").and_then(|q| c.con(q, t)).and_then(|y| c.tt(y, "w:val")).and_then(|v| v.parse::<f64>().ok()).map(|v| v / 2.0); let cac_doan = |i: usize| c.chau(i).into_iter().filter(|&p| c.ten(p) == "w:p").collect::<Vec<_>>();
    // be rong mot doan neu khong xuong dong (pt)
    let dai_doan = |p: usize, dam: bool| c.chau(p).into_iter().map(|e| match c.ten(e) {
        "w:t" => { let q = c.con(c.n[e].cha, "w:rPr"); let co = nua(c.n[e].cha, "w:sz").unwrap_or(12.0); d.chu(&giai(&c.s[c.n[e].mo_het..c.n[e].dong]), dam || q.is_some_and(|q| bat(&c, q, "w:b"))) * co }
        "v:shape" => c.tt(e, "style").and_then(|s| cm_pt(&s, "width")).unwrap_or(0.0), "m:t" => (c.n[e].dong - c.n[e].mo_het) as f64 * 6.5, _ => 0.0 }).sum::<f64>();
    // chu dai nhat trong o, tinh ca le trai phai cua o
    let dai = |i: usize, dam: bool| cac_doan(i).into_iter().map(|p| dai_doan(p, dam)).fold(0.0, f64::max) * 20.0 + 216.0 + 120.0;
    // tieu de nam o dong dau hay cot dau: o nao co chu (khong ke cong thuc) la o tieu de
    let co_chu = |i: usize| c.chau(i).into_iter().filter(|&e| c.ten(e) == "w:t").map(|e| giai(&c.s[c.n[e].mo_het..c.n[e].dong])).collect::<String>().split(|k: char| !k.is_alphabetic()).any(|t| t.chars().count() > 1);
    let trong_o = |i: usize| !c.chau(i).into_iter().any(|e| matches!(c.ten(e), "w:t" | "w:object" | "m:oMath")); let la_chu = |v: &[usize]| v.iter().any(|&i| co_chu(i)) && v.iter().all(|&i| co_chu(i) || trong_o(i));
    let dong_dau: Vec<usize> = hang.first().map_or(vec![], |h| o[h.1.clone()].iter().map(|x| x.0).collect()); let cot: Vec<usize> = o.iter().filter(|x| x.1 == 0).map(|x| x.0).collect();
    let doc = la_chu(&dong_dau) && (hang.len() > 3 || !la_chu(&cot)); let o_dau: HashSet<usize> = if doc { dong_dau.into_iter().collect() } else { o.iter().filter(|x| x.1 == 0 && x.2 < n).map(|x| x.0).collect() };
    let lon = |k: usize| o.iter().filter(|x| x.1 == k && x.2 == 1).map(|x| dai(x.0, o_dau.contains(&x.0))).fold(0.0, f64::max); let toan = mau.trang() - LUI - 108.0;
    let (rc, vua): (Vec<f64>, bool) = if doc { let v: Vec<f64> = (0..n).map(|k| lon(k).max(1255.0)).collect(); let t: f64 = v.iter().sum(); let k = (toan / t).min(1.0); (v.iter().map(|x| x * k).collect(), false) } else {
        // cot dau du chu, cac cot sau deu nhau. Chu cot dau dai qua thi moi phai xuong dong, chua lai du cho cho cac cot sau
        let (can, sau) = (lon(0), (1..n).map(lon).fold(600.0, f64::max)); let toi_da = (toan - sau * (n - 1) as f64).max(toan / n as f64); let dau = if can < 400.0 { toan / n as f64 } else { can.max(toan / n as f64).min(toi_da) };
        (std::iter::once(dau).chain((1..n).map(|_| (toan - dau) / (n - 1) as f64)).collect(), can <= toi_da) };
    let tong: f64 = rc.iter().sum(); let rong_o = |k: usize, r: usize| rc[k.min(n)..(k + r).min(n)].iter().sum::<f64>();
    // chieu cao mot dong bang (pt): phan tren va phan duoi duong chan chu lay rieng, vi cong thuc bi ha xuong theo w:position. O gop doc khong tinh cho dong nao
    let cao_doan = |p: usize, dam: bool, rong: f64| { let (mut tren, mut duoi) = (12.0 * 1.05, 12.0 * 0.3); for e in c.chau(p) { let (t, u) = match c.ten(e) { "w:t" => { let co = nua(c.n[e].cha, "w:sz").unwrap_or(12.0); (co * 1.05, co * 0.3) } "m:f" => (20.0, 12.0),
        "v:shape" => { let h = c.tt(e, "style").and_then(|s| cm_pt(&s, "height")).unwrap_or(0.0); let k = nua(c.n[c.n[e].cha].cha, "w:position").unwrap_or(0.0); (h + k, -k) } _ => continue }; tren = f64::max(tren, t); duoi = f64::max(duoi, u) } 1.15 * (tren + duoi) * (dai_doan(p, dam) * 20.0 / (rong - 216.0)).ceil().max(1.0) };
    let cao: Vec<f64> = hang.iter().map(|(_, r)| o[r.clone()].iter().filter(|x| c.con(x.0, "w:tcPr").is_none_or(|q| c.con(q, "w:vMerge").is_none())).map(|&(i, k, r)| { let rong = rong_o(k, r); cac_doan(i).into_iter().map(|p| cao_doan(p, o_dau.contains(&i), rong)).sum::<f64>() }).fold(0.0, f64::max)).collect();
    // cong 1,5 pt cho duong ke, de dong cao nhat cung nam gon trong muc chung
    let chung = (cao.iter().copied().filter(|&v| v <= CAO_NHAT).fold(0.0, f64::max) + 1.5).max(if doc { 24.95 } else { 26.2 });
    let mut s: Vec<Sua> = vec![]; let xoa = |s: &mut Vec<Sua>, q: usize, ten: &[&str]| for &y in &c.n[q].con { if ten.contains(&c.ten(y)) { s.push((c.n[y].dau, c.n[y].cuoi, String::new())) } };
    // chen truoc the dau tien nam trong sau (thu tu bat buoc cua Word); the cha tu dong thi mo ra
    let chen = |s: &mut Vec<Sua>, q: usize, sau: &[&str], t: &str| if c.n[q].dong == c.n[q].cuoi { s.push((c.n[q].dau, c.n[q].cuoi, format!("<{0}>{t}</{0}>", c.ten(q)))) } else { let k = c.n[q].con.iter().find(|&&y| sau.contains(&c.ten(y))).map_or(c.n[q].dong, |&y| c.n[y].dau); s.push((k, k, t.into())) };
    // vien: bang ghi ro la khong ke, va khong o nao ke, thi la bang dan chu: khong them vien
    let ke = |q: usize| c.n[q].con.iter().any(|&y| !matches!(c.tt(y, "w:val").as_deref(), None | Some("none" | "nil"))); let vien_bang = c.con(1, "w:tblPr").and_then(|q| c.con(q, "w:tblBorders")).filter(|&q| !c.n[q].con.is_empty());
    let khong_vien = vien_bang.is_some_and(|q| !ke(q)) && !o.iter().any(|x| c.con(x.0, "w:tcPr").and_then(|q| c.con(q, "w:tcBorders")).is_some_and(ke));
    let t = if doc { format!(r#"<w:tblW w:w="{tong:.0}" w:type="dxa"/><w:jc w:val="center"/>"#) } else { format!(r#"<w:tblW w:w="{tong:.0}" w:type="dxa"/><w:tblInd w:w="{LUI}" w:type="dxa"/>"#) } + if khong_vien { "" } else { VIEN };
    match c.con(1, "w:tblPr") { None => s.push((c.n[1].mo_het, c.n[1].mo_het, format!("<w:tblPr>{t}</w:tblPr>"))), Some(q) => { xoa(&mut s, q, &["w:tblW", "w:jc", "w:tblCellSpacing", "w:tblInd", "w:shd", "w:tblLayout", "w:tblCellMar"]); if !khong_vien { xoa(&mut s, q, &["w:tblBorders"]) } chen(&mut s, q, &["w:tblW", "w:jc", "w:tblCellSpacing", "w:tblInd", "w:tblBorders", "w:shd", "w:tblLayout", "w:tblCellMar", "w:tblLook", "w:tblCaption", "w:tblDescription", "w:tblPrChange"], &t) } }
    let luoi = format!("<w:tblGrid>{}</w:tblGrid>", rc.iter().map(|k| format!(r#"<w:gridCol w:w="{k:.0}"/>"#)).collect::<String>());
    match c.con(1, "w:tblGrid") { Some(g) => s.push((c.n[g].dau, c.n[g].cuoi, luoi)), None => { let k = c.con(1, "w:tblPr").map_or(c.n[1].mo_het, |q| c.n[q].cuoi); s.push((k, k, luoi)) } }
    for (&(h, _), &v) in hang.iter().zip(&cao) {
        if let Some(q) = c.con(h, "w:tblPrEx") { xoa(&mut s, q, &["w:tblW", "w:jc", "w:tblCellSpacing", "w:tblInd", "w:tblBorders", "w:shd", "w:tblCellMar"]) }
        let t = if v <= CAO_NHAT { format!(r#"<w:trHeight w:val="{:.0}" w:hRule="atLeast"/>"#, chung * 20.0) } else { String::new() };
        match c.con(h, "w:trPr") { Some(q) => { xoa(&mut s, q, &["w:trHeight", "w:jc", "w:tblCellSpacing"]);   // canh giua, cach o ghi o tung dong de len ca bang
            if !t.is_empty() { chen(&mut s, q, &["w:ins", "w:del", "w:trPrChange"], &t) } } None => { let k = c.con(h, "w:tblPrEx").map_or(c.n[h].mo_het, |q| c.n[q].cuoi); s.push((k, k, format!("<w:trPr>{t}</w:trPr>"))) } }
    }
    for &(i, k, r) in &o {
        let w = format!(r#"<w:tcW w:w="{:.0}" w:type="pct"/>"#, rong_o(k, r) / tong * 5000.0); let giu = if k == 0 && r == 1 && vua { "<w:noWrap/>" } else { "" }; const G: &str = r#"<w:vAlign w:val="center"/>"#;
        let cot_dau = o_dau.contains(&i); let nen = if cot_dau { format!(r#"<w:shd w:val="clear" w:color="auto" w:fill="{NEN_COT}"/>"#) } else { String::new() }; let giu = nen + giu;
        match c.con(i, "w:tcPr") {
            None => s.push((c.n[i].mo_het, c.n[i].mo_het, format!("<w:tcPr>{w}{giu}{G}</w:tcPr>"))), Some(q) if c.n[q].dong == c.n[q].cuoi => s.push((c.n[q].dau, c.n[q].cuoi, format!("<w:tcPr>{w}{giu}{G}</w:tcPr>"))),
            Some(q) => { xoa(&mut s, q, &["w:tcW", "w:noWrap", "w:tcMar", "w:vAlign"]); xoa(&mut s, q, &["w:shd"]); if let Some(b) = c.con(q, "w:tcBorders") { if c.n[b].con.iter().any(|&y| matches!(c.ten(y), "w:tl2br" | "w:tr2bl")) { xoa(&mut s, b, &["w:top", "w:start", "w:left", "w:bottom", "w:end", "w:right", "w:insideH", "w:insideV"]) } else { xoa(&mut s, q, &["w:tcBorders"]) } } chen(&mut s, q, &["w:tcW", "w:gridSpan", "w:hMerge", "w:vMerge", "w:tcBorders", "w:shd", "w:noWrap", "w:tcMar", "w:textDirection", "w:tcFitText", "w:vAlign", "w:hideMark", "w:tcPrChange"], &w); if !giu.is_empty() { chen(&mut s, q, &["w:shd", "w:noWrap", "w:tcMar", "w:textDirection", "w:tcFitText", "w:vAlign", "w:hideMark", "w:tcPrChange"], &giu) } chen(&mut s, q, &["w:vAlign", "w:hideMark", "w:tcPrChange"], G) }
        }
        let j = format!(r#"<w:jc w:val="{}"/>"#, if cot_dau && !doc { "left" } else { "center" });
        for p in c.chau(i).into_iter().filter(|&p| c.ten(p) == "w:p") { match c.con(p, "w:pPr") {
            Some(q) if c.n[q].dong < c.n[q].cuoi => { xoa(&mut s, q, &["w:spacing", "w:ind", "w:jc"]); chen(&mut s, q, &["w:spacing", "w:ind", "w:contextualSpacing", "w:mirrorIndents", "w:suppressOverlap", "w:jc", "w:textDirection", "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange"], KHIT); chen(&mut s, q, &["w:jc", "w:textDirection", "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange"], &j) }
            Some(q) => s.push((c.n[q].dau, c.n[q].cuoi, format!("<w:pPr>{KHIT}{j}</w:pPr>"))),
            None if c.n[p].dong == c.n[p].cuoi => s.push((c.n[p].dau, c.n[p].cuoi, format!("<w:p><w:pPr>{KHIT}{j}</w:pPr></w:p>"))), None => s.push((c.n[p].mo_het, c.n[p].mo_het, format!("<w:pPr>{KHIT}{j}</w:pPr>"))) } }
        if cot_dau { for e in c.chau(i).into_iter().filter(|&e| c.ten(e) == "w:r" && c.con(e, "w:t").is_some()) { const B: &str = "<w:b/><w:bCs/>"; match c.con(e, "w:rPr") {
            None => s.push((c.n[e].mo_het, c.n[e].mo_het, format!("<w:rPr>{B}</w:rPr>"))), Some(q) if c.n[q].dong == c.n[q].cuoi => s.push((c.n[q].dau, c.n[q].cuoi, format!("<w:rPr>{B}</w:rPr>"))),
            Some(q) => { xoa(&mut s, q, &["w:b", "w:bCs"]); let k = c.n[q].con.iter().take_while(|&&y| matches!(c.ten(y), "w:rStyle" | "w:rFonts")).last().map_or(c.n[q].mo_het, |&y| c.n[y].cuoi); s.push((k, k, B.into())) } } } }
    }
    ap_dung(x, s).ok().filter(|y| Cay::doc(y).is_ok()).unwrap_or_else(|| x.into())
}

// ---------------------------------------------------------------- viet ra theo form
struct Viet { mau: Mau, do_: Thuoc, m: Vec<String>, sect: String, o: String, o_tl: usize, chu: usize, vat: usize, dau: usize, so: usize, /// numId dang dung cho "Câu n."
    dau_so: usize, num: String, bao: Bao, phan: usize }
#[derive(Clone, Copy, Default)]
struct Pp { hong: bool, gian: u32, truoc: u32, sau: u32, trai: u32, kieu: bool, so: usize, giu: bool, giua: bool, tabs: &'static str, treo: bool, /// cau, doan da dung form: chep nguyen
    nguyen: bool }
impl Pp {
    fn xml(&self) -> String {
        let mut s = String::from("<w:pPr>");
        if self.kieu { s += r#"<w:pStyle w:val="oancuaDanhsach"/>"# }
        if self.giu { s += "<w:keepNext/>" }
        s += "<w:keepLines/>";
        if self.so > 0 { s += &format!(r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="{}"/></w:numPr>"#, self.so) }
        if self.hong { s += r#"<w:shd w:val="clear" w:color="auto" w:fill="FEECFA"/>"# }
        if !self.tabs.is_empty() { s += &format!("<w:tabs>{}</w:tabs>", self.tabs) }
        s += &format!(r#"<w:spacing w:before="{}" w:after="{}" w:line="{}" w:lineRule="auto"/>"#, self.truoc, self.sau, self.gian);
        if self.so == 0 && !self.giua { s += &format!(r#"<w:ind w:left="{}"{}/>"#, self.trai, if self.treo { format!(r#" w:hanging="{}""#, self.trai) } else { String::new() }) } else if self.giua { s += r#"<w:ind w:left="0" w:firstLine="0"/>"# }
        s + &format!(r#"<w:jc w:val="{}"/><w:rPr>{PAL}</w:rPr></w:pPr>"#, if self.giua { "center" } else { "both" })
    }
}
const T992: &str = r#"<w:tab w:val="left" w:pos="992"/>"#;
const T4: &str = r#"<w:tab w:val="left" w:pos="3402"/><w:tab w:val="left" w:pos="5669"/><w:tab w:val="left" w:pos="7937"/>"#;
const T2: &str = r#"<w:tab w:val="left" w:pos="5670"/>"#;
const TAB: &str = "<w:r><w:tab/></w:r>";
/// kieu: dam va mau cua nhan A. a); rong la chu thuong
const XANH_DAM: &str = r#"<w:b/><w:bCs/><w:color w:val="0000FF"/>"#; const DO_DAM: &str = r#"<w:b/><w:bCs/><w:color w:val="EE0000"/>"#;
fn nhan_xml(n: char, sau: &str, dung: bool, kieu: &str) -> String { let r = |t: &str, u: bool| format!(r#"<w:r><w:rPr>{PAL}{kieu}{}</w:rPr><w:t xml:space="preserve">{t}</w:t></w:r>"#, if u { r#"<w:u w:val="single"/>"# } else { "" }); if dung { r(&n.to_string(), true) + &r(sau, false) } else { r(&format!("{n}{sau}"), false) } }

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
            Khoi::Nguyen { xml, .. } if xml == KHUNG_TL => self.o_tra_loi(), Khoi::Nguyen { xml, .. } if xml == KHUNG_TT => self.o += &self.m[7],
            Khoi::Bang(x) | Khoi::Nguyen { xml: x, .. } => { self.o += x }
            Khoi::Doan { t, giua, .. } => { let hinh = chi_hinh(t) && !t.iter().any(|x| x.vat.as_ref().is_some_and(|v| v.noi)); let r = self.chay(cat_trang(t), None); if hinh || *giua { self.p(Pp { giua: true, hong: pp.hong && self.mau == Mau::DeOn, gian: 276, giu: pp.giu, truoc: 60, ..Pp::default() }, &r) } else if pp.treo { self.p(pp, &(TAB.to_string() + &r)) } else { self.p(pp, &r) } }
        }
    }
    /// Dong "Trả lời" kem o vuong cua form. Moi o mot ma doi tuong rieng, khoi trung voi o khac trong file
    fn o_tra_loi(&mut self) {
        static MA: LazyLock<Regex> = re!(r#"_x0000_i\d+|ObjectID="_\d+""#); self.o_tl += 1; let n = self.o_tl;
        let x = MA.replace_all(&self.m[6], |m: &regex::Captures| if m[0].starts_with('O') { format!(r#"ObjectID="_{}""#, 1880000000 + n) } else { format!("_x0000_i{}", 900000 + n) }).into_owned(); self.o += &x
    }
    /// Tu luan: khung hai cot dong cham de lam bai, khong dinh vao bang ngay truoc no. Khung dau dong nen chi dat mot lan
    fn khung_lam(&mut self) { if self.o.ends_with("</w:tbl>") { self.o += r#"<w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="120" w:lineRule="exact"/></w:pPr></w:p>"# } self.o += &self.m[5] }
    fn cau(&mut self, c: Cau) { // NOSONAR: dựng trọn một câu (chữ, công thức, bảng, hình) theo đúng thứ tự
        self.so += 1; let n = self.so; let mut than = c.than; let (mau, on) = (self.mau, self.mau == Mau::DeOn);
        // cau da dung form tu truoc va khong co phuong an go tran: de yen, chi danh so lai
        let nguyen = c.goc.clone().filter(|_| than.iter().skip(1).all(|k| if let Khoi::Doan { t, goc, .. } = k { goc.is_some() && { let mut i = t.iter().skip_while(|x| x.vat.is_none() && x.c.is_whitespace()); !matches!((i.next(), i.next()), (Some(a), Some(b)) if !a.st.b && a.vat.is_none() && matches!(a.c, 'A'..='D' | 'a'..='h') && matches!(b.c, '.' | ')')) } } else { true })); let g = than.iter().position(|k| matches!(k, Khoi::Doan { t, .. } if GIAI.is_match(&chu(t)))); let mut giai = g.map_or(vec![], |g| than.split_off(g));
        let hoa = ['A', 'B', 'C', 'D']; let thg = ['a', 'b', 'c', 'd']; let ds4 = |v: &[Khoi]| (0..3).find_map(|m| tim(v, &thg, m, false, 4)); let tn4 = |v: &[Khoi]| (0..3).find_map(|m| tim(v, &hoa, m, true, 4));
        let co_o = |v: &[Khoi]| v.iter().any(|k| match k { Khoi::Nguyen { tra_loi: true, xml } => xml == KHUNG_TL || xml.contains("<w:numPr>") || xml.contains("Trả lời"), Khoi::Doan { t, .. } => TRA_LOI.is_match(&chu(t)), _ => false }); let co_tl = co_o(&than);
        let loai = c.loai.unwrap_or_else(|| {
            if let Some(h) = c.hong { return if tn4(&than).is_some() { Loai::Tn } else if !h || co_tl { Loai::Tln } else if ds4(&than).is_some() && tim(&than, &['e'], 0, false, 1).is_none() { Loai::Ds } else { Loai::Tl }; }
            if tn4(&than).is_some() { if c.phan != Some(Loai::Tn) { self.bao.doan += 1 } return Loai::Tn; }
            if let Some(x @ (Loai::Tln | Loai::Tl)) = c.phan { return x; }
            let bon = tim(&than, &thg, 0, false, 4).is_some_and(|x| x.len() == 4) && tim(&than, &['e'], 0, false, 1).is_none(); if bon && c.phan == Some(Loai::Ds) { return Loai::Ds; }
            self.bao.doan += 1; if co_tl { Loai::Tln } else if bon { Loai::Ds } else { Loai::Tl } });
        self.bao.dem[loai as usize] += 1;
        if c.dau_lai { let id = 900 + n; self.num += &format!(r#"<w:num w:numId="{id}"><w:abstractNumId w:val="@A@"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num>"#); self.dau_so = id } let so = self.dau_so;
        // tra loi ngan: cau nao chua co dong "Trả lời" thi them o trong ngay sau de, truoc loi giai
        let them_o = loai == Loai::Tln && !co_o(&than) && !co_o(&giai);
        for k in than.iter_mut().chain(&mut giai) { if let Khoi::Bang(x) = k { *x = bang_so_lieu(x, &self.do_, mau) } }
        static CHAM_TAY: LazyLock<Regex> = re!(r"^[\s.…_]*(?:\.{5}|…{2}|_{5})[\s.…_]*$");
        // tu luan chua co loi giai thi co khung lam bai; dong cham go tay thay bang khung. De on: chua hai dong nhap sau o tra loi
        if loai == Loai::Tl { than.retain(|k| !matches!(k, Khoi::Doan { t, .. } if CHAM_TAY.is_match(&chu(t)))) }
        let them_k = loai == Loai::Tl && giai.is_empty() && !than.iter().any(|k| matches!(k, Khoi::Nguyen { xml, tra_loi: true } if xml.contains("<w:tbl")));
        let nhap = if on && loai == Loai::Tln && giai.is_empty() && !than.iter().any(|k| matches!(k, Khoi::Doan { t, .. } if trong(t))) { r#"<w:p><w:pPr><w:spacing w:before="120" w:after="120" w:line="360" w:lineRule="auto"/></w:pPr></w:p>"#.repeat(2) } else { String::new() };
        // tu luan xep hai y mot dong theo form cu thi phai xep lai
        let hai_y = loai == Loai::Tl && than.iter().any(|k| matches!(k, Khoi::Doan { t, .. } if (1..t.len()).any(|j| ('b'..='h').contains(&t[j].c) && t[j].st.b && t[j - 1].c == '\t' && !trong(&t[..j]) && la_nhan(t, j, t[j].c, 1))));
        if let Some(g) = nguyen.filter(|_| !hai_y) {
            let mut x = g.replace("@SO@", &so.to_string());
            // file Format bang ban cu: bo dong cham cuoi cau trac nghiem, bo nen hong duoi dong de cua cau dung sai
            static CHAM: LazyLock<Regex> = re!(r#"<w:tab [^>]*w:leader="dot"[^>]*/>"#); static TAB_CUOI: LazyLock<Regex> = re!(r"<w:r(?: [^>]*)?>(?:<w:rPr>(?:<w:[^>]*/>)*</w:rPr>)?<w:tab/></w:r>(</w:p>)$"); static NEN: LazyLock<Regex> = re!(r#"<w:shd [^>]*w:fill="FEECFA"[^>]*/>"#);
            if loai == Loai::Tn && CHAM.is_match(&x) { x = TAB_CUOI.replace(&CHAM.replace_all(&x, ""), "$1").into_owned() }
            if loai == Loai::Ds { for k in than.iter_mut().skip(c.co_de as usize) { if let Khoi::Doan { goc: Some(g), .. } = k { if NEN.is_match(g) { *g = Rc::new(NEN.replace_all(g, "").into_owned()) } } } }
            if them_o && !x.contains("<w:keepNext") { x = x.replacen("<w:keepLines/>", "<w:keepNext/><w:keepLines/>", 1) } let d = self.danh_dau(&format!("{}_{n}", loai.ma())); let mut k0 = 0; if let Some(Khoi::Doan { t, .. }) = than.first().filter(|_| c.co_de) { self.chu += dem_chu(t); self.vat += t.iter().filter(|x| x.vat.is_some()).count(); k0 = 1 }
            self.o += &x.replacen("</w:pPr>", &format!("</w:pPr>{d}"), 1); for k in &than[k0..] { self.khoi(k, Pp { gian: 276, trai: 992, nguyen: true, ..Pp::default() }) }
            if them_o { self.o_tra_loi() }
            if them_k { self.khung_lam() }
            self.o += &nhap;
            for k in &giai { self.khoi(k, Pp { gian: 276, trai: 992, nguyen: true, ..Pp::default() }) }
            return;
        }
        let cho = match loai { Loai::Tn => tn4(&than), Loai::Ds => ds4(&than), Loai::Tl => tim(&than, &['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'], 1, false, 2), Loai::Tln => None };
        let the = c.loai.map_or(String::new(), |x| format!(" {}", x.the()));
        if cho.is_none() { match loai { Loai::Tn => self.bao.canh.push(format!("Câu {n}{the}: không tìm đủ bốn phương án A. B. C. D.")), Loai::Ds => self.bao.canh.push(format!("Câu {n}{the}: không tìm đủ bốn ý a) b) c) d)")), _ => {} } }
        let (de, mut y, sau) = match cho { Some(x) => tach(than, &x), None => (than, vec![], vec![]) };
        for x in &mut y { hoa_dau(&mut x.t) }
        // tat ca y deu danh dau thi khong phai danh dau dap an
        if y.iter().all(|x| x.dung) { for x in &mut y { x.dung = false } }

        // de
        let hong = mau.hong(loai); let gian = if (loai == Loai::Tln) != (on && matches!(loai, Loai::Ds | Loai::Tl)) { 360 } else { 276 }; let con_sau = !y.is_empty() || !sau.is_empty() || them_o || them_k;
        let truoc = match (loai, mau) { (Loai::Tln, Mau::Sach | Mau::TamDuc) => 120, (Loai::Tn, Mau::TamDuc) => 240, (Loai::Tn, Mau::DeOn) if n == 1 || c.dau_lai => 120, _ => 0 };
        let (dau, them): (Day, &[Khoi]) = match de.first() { Some(Khoi::Doan { t, .. }) if !chi_hinh(t) => (to_nguon(goi_y(cat_trang(t))), &de[1..]), _ => (vec![], &de[..]) };
        let r = self.danh_dau(&format!("{}_{n}", loai.ma())) + &self.chay(&dau, None);
        self.p(Pp { hong, gian, truoc, kieu: true, so, giu: con_sau || !them.is_empty(), tabs: T992, ..Pp::default() }, &r);
        for (i, k) in them.iter().enumerate() { let k = if let Khoi::Doan { t, giua, .. } = k { &Khoi::Doan { t: goi_y(cat_trang(t)), giua: *giua, loai: None, so: None, hong: None, goc: None } } else { k }; self.khoi(k, Pp { hong: hong && loai != Loai::Ds, gian, trai: 992, treo: true, giu: con_sau || i + 1 < them.len(), tabs: T992, ..Pp::default() }) }

        // phuong an, cac y
        let phu = y.iter().any(|x| !x.phu.is_empty()); let sau_con = !sau.is_empty(); let rong: Vec<f64> = y.iter().map(|x| self.do_.day(&x.t) + self.do_.chu(&format!("{}. ", x.nhan), true) * 12.0 + 5.0).collect();
        let nhom = match loai {
            Loai::Tn if y.len() == 4 => { let noi = de.iter().any(|k| matches!(k, Khoi::Doan { t, .. } if t.iter().any(|x| x.vat.as_ref().is_some_and(|v| v.noi)))); if phu || noi { 1 } else if rong[0] < PA_4[0] && rong[1] < PA_4[1] && rong[2] < PA_4[2] && rong[3] < (mau.trang() - 7937.0) / 20.0 - 0.5 { 4 } else if rong[0].max(rong[2]) < PA_2[0] && rong[1].max(rong[3]) < (mau.trang() - 5670.0) / 20.0 - 0.85 { 2 } else { 1 } }
            _ => 1 };          // dung sai, tu luan: moi y mot dong
        let so_y = y.len(); let kieu_y = match (loai, on) { (Loai::Ds, true) => DO_DAM, (Loai::Tl, true) => "", _ => XANH_DAM }; let gian_y = if on && loai != Loai::Tl { 276 } else { 360 }; let hong_y = on && loai == Loai::Tl; let sau_y = if on && loai == Loai::Ds { 160 } else { 0 };
        for (d, v) in y.chunks(nhom).enumerate() {
            let cuoi = (d + 1) * nhom >= so_y; let mut r = String::new();
            for (i, x) in v.iter().enumerate() { if i > 0 { r += TAB } self.chu += 1; r += &nhan_xml(x.nhan, if loai == Loai::Tn { ". " } else { ") " }, x.dung, kieu_y); r += &self.chay(&x.t, None) }
            let co_phu = v.iter().any(|x| !x.phu.is_empty());
            self.p(Pp { hong: hong_y, gian: gian_y, truoc: if loai == Loai::Ds && d == 0 && !on { 240 } else { 0 }, sau: sau_y, trai: if loai == Loai::Tl { 993 } else { 992 }, kieu: loai == Loai::Tn, giu: !cuoi || sau_con || co_phu || them_k, tabs: match nhom { 4 => T4, 2 => T2, _ => "" }, ..Pp::default() }, &r);
            for x in v { for k in &x.phu { self.khoi(k, Pp { hong: hong_y, gian: gian_y, trai: 992, giu: !cuoi || sau_con, ..Pp::default() }) } }
        }
        for (i, k) in sau.iter().enumerate() { self.khoi(k, Pp { hong: hong_y, gian: 276, trai: 992, giu: i + 1 < sau.len(), ..Pp::default() }) }
        if them_o { self.o_tra_loi() }
        if them_k { self.khung_lam() }
        self.o += &nhap;
        for (i, k) in giai.iter().enumerate() { let k = match k { Khoi::Doan { t, giua, .. } if i == 0 => { let s = chu(t); let e = GIAI.find(&s).map_or(0, |m| vt(&s, m.end())); &Khoi::Doan { t: dam(t, 0, e, false), giua: *giua, loai: None, so: None, hong: None, goc: None } } k => k }; self.khoi(k, Pp { gian: 276, trai: 992, ..Pp::default() }) }
    }
    fn tieu_de(&mut self, m: Muc) {
        match m {
            Muc::Chuong(a, b) => self.td_chuong(&a, &b),
            Muc::Bai(n, t) => self.td_bai(&n, &t),
            Muc::Dang(t) => self.td_dang(&t),
            Muc::Phan(a, b) => self.td_phan(&a, &b),
            Muc::PhanThe(..) => unreachable!("dong_bo_phan da doi het"),
            Muc::LyThuyet(v) => self.td_ly(&v),
            Muc::Khac(k) => self.khoi(&k, Pp { gian: 276, nguyen: true, ..Pp::default() }),
            Muc::Cau(c) => self.cau(c),
        }
    }
    fn td_chuong(&mut self, a: &str, b: &str) {
        self.chu += [a, b].iter().map(|x| x.chars().filter(|c| c.is_alphanumeric()).count()).sum::<usize>();
        let x = if self.mau == Mau::DeOn { banner(&self.m[0], "", &[a, b].iter().filter(|x| !x.is_empty()).map(|x| x.to_uppercase()).collect::<Vec<_>>().join(": "), 255.0, 26.0) } else { banner(&self.m[0], &a.to_uppercase(), &b.to_uppercase(), 245.0, 36.0) };
        self.o += &x;
    }
    fn td_bai(&mut self, n: &str, t: &Day) {
        let x = self.m[1].clone(); let c = Cay::doc(&x).unwrap(); let r: Vec<&str> = c.n[1].con.iter().filter(|&&i| c.ten(i) == "w:r").map(|&i| c.tho(c.con(i, "w:rPr").unwrap())).collect(); let q = c.tho(c.con(1, "w:pPr").unwrap());
        static CO: LazyLock<Regex> = re!(r#"<w:(sz|szCs) w:val="64"/>"#); let ca = format!("{}{}", if n.is_empty() { String::new() } else { format!("§{n}: ") }, chu(cat_trang(t)).to_uppercase());
        let co = ((self.mau.trang() / 20.0 - 20.0) / Thuoc::moi("Segoe UI Black").chu(&ca, false).max(0.01)).clamp(22.0, 32.0).floor() * 2.0; let r: Vec<String> = r.iter().map(|x| CO.replace_all(x, |m: &regex::Captures| format!(r#"<w:{} w:val="{co}"/>"#, &m[1])).into_owned()).collect();
        let s = self.chay(cat_trang(t), Some(&r[1])); let so = if n.is_empty() { String::new() } else { format!(r#"<w:r>{}<w:t xml:space="preserve">§{n}: </w:t></w:r>"#, r[0]) }; self.o += &format!("<w:p>{q}{so}{s}</w:p>"); if self.mau != Mau::DeOn { self.o += &self.m[2] }
    }
    fn td_dang(&mut self, t: &Day) {
        let x = self.m[3].clone(); let c = Cay::doc(&x).unwrap(); let q = c.tho(c.con(1, "w:pPr").unwrap()).replacen("<w:spacing ", "<w:keepNext/><w:spacing ", 1); let r = c.tho(c.con(c.con(1, "w:r").unwrap(), "w:rPr").unwrap()); let s = self.chay(cat_trang(t), Some(r)); self.o += &format!("<w:p>{q}{s}</w:p>");
    }
    fn td_phan(&mut self, a: &Day, b: &Day) {
        // thanh cua khuon; chu dai thi thu nho cho gon mot dong. De on: tu phan thu hai sang trang moi
        let on = self.mau == Mau::DeOn; let x = self.m.get(8).unwrap_or(&self.m[3]).clone(); let c = Cay::doc(&x).unwrap(); let run: Vec<usize> = c.n[1].con.iter().copied().filter(|&i| c.ten(i) == "w:r").collect(); let cr = run.iter().copied().find(|&i| c.con(i, "w:t").is_some()).unwrap();
        static MA: LazyLock<Regex> = re!(r#"docPr id="\d+""#); static CO: LazyLock<Regex> = re!(r#"<w:(sz|szCs) w:val="\d+"/>"#); self.phan += 1; let rong = self.do_.chu(&chu(a).to_uppercase(), true) * if on { 1.0 } else { 1.2 }; let co = ((if on { 240.0 } else { self.mau.trang() / 20.0 - 16.0 } / rong.max(0.01)).clamp(9.0, 18.0) * 2.0).floor();
        let q = c.tho(c.con(1, "w:pPr").unwrap()).replacen("/>", if on && self.so > 0 { "/><w:keepNext/><w:pageBreakBefore/>" } else { "/><w:keepNext/>" }, 1).replace(r#"w:before="0""#, r#"w:before="120""#); let hinh: String = run.iter().filter(|&&i| c.con(i, "w:drawing").is_some()).map(|&i| MA.replace(c.tho(i), format!(r#"docPr id="{}""#, 70000 + self.phan)).into_owned()).collect();
        let rp = CO.replace_all(c.tho(c.con(cr, "w:rPr").unwrap()), |m: &regex::Captures| format!(r#"<w:{} w:val="{co}"/>"#, &m[1])).into_owned(); let mut s = self.chay(a, Some(&rp));
        if on && co < 36.0 { s = s.replace("</w:rPr>", &format!(r#"<w:position w:val="{:.0}"/></w:rPr>"#, (36.0 - co) * 0.35)) + r#"<w:r><w:rPr><w:sz w:val="36"/><w:szCs w:val="36"/></w:rPr><w:t xml:space="preserve"> </w:t></w:r>"# } self.o += &format!("<w:p>{q}{hinh}{s}</w:p>");
        if !trong(b) { let s = self.chay(b, None); self.o += &format!(r#"<w:p><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="120" w:after="60" w:line="276" w:lineRule="auto"/></w:pPr>{s}</w:p>"#) }
    }
    fn td_ly(&mut self, v: &[Khoi]) {
        let x = self.m[4].clone(); let c = Cay::doc(&x).unwrap(); let p = c.chau(1).into_iter().find(|&i| c.ten(i) == "w:p").unwrap(); let con = c.n[p].con.clone();
        // doan mau: but, tieu de gach chan, dau hai cham, cac Tab cham
        let run: Vec<usize> = con.iter().copied().filter(|&i| c.ten(i) == "w:r").collect(); let co_chu = |i: usize| c.con(i, "w:t").map(|t| giai(&c.s[c.n[t].mo_het..c.n[t].dong])).unwrap_or_default();
        let td = run.iter().copied().find(|&i| co_chu(i).chars().any(char::is_alphabetic)).unwrap(); let cuoi_td = run.iter().copied().rfind(|&i| co_chu(i).chars().any(char::is_alphabetic)).unwrap();
        let Some(Khoi::Doan { t, .. }) = v.first() else { return }; let mut t = cat_trang(t).to_vec(); while t.last().is_some_and(|x| x.c == ':') { t.pop(); } for x in &mut t { let mut u = x.c.to_uppercase(); if let (Some(c), None) = (u.next(), u.next()) { x.c = c } }
        let s = self.chay(&t, Some(c.tho(c.con(td, "w:rPr").unwrap()))); let mut d = format!("{}{s}", &x[c.n[p].dau..c.n[td].dau]);
        for &i in run.iter().filter(|&&i| i > cuoi_td) { if v.len() == 1 || c.con(i, "w:tab").is_none() { d += c.tho(i) } } d += "</w:p>";
        self.o += &x[..c.n[p].dau]; self.o += &d; for k in &v[1..] { self.khoi(k, Pp { gian: 276, trai: 142, ..Pp::default() }) } if matches!(v.last(), Some(Khoi::Bang(_) | Khoi::Nguyen { .. })) { self.o += "<w:p/>" } self.o += &x[c.n[p].cuoi..];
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
fn banner(x: &str, a: &str, b: &str, rong: f64, lon: f64) -> String {
    let d = Thuoc::moi("Segoe UI Black"); // mau "CHƯƠNG V" co 30 vua kin khung: ten dai hon thi nho lai theo ti le
    let co = |s: &str, rong: f64, goc: f64| ((rong / d.chu(s, false).max(0.01)).min(goc).max(12.0) * 2.0).floor() as u32; let khung = d.chu("CHƯƠNG V", false) * 30.0;
    static HOP: LazyLock<Regex> = re!(r"(?s)<w:txbxContent>.*?</w:txbxContent>"); static CO: LazyLock<Regex> = re!(r#"<w:(sz|szCs) w:val="\d+"/>"#); static CHU: LazyLock<Regex> = re!(r"<w:t(?: [^>]*)?>[^<]*</w:t>"); static GIAN: LazyLock<Regex> = re!(r"<w:spacing [^>]*/>");
    let x = HOP.replace_all(x, |m: &regex::Captures| {
        let la_ten = !m[0].contains("CHƯƠNG V"); let (s, c) = if la_ten { (b, co(b, rong, lon)) } else { (a, co(a, khung, 30.0)) };
        let y = CO.replace_all(&m[0], |k: &regex::Captures| format!(r#"<w:{} w:val="{c}"/>"#, &k[1])); let y = CHU.replace_all(&y, regex::NoExpand(&format!(r#"<w:t xml:space="preserve">{}</w:t>"#, thoat(s)))).into_owned();
        let g = r#"<w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/>"#; if GIAN.is_match(&y) { GIAN.replace(&y, regex::NoExpand(g)).into_owned() } else { y.replacen("<w:pPr>", &format!("<w:pPr>{g}"), 1) }
    }).into_owned();
    x.replace(r#"anchor="t" anchorCtr="0""#, r#"anchor="ctr" anchorCtr="0""#).replace("v-text-anchor:top", "v-text-anchor:middle")
}

/// Ten tam o thanh dau trang cua de on khi file khong ghi ten de
const TEN_TAM: &str = "ĐỀ ÔN TẬP";
/// De on: moi phan dem cau lai tu 1; dau file co thanh ten de va khung thong tin hoc sinh
fn de_on(muc: &mut Vec<Muc>, tt: &str, co_tt: bool, bao: &mut Bao) {
    let n = muc.len(); muc.retain(|m| !matches!(m, Muc::Khac(Khoi::Nguyen { xml, .. }) if xml == KHUNG_TT)); let co_tt = co_tt && muc.len() == n;
    let (mut moi, mut co) = (false, false); for m in muc.iter_mut() { match m { Muc::Phan(..) | Muc::PhanThe(..) => moi = true, Muc::Cau(c) => { if moi && co { c.dau_lai = true } moi = false; co = true } _ => {} } }
    let la_ten = |m: &Muc| matches!(m, Muc::Chuong(..)) || matches!(m, Muc::Khac(Khoi::Nguyen { xml, .. }) if xml.contains("txbxContent"));
    let k = muc.iter().take_while(|m| !matches!(m, Muc::Cau(_))).position(la_ten).unwrap_or_else(|| { muc.insert(0, Muc::Chuong(String::new(), TEN_TAM.into())); bao.canh.push("Không thấy tên đề ở đầu file nên thanh đầu trang đang ghi \"ĐỀ ÔN TẬP\". Hãy sửa lại trong Word, hoặc gõ dòng \"ĐỀ ...\" ở đầu file rồi bấm lại.".into()); 0 });
    if !co_tt { muc.insert(k + 1, Muc::Khac(Khoi::Nguyen { xml: tt.into(), tra_loi: false })) }
}
/// Khuon thu hai, thu ba khong cat lai anh da co trong form.docx: tra ve cac anh phai muon. san: moi anh se co trong file ra
fn anh_khuon(f: &mut Zip, san: &mut HashMap<u32, String>) -> R<Vec<(String, Vec<u8>)>> {
    static ANH: LazyLock<Regex> = re!(r#"Target="(media/[^"]+)""#); let co: Vec<String> = f.file_names().flatten().map(|x| x.to_string()).collect(); let mut g = goi::mo(FORM)?; let mut o: Vec<(String, Vec<u8>)> = vec![];
    for t in co.iter().filter(|t| t.ends_with(".rels")) { for m in ANH.captures_iter(&lay_chu(f, t).ok_or("form hỏng")?) { let a = format!("word/{}", &m[1]); let muon = !co.contains(&a); if o.iter().any(|x| x.0 == a) { continue; }
        let b = lay(if muon { &mut g } else { f }, &a).ok_or("form hỏng")?; san.insert(crc32fast::hash(&b), a.clone()); if muon { o.push((a, b)) } } }
    Ok(o)
}
/// goc: noi dung file .docx (cong thuc nen doi sang MathType truoc, de biet be rong that)
pub fn dung(goc: &[u8], mau: Mau) -> R<(Vec<u8>, Bao)> {
    let mut n = Nhap::moi(goc)?; let xml = lay_chu(&mut n.z, "word/document.xml").ok_or_else(|| Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính"))?; let c = Cay::doc(&xml)?;
    let mut f = goi::mo(mau.khuon())?; let muon = anh_khuon(&mut f, &mut n.san)?; let fx = lay_chu(&mut f, "word/document.xml").unwrap(); let fc = Cay::doc(&fx)?; let than = |c: &Cay| (1..c.n.len()).find(|&i| c.ten(i) == "w:body");
    let fb = than(&fc).unwrap(); let fcon = &fc.n[fb].con; let kieu = doc_kieu(&lay_chu(&mut n.z, "word/styles.xml").unwrap_or_default()); let nx = lay_chu(&mut n.z, "word/numbering.xml").unwrap_or_default(); let so = So::doc(&nx);
    let form = doc_kieu(&lay_chu(&mut f, "word/styles.xml").unwrap()).ten.into_iter().map(|(a, b)| (b, a)).collect();
    // file da qua Format hay soan san tren file mau: dung format dang chon thi cac khoi dung form duoc giu nguyen, khac thi doc lai chu roi xep lai
    let co_form = xml.contains(r#"w:name="_TDE_"#) || (["bài", "dạng"].iter().all(|x| kieu.ten.values().any(|t| t == x)) && xml.contains(r#"w:fill="FEECFA""#)); let cu = if co_form { mau_cua(&xml, &nx) } else { None };
    let mut d = Doc { c: &c, n, kieu, so, la_form: cu == Some(mau), chuyen: cu.is_some_and(|m| m != mau), cu, bo_tt: false, khung: false, co_tt: false, rong: mau.trang() / 20.0 - 1.0, form, mat: 0, truong: 0, bang_cau: 0, thuong: Rc::new(St::default()) }; let mut ds = vec![]; d.khoi(than(&c).ok_or_else(|| Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính"))?, &mut ds, 0)?;
    let tong = dem_khoi(&ds); let (mut muc, bo, bo_vat) = chia(ds, mau);
    if !muc.iter().any(|m| matches!(m, Muc::Cau(_))) { return Err("không thấy câu nào. Mỗi câu phải bắt đầu bằng \"Câu 1:\" hoặc có thẻ [TN], [DS], [TLN], [TL]".into()); }
    let mut v = Viet { do_: Thuoc::moi("Palatino Linotype"), m: fcon[..fcon.len() - 1].iter().map(|&i| fc.tho(i).to_string()).collect(), sect: fc.tho(fcon[fcon.len() - 1]).into(), mau, phan: 0, o: String::new(), o_tl: 0, chu: 0, vat: 0, dau: 0, so: 0, num: String::new(), bao: Bao::default(), dau_so: 16 };
    let dem = |v: &[Muc]| v.iter().map(dem_muc).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)); let doc = dem(&muc);
    if v.m.len() > 9 { v.m[6] = format!("{}{}", v.m[6], v.m[9]) }          // de on: o vuong va dong "Trả lời" la hai khoi
    if mau == Mau::DeOn { de_on(&mut muc, &v.m[7], d.co_tt, &mut v.bao) }
    dong_bo_phan(&mut muc, &mut v.bao); let can = dem(&muc);
    for m in muc { v.tieu_de(m) } v.khung();
    if v.chu < can.0 || v.vat != can.1 || doc.0 + bo < tong.0 || can.1 + bo_vat != tong.1 { return Err(format!("có chỗ chưa đọc được nên dừng lại để không mất nội dung ({}/{}/{} chữ, {}/{}/{} công thức và hình). Hãy gửi file này để sửa", v.chu, can.0, tong.0 - bo.min(tong.0), v.vat, can.1, tong.1 - bo_vat).into()); }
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
    for (t, b) in muon { o.start_file(t, op).map_err(e)?; o.write_all(&b).map_err(|e| e.to_string())? }
    for (t, b) in std::mem::take(&mut n.moi) { o.start_file(t, op).map_err(e)?; o.write_all(&b).map_err(|e| e.to_string())? }
    Ok((o.finish().map_err(e)?.into_inner(), v.bao))
}

#[cfg(test)]
mod thu {
    use super::*;
    fn dung(b: &[u8]) -> R<(Vec<u8>, Bao)> { super::dung(b, Mau::Sach) }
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
    /// XML long nhau qua sau phai bao loi, khong tran stack
    #[test] fn xml_long_qua_sau() {
        let sau = format!("<w:p>{}<w:r><w:t>Câu 1: [TL] Hỏi</w:t></w:r>{}</w:p>", "<w:ins>".repeat(150), "</w:ins>".repeat(150));
        let e = dung(&goi(&[&sau], &[])).unwrap_err(); assert!(e.chu.contains("quá sâu"), "{e}");
    }
    /// N5: chuỗi quan hệ giữa các phần cũng có giới hạn độ sâu
    #[test] fn quan_he_long_qua_sau() {
        let b = goi(&["Câu 1: [TL] Hỏi"], &[]); let mut n = Nhap::moi(&b).unwrap();
        let e = n.phan_sau("word/nhap1.xml", SAU + 1).unwrap_err(); assert_eq!(e.ma, Ma::FileHong); assert!(e.chu.contains("quá sâu"), "{}", e.chu);
    }
    #[test] fn gioi_han_so_phan_va_ngan_sach_nhung() {
        let b = goi(&["Câu 1: [TL] Hỏi"], &[("word/media/a.png", b"anh")]);
        let mut n = Nhap::moi(&b).unwrap(); n.dem = goi::SO_PHAN_TOI_DA;
        let e = n.phan("word/media/a.png").unwrap_err(); assert_eq!(e.ma, Ma::FileHong); assert!(e.chu.contains("quá nhiều phần"), "{}", e.chu);
        let mut n = Nhap::moi(&b).unwrap(); n.ngan = 2;
        let e = n.phan("word/media/a.png").unwrap_err(); assert_eq!(e.ma, Ma::FileHong); assert!(e.chu.contains("quá nhiều dữ liệu"), "{}", e.chu);
    }
    #[test] fn kieu_ct_tra_cuu_nhanh() {
        let (p, e) = doc_kieu_ct(r#"<Types><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="text/xml"/></Types>"#);
        assert_eq!((p.get("word/document.xml").map(String::as_str), e.get("xml").map(String::as_str)), (Some("text/xml"), Some("application/xml")));
    }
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
    #[test] fn the_phan_theo_so_cau() {
        // ten phan tren thanh | cau "Thí sinh trả lời" o dong duoi
        let phan = |b: &[u8]| { let v = chu_ra(b); (0..v.len()).filter(|&i| v[i].to_uppercase().starts_with("PHẦN")).map(|i| v[i].clone() + &v.get(i + 1).filter(|x| x.starts_with("Thí sinh")).map_or(String::new(), |x| format!(" | {x}"))).collect::<Vec<_>>() }; let lam = |v: &[&str]| dung(&goi(v, &[])).unwrap();
        let de = ["[P_TN] 4 điểm", "Câu 1: Hỏi", "A. một B. hai C. ba D. bốn", "Câu 2: Hỏi", "A. một B. hai C. ba D. bốn", "[P_DS] (2 điểm)", "Câu 1: Xét", "a) một", "b) hai", "c) ba", "d) bốn", "[p_tln]", "Tính tổng"]; let mut de = de.to_vec(); de[12] = "Câu 1: Tính tổng"; de.extend(["Câu 2: Tính hiệu", "Câu 3: Tính tích", "[P_TL]: 3 điểm.", "Câu 1: Giải"]);
        let mau = ["PHẦN I: TRẮC NGHIỆM (4 điểm) | Thí sinh trả lời từ câu 1 đến câu 2.", "PHẦN II: ĐÚNG SAI (2 điểm) | Thí sinh trả lời câu 1.", "PHẦN III: TRẢ LỜI NGẮN | Thí sinh trả lời từ câu 1 đến câu 3.", "PHẦN IV: TỰ LUẬN (3 điểm)"];
        let (b, bao) = lam(&de); assert_eq!(phan(&b), mau); assert_eq!((bao.dem, bao.doan, bao.phan), ([2, 1, 3, 1], 0, 0), "{:?}", bao.canh);          // cau khong ghi the lay loai theo phan
        let (b2, bao) = dung(&b).unwrap(); assert_eq!((phan(&b2), bao.phan), (mau.map(String::from).to_vec(), 0)); assert_eq!(chu_ra(&b), chu_ra(&b2));
        // them mot cau vao file da Format roi bam lai: tieu de tu khop
        let them = sua_than(&b, |x| { let i = x.find("PHẦN III:").unwrap(); let d = x[..i].rfind("<w:p>").unwrap(); format!("{}<w:p><w:r><w:t>Câu 2: [DS] Xét thêm</w:t></w:r></w:p>{}{}", &x[..d], ["a) một", "b) hai", "c) ba", "d) bốn"].map(|t| format!("<w:p><w:r><w:t>{t}</w:t></w:r></w:p>")).concat(), &x[d..]) });
        let (b3, bao) = dung(&them).unwrap(); assert_eq!(phan(&b3)[1], "PHẦN II: ĐÚNG SAI (2 điểm) | Thí sinh trả lời từ câu 1 đến câu 2."); assert_eq!((phan(&b3)[2].as_str(), bao.phan), (mau[2], 1));
        // cau khong ghi so: dem lai tu 1 sau moi the phan; so lien mach thi theo so that
        assert_eq!(phan(&lam(&["[P_TLN]", "[TLN] Tính", "[TLN] Tính", "[P_DS]", "[DS] Xét", "a) một", "b) hai", "c) ba", "d) bốn"]).0)[1], "PHẦN II: ĐÚNG SAI | Thí sinh trả lời câu 1.");
        assert_eq!(phan(&lam(&["[P_TLN]", "Câu 1: Tính", "Câu 2: Tính", "[P_TLN] Câu vận dụng", "Câu 3: Tính", "Câu 4: Tính"]).0)[1], "PHẦN I. Câu vận dụng | Thí sinh trả lời từ câu 3 đến câu 4.");
        // chen the vao giua cac phan go tay thi so La Ma danh lai; khong co the thi chi sua so cau
        let tay = ["PHẦN I. Câu trả lời ngắn. Thí sinh trả lời từ câu 1 đến câu 6.", "Câu 1: Tính", "Câu 2: Tính", "[P_DS]", "Câu 1: Xét", "a) một", "b) hai", "c) ba", "d) bốn", "PHẦN II. Tự luận", "Câu 1: Giải"];
        let (b, bao) = lam(&tay); assert_eq!(phan(&b), ["PHẦN I: TRẢ LỜI NGẮN | Thí sinh trả lời từ câu 1 đến câu 2.", "PHẦN II: ĐÚNG SAI | Thí sinh trả lời câu 1.", "PHẦN III: TỰ LUẬN"]); assert_eq!(bao.phan, 2);
        assert_eq!(phan(&lam(&["PHẦN III. Tự luận. Thí sinh trả lời từ câu 1 đến câu 2.", "Câu 1: Giải", "Câu 2: Giải"]).0), ["PHẦN III: TỰ LUẬN | Thí sinh trả lời từ câu 1 đến câu 2."]);
        // the khong co cau nao ben duoi thi nhac
        assert!(lam(&["[P_TLN]", "Câu 1: Tính", "[P_TL]"]).1.canh.iter().any(|x| x.contains("[P_TL]")));
    }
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
    /// Than bai, bo khung de copy o cuoi
    fn than_ra(b: &[u8]) -> String { let x = phan(b, "word/document.xml"); x[..x.find("KHUNG ĐỂ COPY").unwrap()].to_string() }
    fn ra(dong: &[&str]) -> (Vec<String>, String) { let b = dung(&goi(dong, &[])).unwrap().0; (chu_ra(&b), than_ra(&b)) }
    const TO: &str = r#"w:fill="FEECFA""#;
    #[test] fn tu_luan_moi_y_mot_dong() {
        let (v, _) = ra(&["Câu 1: [TL] Tìm x", "a) một  b) hai", "c) ba"]); assert_eq!(v, ["Tìm x", "a) Một", "b) Hai", "c) Ba"]);
        // file da Format bang ban cu: hai y chung mot dong, cach nhau bang Tab
        let nhan = |n: &str| format!(r#"<w:r><w:rPr><w:b/><w:color w:val="0000FF"/></w:rPr><w:t xml:space="preserve">{n}) </w:t></w:r><w:r><w:t>Ý {n}</w:t></w:r>"#); let b = dung(&goi(&["Câu 1: [TL] Tìm x"], &[])).unwrap().0;
        let cu = sua_than(&b, |x| { let i = x.find("KHUNG ĐỂ COPY").unwrap(); let i = x[..i].rfind("<w:p>").unwrap(); format!("{}<w:p>{}<w:r><w:tab/></w:r>{}</w:p>{}", &x[..i], nhan("a"), nhan("b"), &x[i..]) }); assert_eq!(chu_ra(&cu), ["Tìm x", "a) Ý a\tb) Ý b"]); assert_eq!(chu_ra(&dung(&cu).unwrap().0), ["Tìm x", "a) Ý a", "b) Ý b"]);
    }
    /// Sua than bai cua mot file da Format, gia lam file cua ban cu
    fn sua_than(b: &[u8], f: impl Fn(&str) -> String) -> Vec<u8> {
        let mut z = goi::mo(b).unwrap(); let ten: Vec<String> = z.file_names().flatten().map(|x| x.into()).collect(); let mut o = ZipWriter::new(Cursor::new(vec![]));
        for t in ten { let d = lay(&mut z, &t).unwrap(); o.start_file(&t, SimpleFileOptions::default()).unwrap(); o.write_all(&if t == "word/document.xml" { f(std::str::from_utf8(&d).unwrap()).into_bytes() } else { d }).unwrap() } o.finish().unwrap().into_inner()
    }
    #[test] fn o_tra_loi_sau_moi_cau_ngan() {
        let dong = ["Câu 1: [TLN] Tính một", "Câu 2: [TLN] Tính hai", "Lời giải.", "Ta có", "Câu 3: [TLN] Tính ba", "Trả lời: ....", "Câu 4: [TL] Giải"]; let b = dung(&goi(&dong, &[])).unwrap().0; let mong = ["Tính một", "Trả lời: ", "Tính hai", "Trả lời: ", "Lời giải.", "Ta có", "Tính ba", "Trả lời: ", "Giải"];
        assert_eq!(chu_ra(&b), mong); assert!(phan(&b, "word/document.xml").split("KHUNG ĐỂ COPY").nth(1).unwrap().contains("Trả lời"), "khung để copy vẫn còn");
        // moi o mot ma rieng, Word khong lan o nay voi o kia
        let x = phan(&b, "word/document.xml"); let id: Vec<&str> = Regex::new(r#"ShapeID="([^"]+)""#).unwrap().captures_iter(&x).map(|m| m.get(1).unwrap().as_str()).collect(); assert_eq!(id.len(), id.iter().collect::<HashSet<_>>().len(), "{id:?}");
        // Format lai khong them o thu hai; file ban cu chua co o thi them
        assert_eq!(chu_ra(&dung(&b).unwrap().0), mong);
        let a = dung(&goi(&dong[..1], &[])).unwrap().0; let cu = sua_than(&a, |x| { let i = x.find("Trả lời").unwrap(); let (d, c) = (x[..i].rfind("<w:p>").unwrap(), i + x[i..].find("</w:p>").unwrap() + 6); x[..d].to_string() + &x[c..] }); assert_eq!(chu_ra(&cu), ["Tính một"]); assert_eq!(chu_ra(&dung(&cu).unwrap().0), ["Tính một", "Trả lời: "]);
        // da dien dap an thi khong them o trong
        assert_eq!(ra(&["Câu 1: [TLN] Tính", "Trả lời: 5"]).0, ["Tính", "\tTrả lời: 5"]);
    }
    #[test] fn khong_con_dong_cham() {
        let (v, x) = ra(&["Câu 1: [TN] Giá trị bằng", "A. một B. hai C. ba D. năm"]); assert_eq!(v[0], "Giá trị bằng"); assert!(!x.contains(r#"w:leader="dot""#));
        let b = dung(&goi(&["Câu 1: [TN] Giá trị bằng", "A. một B. hai C. ba D. năm"], &[])).unwrap().0;
        let cu = sua_than(&b, |x| x.replacen(r#"<w:tab w:val="left" w:pos="992"/>"#, r#"<w:tab w:val="left" w:pos="992"/><w:tab w:val="left" w:leader="dot" w:pos="11022"/>"#, 1).replacen("Giá trị bằng</w:t></w:r>", r#"Giá trị bằng</w:t></w:r><w:r><w:rPr><w:color w:val="ADADAD"/></w:rPr><w:tab/></w:r>"#, 1)); assert_eq!(chu_ra(&cu)[0], "Giá trị bằng\t");
        let m = dung(&cu).unwrap().0; assert_eq!(chu_ra(&m), v); assert!(!than_ra(&m).contains(r#"w:leader="dot""#));
    }
    const BANG: &str = r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/><w:tblInd w:w="900" w:type="dxa"/><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid><w:gridCol w:w="700"/><w:gridCol w:w="900"/><w:gridCol w:w="1500"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="700" w:type="dxa"/></w:tcPr><w:p><w:pPr><w:ind w:left="300"/><w:jc w:val="center"/></w:pPr><w:r><w:t>Lượng nước tiêu thụ</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>5</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w="1500" w:type="dxa"/><w:vAlign w:val="top"/></w:tcPr><w:p><w:pPr><w:jc w:val="left"/></w:pPr><w:r><w:t>13</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p/></w:tc><w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>10</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;
    const DS: [&str; 7] = ["Câu 1: [DS] Lượng nước như sau:", BANG, "Các khẳng định sau đúng hay sai?", "a) một", "b) hai", "c) ba", "d) bốn"];
    #[test] fn giu_ngoac_khi_xuat_pdf() {
        let anh = |ma: u8| { let mut d = vec![0u8; 50]; d[13] = ma; d[18..31].copy_from_slice(b"Euclid Symbol"); [&[0xd7u8, 0xcd, 0xc6, 0x9a][..], &[0; 36], &28u32.to_le_bytes(), &[0xfb, 2], &d, &[3, 0, 0, 0, 0, 0]].concat() }; let lk = std::str::from_utf8(LK).unwrap().replace("a.png", "a.wmf");
        let (b, _) = dung(&goi(&["Câu 1: [TL] Xem hình", HINH], &[("word/_rels/document.xml.rels", lk.as_bytes()), ("word/media/a.wmf", &anh(1))])).unwrap(); let mut z = goi::mo(&b).unwrap(); let ten: Vec<String> = z.file_names().flatten().filter(|t| t.ends_with(".wmf")).map(|x| x.into()).collect();
        assert!(ten.iter().any(|t| lay(&mut z, t).unwrap() == anh(2)) && !ten.iter().any(|t| lay(&mut z, t).unwrap() == anh(1)), "{ten:?}");
    }
    /// Doan co chu s: (ma XML cua doan, chu)
    fn doan_co(x: &str, s: &str) -> (String, String) { let c = Cay::doc(x).unwrap(); let p = (1..c.n.len()).find(|&i| c.ten(i) == "w:p" && c.tho(i).contains(s)).unwrap_or_else(|| panic!("mất {s}")); (c.tho(p).into(), c.chau(p).into_iter().filter(|&i| c.ten(i) == "w:t").map(|i| giai(&c.s[c.n[i].mo_het..c.n[i].dong])).collect()) }
    #[test] fn tieu_de_phan_la_thanh_cua_mau() {
        const DAI: &str = "PHẦN II. Câu trắc nghiệm đúng sai. Thí sinh trả lời câu 1. Trong mỗi ý a), b), c), d) thí sinh chọn đúng hoặc sai.";
        let goc = goi(&["PHẦN I. Câu trắc nghiệm nhiều lựa chọn (3.0 điểm)", "Câu 1: Hỏi gì?", "A. một B. hai C. ba D. bốn", DAI, "Câu 1: Xét", "a) một", "b) hai", "c) ba", "d) bốn", "TỰ LUẬN", "Câu 1: Tính", "Dạng 1: Tính nhanh", "Câu 2: Tính"], &[]); let b = dung(&goc).unwrap().0;
        let kiem = |b: &[u8]| { let x = than_ra_het(b); for (tim, chu) in [("PHẦN I:", "PHẦN I: TRẮC NGHIỆM (3.0 điểm)"), ("PHẦN II:", "PHẦN II: ĐÚNG SAI"), ("TỰ LUẬN", "TỰ LUẬN")] { let (d, c) = doan_co(&x, tim); assert_eq!(c, chu); assert!(d.contains(r#"<w:pStyle w:val="Dng"/>"#) && d.contains("<w:keepNext/>"), "{d}"); }
            let (d, c) = doan_co(&x, "Thí sinh trả lời"); assert_eq!(c, &DAI[DAI.find("Thí sinh").unwrap()..]); assert!(!d.contains("w:pStyle"), "lời dặn là chữ thường ở dòng dưới"); };
        kiem(&b); let b2 = dung(&b).unwrap().0; kiem(&b2); assert_eq!(chu_ra(&b), chu_ra(&b2));
        // file ban cu: ca tieu de lan loi dan chung mot dong chu dam
        let cu = sua_than(&b, |x| { let i = x.find("PHẦN II:").unwrap(); let d = x[..i].rfind("<w:p>").unwrap(); let j = x.find("Thí sinh trả lời").unwrap(); let c = j + x[j..].find("</w:p>").unwrap(); format!("{}<w:p><w:r><w:t>{DAI}</w:t></w:r>{}", &x[..d], &x[c..]) }); kiem(&dung(&cu).unwrap().0);
    }
    #[test] fn dung_sai_chi_to_dong_de() {
        let (v, x) = ra(&DS); assert_eq!(x.matches(TO).count(), 1); let i = x.find(TO).unwrap(); assert!(x[i..].find("Lượng nước như sau").unwrap() < x[i..].find("</w:p>").unwrap()); assert!(v.contains(&"\tCác khẳng định sau đúng hay sai?".to_string()), "{v:?}");
        assert_eq!(ra(&["Câu 1: [TL] Cho hàm số", "Biết rằng", "a) một", "b) hai"]).1.matches(TO).count(), 2);          // tu luan giu nhu cu
        // file ban cu con to ca dong duoi
        let b = dung(&goi(&DS, &[])).unwrap().0; let cu = sua_than(&b, |x| { let i = x.find("Các khẳng định").unwrap(); let d = x[..i].rfind("<w:keepLines/>").unwrap() + 14; format!(r#"{}<w:shd w:val="clear" w:color="auto" w:fill="FEECFA"/>{}"#, &x[..d], &x[d..]) }); assert_eq!(than_ra(&cu).matches(TO).count(), 2); assert_eq!(than_ra(&dung(&cu).unwrap().0).matches(TO).count(), 1);
    }
    #[test] fn bang_so_lieu_vua_trang() {
        let b = dung(&goi(&DS, &[])).unwrap().0; let kiem = |x: &str| {
            let c = Cay::doc(x).unwrap(); let t = (1..c.n.len()).find(|&i| c.ten(i) == "w:tbl").unwrap(); let q = c.con(t, "w:tblPr").unwrap(); let v = |i: usize, a: &str, k: &str| c.con(i, a).and_then(|y| c.tt(y, k)).unwrap_or_default();
            assert_eq!((v(q, "w:tblW", "w:w"), v(q, "w:tblW", "w:type"), v(q, "w:tblInd", "w:w")), ("9931".into(), "dxa".into(), "988".into())); assert!(c.con(q, "w:tblLayout").is_none() && c.con(q, "w:jc").is_none());
            let g: Vec<f64> = c.n[c.con(t, "w:tblGrid").unwrap()].con.iter().map(|&i| c.tt(i, "w:w").unwrap().parse().unwrap()).collect(); assert_eq!(g.len(), 3); assert!((g[1] - g[2]).abs() < 2.0 && (g.iter().sum::<f64>() - 9931.0).abs() < 4.0, "{g:?}");
            assert!(g[0] / 20.0 > Thuoc::moi("Palatino Linotype").chu("Lượng nước tiêu thụ", false) * 12.0 + 10.8 && g[0] < 4000.0, "{g:?}");
            let o: Vec<(String, String, String, bool)> = c.chau(t).into_iter().filter(|&i| c.ten(i) == "w:tc").map(|i| { let q = c.con(i, "w:tcPr").unwrap(); let p = c.con(c.con(i, "w:p").unwrap(), "w:pPr").unwrap(); (v(q, "w:vAlign", "w:val"), v(p, "w:jc", "w:val"), v(q, "w:tcW", "w:type"), c.con(p, "w:ind").is_some()) }).collect();
            let m = |j: &str| ("center".to_string(), j.to_string(), "pct".to_string(), false); assert_eq!(o, [m("left"), m("center"), m("center"), m("left"), m("center")]); };
        kiem(&than_ra_het(&b)); kiem(&than_ra_het(&dung(&b).unwrap().0)); assert_eq!(chu_ra(&b), chu_ra(&dung(&b).unwrap().0));
        // cau loai nao cung vay, ke ca bang trong loi giai va file ban cu da Format
        for d in [&["Câu 1: [TN] Hỏi", BANG, "A. một B. hai C. ba D. bốn"][..], &["Câu 1: [TLN] Tính", BANG, "Hỏi bao nhiêu?"], &["Câu 1: [TL] Cho", BANG, "a) một", "b) hai"], &["Câu 1: [TL] Cho bảng", "Lời giải.", BANG]] {
            let b = dung(&goi(d, &[])).unwrap().0; kiem(&than_ra_het(&b)); let cu = sua_than(&b, |x| { let (i, j) = (x.find("<w:tbl>").unwrap(), x.find("</w:tbl>").unwrap() + 8); x[..i].to_string() + BANG + &x[j..] }); kiem(&than_ra_het(&dung(&cu).unwrap().0)); }
        // bang chua phuong an, bang ngoai cau hoi, bang co hinh (bang dan trang) de yen
        let y_nguyen = |d: &[&str]| assert!(than_ra_het(&dung(&goi(d, &[])).unwrap().0).contains(r#"<w:gridCol w:w="700"/>"#), "{d:?}"); y_nguyen(&["Câu 1: [TL] Chọn", &BANG.replace("<w:t>5<", "<w:t>A. 5<").replace("<w:t>13<", "<w:t>B. 13<")]); y_nguyen(&[BANG, "Câu 1: [TL] Tính"]);
        let hinh = BANG.replace("<w:t>5</w:t>", "<w:drawing/>"); let mut d = DS; d[1] = &hinh; y_nguyen(&d);
    }
    #[test] fn bang_khong_khoang_trong_cot_dau_dam_co_nen() {
        // o co san khoang cach, o tat dam, o nen khac, o hai manh chu: deu ve mot kieu
        let bang = BANG.replacen(r#"<w:ind w:left="300"/>"#, r#"<w:spacing w:before="120" w:after="160" w:line="360" w:lineRule="auto" w:afterAutospacing="1"/><w:ind w:left="300"/>"#, 1).replacen(r#"<w:tcW w:w="700" w:type="dxa"/>"#, r#"<w:tcW w:w="700" w:type="dxa"/><w:shd w:val="clear" w:color="auto" w:fill="FF0000"/>"#, 1)
            .replacen("<w:r><w:t>Lượng nước tiêu thụ</w:t></w:r>", r#"<w:r><w:rPr><w:b w:val="0"/><w:i/></w:rPr><w:t xml:space="preserve">Lượng nước </w:t></w:r><w:r><w:t>tiêu thụ</w:t></w:r>"#, 1).replacen("<w:tc><w:p/></w:tc>", "<w:tc><w:p><w:r><w:t>Số hộ</w:t></w:r></w:p></w:tc>", 1);
        let bang = bang.replacen("</w:tblPr>", r#"<w:tblCellMar><w:top w:w="80" w:type="dxa"/><w:bottom w:w="80" w:type="dxa"/></w:tblCellMar></w:tblPr>"#, 1);
        let mut d = DS; d[1] = &bang; let b = dung(&goi(&d, &[])).unwrap().0; let kiem = |x: &str| { assert!(!x[x.find("<w:tbl>").unwrap()..x.find("</w:tbl>").unwrap()].contains("w:tblCellMar"));
            let c = Cay::doc(x).unwrap(); let t = (1..c.n.len()).find(|&i| c.ten(i) == "w:tbl").unwrap(); let o: Vec<usize> = c.chau(t).into_iter().filter(|&i| c.ten(i) == "w:tc").collect(); assert_eq!(o.len(), 5);
            for (k, &i) in o.iter().enumerate() { let dau = k == 0 || k == 3;
                let nen = c.con(c.con(i, "w:tcPr").unwrap(), "w:shd").and_then(|y| c.tt(y, "w:fill")); assert_eq!(nen.as_deref(), dau.then_some(NEN_COT), "ô {k}");
                for j in c.chau(i) { match c.ten(j) {
                    "w:p" => { let q = c.con(j, "w:pPr").unwrap(); let g: Vec<&str> = c.n[q].con.iter().filter(|&&y| c.ten(y) == "w:spacing").map(|&y| c.tho(y)).collect(); assert_eq!(g, [KHIT], "ô {k}") }
                    "w:r" => { let q = c.con(j, "w:rPr").unwrap(); let v: Vec<&str> = c.n[q].con.iter().map(|&y| c.ten(y)).collect(); assert_eq!(bat(&c, q, "w:b"), dau, "ô {k}"); assert_eq!(v.iter().filter(|t| **t == "w:b").count(), dau as usize); if let Some(n) = v.iter().position(|t| *t == "w:i") { assert!(v.iter().position(|t| *t == "w:b").unwrap() < n) } } _ => {} } } }
            // cot dau vua du chu dam
            let g: f64 = c.tt(c.n[c.con(t, "w:tblGrid").unwrap()].con[0], "w:w").unwrap().parse().unwrap(); assert!(g / 20.0 > Thuoc::moi("Palatino Linotype").chu("Lượng nước tiêu thụ", true) * 12.0 + 10.8); };
        kiem(&than_ra_het(&b)); kiem(&than_ra_het(&dung(&b).unwrap().0));
    }
    #[test] fn bang_cac_dong_cao_bang_nhau() {
        // dong co ngoac cao 22 pt, dong so cao 13 pt, dong chi co chu, dong dat san chieu cao cung: deu ve mot chieu cao, du cho dong cao nhat
        let ct = |c: &str, p: i32| format!(r#"<w:r><w:rPr><w:position w:val="{p}"/></w:rPr><w:object><v:shape style="width:34pt;height:{c}pt"/></w:object></w:r>"#);
        let hang = |pr: &str, a: &str, b: &str| format!("<w:tr>{pr}<w:tc><w:p><w:r><w:t>{a}</w:t></w:r></w:p></w:tc><w:tc><w:p>{b}</w:p></w:tc></w:tr>"); let chu = |s: &str| format!("<w:r><w:t>{s}</w:t></w:r>");
        let bang = |h: &[String]| format!("<w:tbl><w:tblPr/><w:tblGrid><w:gridCol/><w:gridCol/></w:tblGrid>{}</w:tbl>", h.concat());
        let cao = |x: &str| -> Vec<Option<(f64, String)>> { let c = Cay::doc(x).unwrap(); let t = (1..c.n.len()).find(|&i| c.ten(i) == "w:tbl").unwrap(); c.n[t].con.iter().copied().filter(|&i| c.ten(i) == "w:tr").map(|h| { assert!(c.n[h].con.iter().filter(|&&i| c.ten(i) == "w:trPr").count() < 2); let v: Vec<usize> = c.chau(h).into_iter().filter(|&i| c.ten(i) == "w:trHeight").collect(); assert!(v.len() < 2); v.first().map(|&y| (c.tt(y, "w:val").unwrap().parse().unwrap(), c.tt(y, "w:hRule").unwrap())) }).collect() };
        let lam = |b: &str| { let b = dung(&goi(&["Câu 1: [TN] Hỏi", b, "A. một B. hai C. ba D. bốn"], &[])).unwrap().0; let x = than_ra_het(&b); assert_eq!(cao(&x), cao(&than_ra_het(&dung(&b).unwrap().0)), "chạy lại phải y nguyên"); assert!(x.contains(r#"<w:jc w:val="left"/>"#), "cột đầu canh trái"); cao(&x) };
        let v = lam(&bang(&[hang("<w:trPr><w:cantSplit/></w:trPr>", "Thời gian", &ct("22", -16)), hang("", "Số học sinh", &ct("13", -4)), hang(r#"<w:trPr><w:trHeight w:val="900" w:hRule="exact"/></w:trPr>"#, "Tỉ lệ", &chu("5")), hang("<w:trPr/>", "Tổng", &chu("9"))]));
        let m = v[0].clone().unwrap(); assert!(m.1 == "atLeast" && (26.2 * 20.0 - 1.0..28.0 * 20.0).contains(&m.0), "{m:?}"); assert!(v.len() == 4 && v.iter().all(|x| x.as_ref() == Some(&m)), "{v:?}");
        // mot dong chu rat dai thi chi dong do cao, cac dong con lai van deu nhau
        let v = lam(&bang(&[hang("", "Thời gian", &ct("22", -16)), hang("", "Số học sinh", &chu("5")), hang("", "Ghi chú", &chu(&"rất dài ".repeat(120)))])); assert!(v[0].is_some() && v[0] == v[1] && v[2].is_none(), "{v:?}");
    }
    #[test] fn bang_doc_tieu_de_o_dong_dau() {
        let o = |t: &str| format!("<w:tc><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:tc>"); let hang = |v: [&str; 3]| format!("<w:tr>{}</w:tr>", v.map(o).concat());
        let bang = format!("<w:tbl><w:tblPr/><w:tblGrid><w:gridCol/><w:gridCol/><w:gridCol/></w:tblGrid>{}</w:tbl>", [["Nhóm", "Tần số", "Tích lũy"], ["1", "5", "5"], ["2", "7", "12"], ["3", "8", "20"]].map(hang).concat());
        let xem = |m: Mau| { let x = than_ra_het(&super::dung(&goi(&["Câu 1: [TL] Cho", &bang], &[]), m).unwrap().0); let i = x.find("Nhóm").unwrap(); x[x[..i].rfind("<w:tbl>").unwrap()..i + x[i..].find("</w:tbl>").unwrap()].to_string() };
        let x = xem(Mau::Sach); assert_eq!((x.matches(NEN_COT).count(), x.matches("<w:b/>").count(), x.matches(r#"<w:jc w:val="left"/>"#).count()), (3, 3, 0)); assert!(x.contains(r#"w:type="dxa"/><w:jc w:val="center"/>"#), "bảng dọc đứng giữa: {x}");
        assert_eq!((xem(Mau::TamDuc), xem(Mau::DeOn)), (x.clone(), x), "ba loại format chung một kiểu bảng");
    }
    /// Vien mau, vien day, vien rieng tung o cua file goc deu ve mot kieu; duong cheo trong o va bang co y khong ke vien thi giu
    #[test] fn bang_mot_khung() {
        let vien = |m: &str, day: u8| ["top", "left", "bottom", "right", "insideH", "insideV"].map(|k| format!(r#"<w:{k} w:val="{}" w:sz="{day}" w:space="0" w:color="{m}"/>"#, if day == 0 { "none" } else { "double" })).concat();
        let bang = |tb: &str, o: &str| { let hang = |a: &str, b: &str| format!("<w:tr><w:tblPrEx><w:tblBorders>{tb}</w:tblBorders><w:jc w:val=\"center\"/></w:tblPrEx><w:trPr><w:tblCellSpacing w:w=\"15\" w:type=\"dxa\"/><w:jc w:val=\"center\"/></w:trPr>{}</w:tr>", [a, b, b].map(|t| format!("<w:tc><w:tcPr>{o}</w:tcPr><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:tc>")).concat()); format!("<w:tbl><w:tblPr><w:tblBorders>{tb}</w:tblBorders></w:tblPr><w:tblGrid><w:gridCol/><w:gridCol/><w:gridCol/></w:tblGrid>{}{}</w:tbl>", hang("Thời gian", "5"), hang("Số học sinh", "7")) };
        let lam = |b: &str, m: Mau| { let x = than_ra_het(&super::dung(&goi(&["Câu 1: [TL] Cho", b], &[]), m).unwrap().0); let i = x.find("Thời gian").unwrap(); x[x[..i].rfind("<w:tbl>").unwrap()..i + x[i..].find("</w:tbl>").unwrap()].to_string() };
        let chuan = lam(&bang("", ""), Mau::Sach); assert!(!chuan.contains("tblCellSpacing") && !chuan[..chuan.find("<w:tc>").unwrap()].contains("w:jc"), "căn giữa ghi ở từng dòng làm bảng lệch lề chữ: {chuan}"); assert_eq!((chuan.matches(VIEN).count(), chuan.matches(NEN_COT).count()), (1, 2), "{chuan}");
        let kieu = |x: &str| Regex::new(r#" w:w="\d+""#).unwrap().replace_all(x, "").into_owned();   // kho giay moi loai rong khac nhau
        for m in Mau::HET { let rieng = lam(&bang("", ""), m); assert_eq!(kieu(&rieng), kieu(&chuan), "{m:?}"); for b in [bang(&vien("7030A0", 4), ""), bang("", &format!(r#"<w:tcBorders>{}</w:tcBorders><w:shd w:val="clear" w:color="auto" w:fill="B4C6E7"/>"#, vien("FF0000", 12))), bang(&vien("auto", 0), &format!("<w:tcBorders>{}</w:tcBorders>", vien("000000", 8)))] { assert_eq!(lam(&b, m), rieng, "{m:?}: {b}") } }
        let x = lam(&bang(&vien("auto", 4), &format!(r#"<w:tcBorders>{}<w:tl2br w:val="single" w:sz="4"/></w:tcBorders>"#, vien("FF0000", 12))), Mau::Sach); assert_eq!((x.matches("w:tl2br").count(), x.matches("FF0000").count()), (6, 0));
        let x = lam(&bang(&vien("auto", 0), ""), Mau::Sach); assert!(!x.contains(VIEN), "bảng cố ý không kẻ viền");
    }
    const DE: [&str; 21] = ["PHẦN I. Trắc nghiệm nhiều lựa chọn", "Câu 1: Hỏi", "A. một B. hai C. ba D. bốn", "Câu 2: Hỏi nữa", "A. một B. hai C. ba D. bốn", "PHẦN II. Đúng sai", "Câu 1: Xét", "a) một", "b) hai", "c) ba", "d) bốn", "PHẦN III. Trả lời ngắn", "Câu 1: Tính tổng", "Câu 2: Tính tích", "PHẦN IV. Tự luận", "Câu 1: Giải bài", "a) phần đầu", "b) phần sau", "Câu 2: Chứng minh rằng", "Lời giải.", "Ta có điều cần tìm"];
    fn xep(m: Mau) -> Vec<u8> { super::dung(&goi(&DE, &[]), m).unwrap().0 }
    /// Kieu danh so "Câu n" cua khuon con nguyen trong file ra
    #[test] fn moi_mau_mot_kieu() {
        for m in Mau::HET { let b = xep(m); let x = than_ra_het(&b); assert_eq!(mau_cua(&x, &phan(&b, "word/numbering.xml")), Some(m)); assert_eq!(Mau::doc(m.ma()), Some(m)); Cay::doc(&x).unwrap(); let t = than_ra(&b);
            // de cua DS va TL co nen hong; de on co them TLN, va ca cac y a) b) cua TL
            assert_eq!(t.matches(TO).count(), if m == Mau::DeOn { 1 + 2 + 2 + 2 } else { 1 + 2 }, "{m:?}"); assert_eq!(t.matches("Trả lời").count(), 2, "{m:?}: ô trả lời sau mỗi câu ngắn");
            assert_eq!(t.matches("_TDE_TL_").count(), 2); let sau = |s: &str| { let i = t.find(s).unwrap(); let j = t[i..].find("_TDE_").map_or(t.len(), |j| i + j); t[i..j].contains("<w:tbl>") }; assert!(sau("Phần sau"), "{m:?}: tự luận có khung dòng chấm"); assert!(!sau("Chứng minh rằng"), "{m:?}: có lời giải rồi thì không kẻ khung");
            let do_ = |n: char| t.matches(&nhan_xml(n, ") ", false, DO_DAM)).count(); assert_eq!((t.matches("pageBreakBefore").count(), ['a', 'b', 'c', 'd'].map(do_)), if m == Mau::DeOn { (4, [1; 4]) } else { (1, [0; 4]) }, "{m:?} (tính cả tiêu đề trang khung để copy)"); }
        assert_eq!(Mau::doc("DE-ON"), Some(Mau::DeOn)); assert_eq!(Mau::doc("gi-do"), None);
    }
    /// Moi quan he trong file ra phai co phan that, ke ca anh muon cua form.docx
    #[test] fn khong_thieu_anh() { for m in Mau::HET { let b = xep(m); let mut z = goi::mo(&b).unwrap(); let ten: Vec<String> = z.file_names().flatten().map(|x| x.to_string()).collect(); assert_eq!(ten.len(), ten.iter().collect::<HashSet<_>>().len());
        for r in ten.iter().filter(|t| t.ends_with(".rels") && t.starts_with("word/")) { for d in Regex::new(r#"Target="(media/[^"]+|embeddings/[^"]+|[a-z]+\d*\.xml)""#).unwrap().captures_iter(&lay_chu(&mut z, r).unwrap()) { assert!(ten.contains(&format!("word/{}", &d[1])), "{m:?} {r} {}", &d[1]) } } } }
    /// Lam lai cung mau: khong doi gi. Doi sang mau khac roi doi ve: nhu lam thang tu file goc
    #[test] fn doi_mau_qua_lai() {
        let than = |b: &[u8]| Regex::new(r#" ?(?:w:id|ShapeID|ObjectID|id|r:id|r:embed|o:spid|spid)="[^"]*""#).unwrap().replace_all(&than_ra_het(b), "").into_owned();
        for a in Mau::HET { let goc = xep(a); assert_eq!(chu_ra(&super::dung(&goc, a).unwrap().0), chu_ra(&goc), "{a:?} hai lần"); assert_eq!(than(&super::dung(&goc, a).unwrap().0).len(), than(&goc).len(), "{a:?} hai lần");
            for b in Mau::HET { if a != b { let (x, bao) = super::dung(&goc, b).unwrap(); assert_eq!(chu_ra(&x), chu_ra(&xep(b)), "{a:?} sang {b:?}"); assert_eq!(bao.dem, [2, 1, 2, 2]); assert_eq!(than(&x), than(&xep(b)), "{a:?} sang {b:?}"); } } }
    }
    #[test] fn de_on_dau_trang() {
        let ten = |v: &[&str]| { let (b, bao) = super::dung(&goi(v, &[]), Mau::DeOn).unwrap(); let x = than_ra_het(&b); let c = Cay::doc(&x).unwrap(); let i = (1..c.n.len()).find(|&i| c.ten(i) == "w:txbxContent").unwrap(); (c.chau(i).into_iter().filter(|&i| c.ten(i) == "w:t").map(|i| giai(&c.s[c.n[i].mo_het..c.n[i].dong])).collect::<String>(), bao.canh.len(), b) };
        let (t, n, b) = ten(&["Đề ôn tập cuối kì 1", "Câu 1: [TL] Tính"]); assert_eq!((t.as_str(), n), ("ĐỀ ÔN TẬP CUỐI KÌ 1", 0)); assert_eq!(super::dung(&b, Mau::DeOn).unwrap().0.len() / 1000, b.len() / 1000);
        assert_eq!(ten(&["[CHƯƠNG] 1 | Hàm số", "Câu 1: [TL] Tính"]).0, "CHƯƠNG 1: HÀM SỐ"); let (t, n, _) = ten(&["Câu 1: [TL] Tính"]); assert_eq!((t.as_str(), n), ("ĐỀ ÔN TẬP", 1), "không có tên đề thì nhắc");
    }
    /// Thanh dau trang ghi "ĐỀ SỐ 2" (khong phai "CHƯƠNG ...") va khung thong tin hoc sinh: doi format khong duoc mat
    #[test] fn doi_mau_giu_dau_de() {
        let ghep = |m: Mau| { let b = super::dung(&goi(&["[CHƯƠNG] ĐỀ SỐ 2 | Ôn tập cuối HK I", "Câu 1: [TL] Tính"], &[]), m).unwrap().0; if m == Mau::DeOn { return b; } let k = phan(m.khuon(), "word/document.xml"); let kc = Cay::doc(&k).unwrap(); let than = |c: &Cay| (1..c.n.len()).find(|&i| c.ten(i) == "w:body").unwrap(); let tt = kc.tho(kc.n[than(&kc)].con[7]).to_string();
            let x = than_ra_het(&b); let c = Cay::doc(&x).unwrap(); let i = c.n[c.n[than(&c)].con[0]].cuoi; let moi = format!("{}{tt}{}", &x[..i], &x[i..]); let mut z = goi::mo(&b).unwrap(); let mut o = ZipWriter::new(Cursor::new(vec![])); let ten: Vec<String> = z.file_names().flatten().map(|x| x.to_string()).collect();
            for t in ten { o.start_file(&t, SimpleFileOptions::default()).unwrap(); let d = if t == "word/document.xml" { moi.clone().into_bytes() } else { lay(&mut z, &t).unwrap() }; o.write_all(&d).unwrap() } o.finish().unwrap().into_inner() };
        let xem = |b: &[u8]| { let x = than_ra_het(b); let c = Cay::doc(&x).unwrap(); let mut n = Nhap::moi(b).unwrap(); let het = x.find("KHUNG ĐỂ COPY").unwrap(); let hop: Vec<String> = (1..c.n.len()).filter(|&i| c.ten(i) == "wps:txbx").map(|i| c.chau(i).into_iter().filter(|&i| c.ten(i) == "w:t").map(|i| giai(&c.s[c.n[i].mo_het..c.n[i].dong])).collect()).collect();
            (hop, (1..c.n.len()).filter(|&i| c.ten(i) == "a:blip" && c.n[i].dau < het).filter_map(|i| c.tt(i, "r:embed")).filter_map(|id| n.ma_anh(&id)).filter(|m| Some(m) == TRANG_TRI.last()).count()) };
        for a in Mau::HET { let goc = ghep(a); for b in Mau::HET { let (h, n) = xem(&super::dung(&goc, b).unwrap().0); let mut can = if b == Mau::DeOn { vec!["ĐỀ SỐ 2: ÔN TẬP CUỐI HK I"] } else { vec!["ÔN TẬP CUỐI HK I", "ĐỀ SỐ 2"] }; let mut h = h; h.sort(); can.sort(); assert_eq!((h, n), (can.into_iter().map(String::from).collect(), (a != Mau::DeOn || b == Mau::DeOn) as usize), "{a:?} sang {b:?}"); } }
    }
    #[test] fn ten_phan_ngan() {
        let ngan = |s: &str| ten_ngan(&s.chars().map(|c| Tok { c, st: Rc::new(St::default()), vat: None }).collect::<Day>());
        assert_eq!(ngan("Phần 1. Câu trắc nghiệm nhiều phương án chọn.").as_deref(), Some("PHẦN 1: TRẮC NGHIỆM")); assert_eq!(ngan("PHẦN I. TRẮC NGHIỆM NHIỀU PHƯƠNG ÁN LỰA CHỌN (3,0 điểm)").as_deref(), Some("PHẦN I: TRẮC NGHIỆM (3,0 điểm)")); assert_eq!(ngan("Phần 4. Câu vận dụng tự luận"), None);
    }
    fn than_ra_het(b: &[u8]) -> String { phan(b, "word/document.xml") }
}
