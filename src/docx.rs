//! Tim moi loai cong thuc trong file Word va ghep ket qua vao ban moi.
use crate::{goi::{self, ds_rels, duong, lay, ten_rels, Rel}, mt::{self, Anh}, kieu::{do_dai, Kieu}, mtef, loi::{Loi, Ma}, ngoac::{self, Mau}, xml::{self, ap_dung, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{collections::{HashMap, HashSet}, fs, io::{Cursor, Read, Write}, path::Path};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

type R<T> = Result<T, Loi>;
const RT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const KHUNG: &str = r##"<v:shapetype id="_x0000_t75" coordsize="21600,21600" o:spt="75" o:preferrelative="t" path="m@4@5l@4@11@9@11@9@5xe" filled="f" stroked="f"><v:stroke joinstyle="miter"/><v:formulas><v:f eqn="if lineDrawn pixelLineWidth 0"/><v:f eqn="sum @0 1 0"/><v:f eqn="sum 0 0 @1"/><v:f eqn="prod @2 1 2"/><v:f eqn="prod @3 21600 pixelWidth"/><v:f eqn="prod @3 21600 pixelHeight"/><v:f eqn="sum @0 0 1"/><v:f eqn="prod @6 1 2"/><v:f eqn="prod @7 21600 pixelWidth"/><v:f eqn="sum @8 21600 0"/><v:f eqn="prod @7 21600 pixelHeight"/><v:f eqn="sum @10 21600 0"/></v:formulas><v:path o:extrusionok="f" gradientshapeok="t" o:connecttype="rect"/><o:lock v:ext="edit" aspectratio="t"/></v:shapetype>"##;

#[derive(Default)]
pub struct Dem { pub tex: usize, pub eq: usize, pub cu: usize, pub mt: usize, pub san: usize, /// ky tu trong than bai, tinh ca dau cach, khong tinh cong thuc
    pub chu: usize, pub loi: Vec<String>, /// cong thuc rong hon dong: (chu gan do, rong, dong rong) theo pt
    pub tran: Vec<(String, f64, f64)>, /// so anh cong thuc ma Word xuat PDF se mat ngoac
    pub mat_ngoac: usize, /// so trong tieu de phan da doi thanh chu thuong
    pub so: usize, /// bang TeX da doi thanh bang Word, va bang khong doc duoc
    pub bang: usize, pub bang_loi: Vec<String> }

enum Cho {
    /// TeX: cac doan bi xoa (doan dau la noi chen cong thuc, doan sau thay bang chu kem theo), rPr cua run chua no, the mo cua cac w:t bi cat
    Tex { chu: String, xoa: Vec<Sua>, rpr: String, tag: String, mo_t: Vec<(usize, usize)> },
    /// None: cong thuc ke tiep; Some: doan chu Word
    Omml { chu: String, a: usize, b: usize, manh: Vec<Option<String>>, rpr: String },
    Ole { obj: usize },
}
/// ti: phong anh theo co chu Word (1 = co 12)
struct Viec { cho: Cho, mtef: Vec<Vec<u8>>, ti: f64 }
struct Phan { ten: String, xml: String, rels: String, viec: Vec<Viec>, giua: Vec<(usize, String)>, /// xml da khac file goc: phai ghi du khong co cong thuc nao
    doi: bool }

pub struct TaiLieu { theo: bool, goc: Vec<u8>, phan: Vec<Phan>, pub dem: Dem }

fn hong() -> Loi { Loi::moi(Ma::FileHong, "file hỏng") }
fn mtef_ole(b: &[u8]) -> R<Vec<u8>> {
    let mut f = cfb::CompoundFile::open(Cursor::new(b)).map_err(|e| e.to_string())?;
    let mut v = vec![]; f.open_stream("/Equation Native").map_err(|_| "không có mã công thức bên trong")?.read_to_end(&mut v).map_err(|e| e.to_string())?;
    if v.len() < 28 { return Err("mã công thức cụt".into()); }
    let h = u16::from_le_bytes([v[0], v[1]]) as usize; let n = u32::from_le_bytes([v[8], v[9], v[10], v[11]]) as usize;
    let m = v.get(h..).ok_or("mã công thức cụt")?; let m = if n > 0 && n <= m.len() { &m[..n] } else { m };
    if m.is_empty() { return Err("công thức rỗng".into()); }
    Ok(m.to_vec())
}
fn goi_ole(m: &[u8]) -> R<Vec<u8>> {
    let e = |e: std::io::Error| e.to_string();
    let mut f = cfb::CompoundFile::create_with_version(cfb::Version::V3, Cursor::new(vec![])).map_err(e)?;
    f.set_storage_clsid("/", "0002ce03-0000-0000-c000-000000000046".parse().unwrap()).map_err(e)?;
    let mut en = vec![28, 0, 0, 0, 2, 0, 0x7e, 0xc2]; en.extend((m.len() as u32).to_le_bytes()); en.extend([0; 16]); en.extend(m);
    for (t, d) in [("/\u{1}Ole", &include_bytes!("../khuon/ole.bin")[..]), ("/\u{1}CompObj", include_bytes!("../khuon/compobj.bin")), ("/\u{3}ObjInfo", include_bytes!("../khuon/objinfo.bin")), ("/Equation Native", &en)] {
        f.create_stream(t).map_err(e)?.write_all(d).map_err(e)?;
    }
    f.flush().map_err(e)?; Ok(f.into_inner().into_inner())
}

/// Doi mau cong thuc theo mau chu Word
fn to(m: Vec<u8>, c: Mau) -> Vec<u8> { ngoac::dat_mau(&m, c).unwrap_or(m) }
/// Be rong that (pt) cua anh WMF
fn rong_anh(b: &[u8]) -> Option<f64> { let g = |i: usize| b.get(i..i + 2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f64); if b.len() < 40 || b[..4] != [0xd7, 0xcd, 0xc6, 0x9a] { return None; } let d = g(14)?; (d > 0.0).then_some((g(10)? - g(6)?) / d * 72.0) }
/// Chu gan doi tuong i nhat, de nguoi dung tim ra cho do
fn gan_do(c: &Cay, i: usize) -> String {
    let mut p = c.to_tien(i, "w:p").unwrap_or(0);
    while p > 0 { if c.ten(p) == "w:p" { let t: String = c.chau(p).into_iter().filter(|&x| c.ten(x) == "w:t").map(|x| xml::giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect(); let t = t.split_whitespace().collect::<Vec<_>>().join(" "); if t.chars().filter(|x| x.is_alphanumeric()).count() > 3 { return if t.chars().count() > 45 { t.chars().take(45).collect::<String>() + "..." } else { t }; } } p -= 1 }
    String::new()
}

/// Chay f tren nhieu nhan (toi da 6), giu nguyen thu tu
fn song_song<T: Sync, U: Send>(v: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let n = std::thread::available_parallelism().map_or(2, |x| x.get() / 2).clamp(1, 6);
    std::thread::scope(|s| { let h: Vec<_> = v.chunks(v.len().div_ceil(n).max(1)).map(|c| s.spawn(|| c.iter().map(&f).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|x| x.join().unwrap()).collect() })
}
/// '\0' la Tab hay hinh chen giua dong: voi dau $ thi cung nhu khoang trang
fn trang(c: char) -> bool { c.is_whitespace() || c == '\0' }
/// Dau $ la tien (100$ hoặc 200$; $5 và $7) chu khong phai cong thuc. Chi nhan khi doan giua khong co dau hieu toan
fn la_tien(s: &str, a: usize, z: usize) -> bool {
    let g = &s[a + 1..z - 1]; if g.contains(['\\', '^', '_']) { return false; }
    let co_tu = g.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() > 1) && !g.contains(['=', '<', '>', '+']);
    let so = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit()); let truoc = &s[..a];
    // 100$ ...   |   100 $ ...
    if so(truoc.chars().next_back()) && g.starts_with(|c: char| trang(c) || ",.;:)".contains(c)) { return true; }
    if so(truoc.trim_end_matches(trang).chars().next_back()) && g.starts_with(trang) && co_tu { return true; }
    // $5 và $7
    so(g.chars().next()) && g.ends_with(trang) && co_tu
}
/// Moi gia tri nam trong dau nhay kep. Do mot lan roi tra bang: do lai ca file cho tung lien ket thi file lon rat cham
fn trong_nhay(x: &str) -> HashSet<&str> { static RE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r#""([^"<]*)""#).unwrap()); RE.captures_iter(x).map(|m| m.get(1).unwrap().as_str()).collect() }
fn re_tex() -> &'static Regex { static RE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(?s)\$\$(.+?)\$\$|\$([^$]+)\$|\\\[(.+?)\\\]|\\\((.+?)\\\)").unwrap()); &RE }

struct OleCtx<'a, 'b> { ten: &'a str, z: &'a mut goi::Zip<'b>, rl: &'a HashMap<String, Rel>, ki: &'a Kieu, theo: Option<&'a Kieu>, dem: &'a mut Dem, viec: &'a mut Vec<Viec> }
fn doc_ole(c: &Cay, i: usize, muc: &[usize], ctx: &mut OleCtx) -> R<()> {
    let OleCtx { ten, z, rl, ki, theo, dem, viec } = ctx;
    let Some(o) = c.con(i, "o:OLEObject") else { return Ok(()) }; let id = c.tt(o, "ProgID").unwrap_or_default();
    if !id.starts_with("Equation") || c.con(i, "v:shape").is_none() { return Ok(()); }
    let r = c.tt(o, "r:id").and_then(|r| rl.get(&r)).ok_or(Loi::from("mất liên kết")).and_then(|x| lay(z, &duong(ten, &x.dich)).ok_or("mất dữ liệu".into())).and_then(|b| mtef_ole(&b));
    let kho = c.con(i, "v:shape").and_then(|s| c.tt(s, "style")).unwrap_or_default(); let rong = do_dai(&kho, "width");
    if ten.starts_with("word/document") { if let (Some(w), Some(d)) = (rong, ki.rong_dong(c, i, muc)) { if w > d + 4.0 { dem.tran.push((gan_do(c, i), w, d)) } } }
    let anh = c.con(i, "v:shape").and_then(|s| c.con(s, "v:imagedata")).and_then(|x| c.tt(x, "r:id")).and_then(|r| rl.get(&r)).and_then(|x| lay(z, &duong(ten, &x.dich)));
    // o vuong de dien dap an: khong co chu nao de doi font, ve lai chi lam sai co
    if anh.as_deref().is_some_and(crate::form::khong_chu) && c.to_tien(i, "w:p").is_some_and(|p| c.chau(p).into_iter().filter(|&x| c.ten(x) == "w:t").map(|x| xml::giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>().to_lowercase().trim_start().starts_with("trả lời")) { return Ok(()); }
    // theo mau, co chu Word
    let mc = theo.map(|k| k.mau_co(c, c.to_tien(i, "w:r").and_then(|r| c.con(r, "w:rPr")), c.to_tien(i, "w:p"), false)); let ti = mc.map_or(1.0, |x| x.1 / 12.0);
    let dung = |m: &[u8]| mc.is_none_or(|x| ngoac::dat_mau(m, x.0).is_none() && matches!((rong, anh.as_deref().and_then(rong_anh)), (Some(a), Some(b)) if (a - b * ti).abs() < 0.6));
    match r {
        Ok(m) if id == "Equation.DSMT4" && mt::chuan(&m) && crate::font::sua(&m).0.is_none() && crate::ngoac::sua(&m).is_none() && !anh.as_deref().is_some_and(crate::viet::con_font) && dung(&m) => { dem.san += 1; dem.mat_ngoac += anh.as_deref().is_some_and(crate::viet::sai_bang_ma) as usize }
        Ok(m) => { if id == "Equation.DSMT4" { dem.mt += 1 } else { dem.cu += 1 } let m = if let Some(x) = mc { to(m, x.0) } else { m }; viec.push(Viec { cho: Cho::Ole { obj: i }, mtef: vec![m], ti }) }
        Err(e) => dem.loi.push(format!("một công thức {id}: {e}")),
    }
    Ok(())
}
fn doc_phan(ten: &str, z: &mut goi::Zip, ki: &Kieu, theo: Option<&Kieu>, re: &Regex, dem: &mut Dem, ngan: &mut u64) -> R<Phan> {
    let bytes = lay(z, ten).ok_or_else(hong)?;
    if bytes.len() as u64 > *ngan { return Err(Loi::moi(Ma::FileHong, "file Word có quá nhiều dữ liệu XML nên không xử lý được")); }
    *ngan -= bytes.len() as u64;
    let xml = String::from_utf8(bytes).map_err(|_| Loi::moi(Ma::FileHong, format!("{ten} không phải UTF-8")))?;
    let (xml, doi) = match crate::bang::doi(&xml)? { Some(k) => { dem.bang += k.so; dem.bang_loi.extend(k.loi); (k.xml, k.so > 0) } None => (xml, false) };
    let (xml, doi) = if ten.starts_with("word/document") {
        let rl = lay(z, &ten_rels(ten)).and_then(|b| ds_rels(&String::from_utf8_lossy(&b)).ok()).unwrap_or_default();
        match so_tieu_de(&xml, |r| crate::ngoac::so_thuong(&mtef_ole(&lay(z, &duong(ten, &rl.get(r)?.dich))?).ok()?))? { Some((x, n)) => { dem.so += n; (x, true) } None => (xml, doi) }
    } else { (xml, doi) };
    let rels = lay(z, &ten_rels(ten)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#.into());
    let (mut viec, mut giua) = (vec![], vec![]);
    {
        let c = Cay::doc(&xml)?; let rl = ds_rels(&rels)?; let muc = Kieu::cac_muc(&c); let nhieu = nhieu_doan(&c);
        for i in 1..c.n.len() {
            match c.ten(i) {
                // mc:Fallback la ban lap lai cua hop chu cho Word doi cu
                "w:t" if ten.starts_with("word/document") && c.to_tien(i, "mc:Fallback").is_none() => dem.chu += xml::giai(&c.s[c.n[i].mo_het..c.n[i].dong]).chars().count(),
                "w:p" => tex_doan(&c, i, re, nhieu.get(&i), &mut viec, dem, theo),
                "m:oMathPara" => omml(&c, i, &mut viec, &mut giua, dem, theo),
                "m:oMath" if c.to_tien(i, "m:oMathPara").is_none() => omml(&c, i, &mut viec, &mut giua, dem, theo),
                "w:object" => { let mut ctx = OleCtx { ten, z: &mut *z, rl: &rl, ki, theo, dem: &mut *dem, viec: &mut viec }; doc_ole(&c, i, &muc, &mut ctx)?; }
                _ => {}
            }
        }
    }
    Ok(Phan { ten: ten.into(), xml, rels, viec, giua, doi })
}
impl TaiLieu {
    /// theo: moi cong thuc lay mau va co chu cua Word tai cho do
    pub fn doc(f: &Path, theo: bool) -> R<Self> {
        let goc = fs::read(f).map_err(|e| Loi::moi(Ma::KhongMo, format!("không đọc được file: {e}")))?;
        Self::doc_tu_vec(goc, theo)
    }
    /// Phan tich file tu bytes trong bo nho (khong ghi dia)
    pub fn doc_bytes(goc: &[u8], theo: bool) -> R<Self> { Self::doc_tu_vec(goc.to_vec(), theo) }
    fn doc_tu_vec(goc: Vec<u8>, theo: bool) -> R<Self> {
        let mut z = goi::mo(&goc)?;
        static RE_PHAN: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"^word/(document|header\d*|footer\d*|footnotes|endnotes|comments)\d*\.xml$").unwrap()); let ds: Vec<String> = z.file_names().flatten().filter(|n| RE_PHAN.is_match(n)).map(|x| x.into()).collect();
        if !ds.iter().any(|x| x.starts_with("word/document")) { return Err(Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính")); }
        let ki = Kieu::doc(&lay(&mut z, "word/styles.xml").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()); let theo = theo.then_some(&ki);
        let re = re_tex(); let (mut phan, mut dem) = (vec![], Dem::default()); let mut ngan = goi::TONG_TOI_DA;
        for ten in ds { phan.push(doc_phan(&ten, &mut z, &ki, theo, re, &mut dem, &mut ngan)?); }
        Ok(TaiLieu { theo: theo.is_some(), goc, phan, dem })
    }
    pub fn can_ve(&self) -> Vec<&[u8]> { let mut s = HashSet::new(); self.phan.iter().flat_map(|p| &p.viec).flat_map(|v| &v.mtef).map(|m| &m[..]).filter(|m| s.insert(*m)).collect() }
    /// Moi cho trong file dung cong thuc nay: (ten de nguoi dung tim ra, co phai doi tuong nhung san khong)
    pub fn ten(&self, m: &[u8]) -> Vec<(String, bool)> {
        let mut o = vec![];
        for p in &self.phan {
            let mut cay = None;
            for v in p.viec.iter().filter(|v| v.mtef.iter().any(|x| x == m)) { o.push(match &v.cho {
                Cho::Tex { chu, .. } => (format!("TeX ${chu}$"), false), Cho::Omml { chu, .. } => (format!("Equation \"{chu}\""), false),
                Cho::Ole { obj } => { if cay.is_none() { cay = Cay::doc(&p.xml).ok() } let g = cay.as_ref().map_or(String::new(), |c| gan_do(c, *obj)); (if g.is_empty() { "một công thức MathType".into() } else { format!("Công thức gần chữ \"{g}\"") }, true) }
            }) }
        }
        o
    }
    pub fn goc(&self) -> &[u8] { &self.goc }
    pub fn tong(&self) -> usize { self.phan.iter().flat_map(|p| &p.viec).map(|v| v.mtef.len()).sum() }

    /// eq: ma goc -> anh. Cong thuc khong co trong eq thi giu nguyen
    pub fn ghi<'a>(&self, eq: impl Fn(&[u8]) -> Option<&'a Anh>, ra: &Path) -> R<()> { // NOSONAR: một lượt ghép các phần OOXML liền mạch, tách nhỏ phải chuyền nhiều trạng thái
        let mut z = goi::mo(&self.goc)?;
        let ten: Vec<String> = z.file_names().flatten().map(|x| x.into()).collect();
        let mut tien = "mtn".to_string(); while ten.iter().any(|x| x.contains(&format!("/{tien}"))) { tien.push('n') }
        let (mut moi, mut thay, mut them): (_, HashMap<String, Vec<u8>>, Vec<(String, Vec<u8>)>) = (0usize, HashMap::new(), vec![]);
        let mut ole: Vec<(String, &Vec<u8>)> = vec![]; let mut bo_rels: Vec<String> = vec![]; let mut con_lai: HashSet<String> = HashSet::new();
        for p in self.phan.iter().filter(|p| p.doi || !p.viec.is_empty()) {
            let c = Cay::doc(&p.xml)?; let mut sua: Vec<Sua> = vec![]; let mut rel = String::new(); let mut rid = "rIdMt".to_string(); while p.rels.contains(&rid) { rid.push('n') }       // file da qua TDE Tools mot lan: khong duoc trung ten lien ket cu
            let mut anh: HashMap<&[u8], String> = HashMap::new(); let mut cu: Vec<String> = vec![];
            let mut khung = p.xml.contains(r#"id="_x0000_t75""#);
            static IDS: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r#"_x0000_i(\d+)"#).unwrap()); let ids: HashSet<&str> = IDS.find_iter(&p.xml).map(|m| m.as_str()).collect(); let mut so = 5000 + 20000 * thay.len();
            let mut mo_t = HashSet::new();
            for v in &p.viec {
                if v.mtef.iter().any(|m| eq(m).is_none()) { continue; }       // hong mot manh thi giu nguyen ca cong thuc
                let mut ghep = vec![]; let dat = |r: &str, vt: i32| dat_co(dat_vi_tri(r, vt), self.theo.then_some(v.ti * 12.0));
                for ma in &v.mtef {
                let a = eq(ma).unwrap();
                moi += 1; let n = moi;
                let ri = anh.entry(&a.mtef[..]).or_insert_with(|| {
                    let mut w = a.wmf.clone(); crate::viet::sua_bang_ma(&mut w); them.push((format!("word/media/{tien}{n}.wmf"), w));
                    rel += &format!(r#"<Relationship Id="{rid}a{n}" Type="{RT}image" Target="media/{tien}{n}.wmf"/>"#); format!("{rid}a{n}")
                }).clone();
                ole.push((format!("word/embeddings/{tien}{n}.bin"), &a.mtef));
                rel += &format!(r#"<Relationship Id="{rid}o{n}" Type="{RT}oleObject" Target="embeddings/{tien}{n}.bin"/>"#);
                let [w, h, bl] = a.dims.map(|x| x as f64 / 32.0 * v.ti); let vt = -(2.0 * bl).round() as i32;
                let mut vat = |rpr: &str| {
                    while ids.contains(&format!("_x0000_i{so}")[..]) { so += 1 }
                    let k = if khung { "" } else { khung = true; KHUNG }; so += 1; let s = so - 1;
                    format!(r##"<w:r>{}<w:object w:dxaOrig="{:.0}" w:dyaOrig="{:.0}">{k}<v:shape xmlns:v="urn:schemas-microsoft-com:vml" id="_x0000_i{s}" type="#_x0000_t75" style="width:{w:.2}pt;height:{h:.2}pt" xmlns:o="urn:schemas-microsoft-com:office:office" o:ole=""><v:imagedata xmlns:r="{}" r:id="{ri}" o:title=""/></v:shape><o:OLEObject xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:r="{}" Type="Embed" ProgID="Equation.DSMT4" ShapeID="_x0000_i{s}" DrawAspect="Content" ObjectID="_{}" r:id="{rid}o{n}"/></w:object></w:r>"##,
                        dat(rpr, vt), w * 20.0 / v.ti, h * 20.0 / v.ti, &RT[..RT.len() - 1], &RT[..RT.len() - 1], 1870000000 + s)
                        .replacen("<v:shapetype ", r#"<v:shapetype xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" "#, 1)
                };
                match &v.cho {
                    Cho::Omml { rpr, .. } => ghep.push(vat(rpr)),
                    Cho::Tex { xoa, rpr, tag, mo_t: m, .. } => {
                        for m in m { if mo_t.insert(m.0) { sua.push((m.0, m.1, r#"<w:t xml:space="preserve">"#.into())) } }
                        sua.push((xoa[0].0, xoa[0].1, format!(r#"</w:t></w:r>{}{tag}{rpr}<w:t xml:space="preserve">"#, vat(rpr))));
                        sua.extend(xoa[1..].iter().cloned());
                    }
                    Cho::Ole { obj } => {
                        let i = *obj; let (sh, o) = (c.con(i, "v:shape").unwrap(), c.con(i, "o:OLEObject").unwrap());
                        let mut dat = |x: Option<(usize, usize)>, t: String| if let Some((a, b)) = x { sua.push((a, b, t)) };
                        dat(c.vt(i, "w:dxaOrig"), format!("{:.0}", w * 20.0 / v.ti)); dat(c.vt(i, "w:dyaOrig"), format!("{:.0}", h * 20.0 / v.ti));
                        if let Some(s) = c.tt(sh, "style") {
                            let s: Vec<String> = s.split(';').filter(|x| !x.trim().is_empty()).map(|x| match x.split(':').next().unwrap().trim() { "width" => format!("width:{w:.2}pt"), "height" => format!("height:{h:.2}pt"), _ => x.to_string() }).collect();
                            dat(c.vt(sh, "style"), thoat(&s.join(";")));
                        }
                        if let Some(im) = c.con(sh, "v:imagedata") {
                            cu.extend(c.tt(im, "r:id")); sua.push((c.n[im].dau, c.n[im].cuoi, format!(r#"<v:imagedata r:id="{ri}" o:title=""/>"#)));
                        }
                        cu.extend(c.tt(o, "r:id"));
                        for (k, t) in [("ProgID", "Equation.DSMT4".to_string()), ("r:id", format!("{rid}o{n}"))] { if let Some((a, b)) = c.vt(o, k) { sua.push((a, b, t)) } }
                        if let Some(r) = c.to_tien(i, "w:r") {
                            match c.con(r, "w:rPr") { Some(x) => sua.push((c.n[x].dau, c.n[x].cuoi, dat_co(dat_vi_tri(c.tho(x), vt), self.theo.then_some(v.ti * 12.0)))), None => sua.push((c.n[r].mo_het, c.n[r].mo_het, dat_co(dat_vi_tri("", vt), self.theo.then_some(v.ti * 12.0)))) }
                        }
                    }
                }
                }
                if let Cho::Omml { a, b, manh, .. } = &v.cho {
                    let mut g = ghep.into_iter();
                    sua.push((*a, *b, manh.iter().map(|m| match m { Some(t) => t.clone(), None => g.next().unwrap_or_default() }).collect()));
                }
            }
            // Equation dung rieng mot dong: giu can giua / trai / phai
            for (d, jc) in &p.giua {
                if !p.viec.iter().any(|v| matches!(v.cho, Cho::Omml { a, .. } if a >= c.n[*d].dau && a < c.n[*d].cuoi) && v.mtef.iter().all(|m| eq(m).is_some())) { continue; }
                match c.con(*d, "w:pPr") {
                    None => sua.push((c.n[*d].mo_het, c.n[*d].mo_het, format!(r#"<w:pPr><w:jc w:val="{jc}"/></w:pPr>"#))),
                    Some(q) => match c.con(q, "w:jc") {
                        Some(j) => sua.push((c.n[j].dau, c.n[j].cuoi, format!(r#"<w:jc w:val="{jc}"/>"#))),
                        None if c.n[q].dong == c.n[q].cuoi => sua.push((c.n[q].dau, c.n[q].cuoi, format!(r#"<w:pPr><w:jc w:val="{jc}"/></w:pPr>"#))),
                        None => {
                            let sau = ["w:textDirection", "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange"];
                            let k = c.n[q].con.iter().find(|&&x| sau.contains(&c.ten(x))).map_or(c.n[q].dong, |&x| c.n[x].dau); sua.push((k, k, format!(r#"<w:jc w:val="{jc}"/>"#)));
                        }
                    },
                }
            }
            let x = ap_dung(&p.xml, sua)?; Cay::doc(&x).map_err(|e| Loi::moi(Ma::FileHong, format!("lỗi khi ghép {}: {e}", p.ten)))?;
            // bo lien ket den anh va cong thuc cu khong con ai dung
            let rl = ds_rels(&p.rels)?; let mut sr: Vec<Sua> = vec![];
            let con_dung = trong_nhay(&x);
            for i in cu.into_iter().collect::<HashSet<_>>() { if !con_dung.contains(&i[..]) { if let Some(x) = rl.get(&i) { sr.push((x.cho.0, x.cho.1, String::new())); bo_rels.push(duong(&p.ten, &x.dich)) } } }
            let r = ap_dung(&p.rels, sr)?.replacen("</Relationships>", &format!("{rel}</Relationships>"), 1);
            static REL_TU_DONG: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(<Relationships[^>]*)/>").unwrap()); let r = if r.contains("</Relationships>") { r } else { REL_TU_DONG.replace(&r, format!("$1>{rel}</Relationships>")).into_owned() };
            thay.insert(ten_rels(&p.ten), r.into_bytes()); thay.insert(p.ten.clone(), x.into_bytes());
        }
        them.extend(song_song(&ole, |(t, m)| goi_ole(m).map(|b| (t.clone(), b))).into_iter().collect::<R<Vec<_>>>()?);
        for t in ten.iter().filter(|t| t.ends_with(".rels")) {
            let b = match thay.get(t) { Some(b) => b.clone(), None => lay(&mut z, t).unwrap_or_default() };
            let chu = t.replacen("_rels/", "", 1); let chu = chu.strip_suffix(".rels").unwrap_or(&chu).to_string();
            for x in ds_rels(&String::from_utf8_lossy(&b))?.into_values() { con_lai.insert(duong(&chu, &x.dich)); }
        }
        let bo: HashSet<String> = bo_rels.into_iter().filter(|x| !con_lai.contains(x)).collect();
        let mut ct = String::from_utf8_lossy(&lay(&mut z, "[Content_Types].xml").ok_or_else(hong)?).into_owned();
        let mut chen = String::new();
        for (duoi, kieu) in [("wmf", "image/x-wmf"), ("bin", "application/vnd.openxmlformats-officedocument.oleObject")] {
            let co = { let c = Cay::doc(&ct)?; (1..c.n.len()).find(|&i| c.ten(i).ends_with("Default") && c.tt(i, "Extension").is_some_and(|e| e.eq_ignore_ascii_case(duoi))).map(|i| c.tt(i, "ContentType").unwrap_or_default()) };
            match co { None => chen += &format!(r#"<Default Extension="{duoi}" ContentType="{kieu}"/>"#), Some(k) if k != kieu => for (t, _) in them.iter().filter(|x| x.0.ends_with(duoi)) { chen += &format!(r#"<Override PartName="/{t}" ContentType="{kieu}"/>"#) }, _ => {} }
        }
        let boct: Vec<Sua> = { let c = Cay::doc(&ct)?; (1..c.n.len()).filter(|&i| c.tt(i, "PartName").is_some_and(|p| bo.contains(p.trim_start_matches('/')))).map(|i| (c.n[i].dau, c.n[i].cuoi, String::new())).collect() };
        ct = ap_dung(&ct, boct)?.replacen("</Types>", &format!("{chen}</Types>"), 1); thay.insert("[Content_Types].xml".into(), ct.into_bytes());

        let mut o = ZipWriter::new(Cursor::new(Vec::with_capacity(self.goc.len()))); let op = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let e = |e: zip::result::ZipError| e.to_string();
        for i in 0..z.len() {
            let t = goi::ten(&z.by_index_raw(i).map_err(e)?); if bo.contains(&t) { continue; }
            if t.starts_with("word/media/") && t.to_lowercase().ends_with(".wmf") { if let Some(mut b) = lay(&mut z, &t).filter(|b| crate::viet::sai_bang_ma(b)) { crate::viet::sua_bang_ma(&mut b); thay.insert(t.clone(), b); } }
            let f = z.by_index_raw(i).map_err(e)?;
            match thay.remove(&t) { Some(b) => { drop(f); o.start_file(t, op).map_err(e)?; o.write_all(&b).map_err(|x| x.to_string())? } None => o.raw_copy_file(f).map_err(e)? }
        }
        for (t, b) in thay { o.start_file(t, op).map_err(e)?; o.write_all(&b).map_err(|x| x.to_string())? }
        // nen cac phan moi tren nhieu nhan roi noi vao
        let nhom: Vec<&[(String, Vec<u8>)]> = them.chunks(them.len().div_ceil(16).max(1)).collect();
        for z in song_song(&nhom, |g| -> R<Vec<u8>> { let mut o = ZipWriter::new(Cursor::new(vec![])); for (t, b) in g.iter() { o.start_file(t, op).map_err(|e| e.to_string())?; o.write_all(b).map_err(|e| e.to_string())? } Ok(o.finish().map_err(|e| e.to_string())?.into_inner()) }) {
            let mut z = ZipArchive::new(Cursor::new(z?)).map_err(e)?; for i in 0..z.len() { o.raw_copy_file(z.by_index_raw(i).map_err(e)?).map_err(e)? }
        }
        let b = o.finish().map_err(e)?.into_inner();
        let tam = ra.with_extension("docx.tam"); crate::taicho::ghi_chac(&tam, &b).map_err(|x| format!("không ghi được {}: {x}", tam.display()))?;
        fs::rename(&tam, ra).map_err(|_| { let _ = fs::remove_file(&tam); crate::taicho::ra_mo(ra) })
    }
}

/// Ghi ro co chu ngay sau w:position, de lan sau van biet cong thuc theo co nao
fn dat_co(rpr: String, co: Option<f64>) -> String {
    let (Some(co), false) = (co, rpr.contains("<w:sz ")) else { return rpr }; let Some(k) = rpr.find("<w:position ").and_then(|k| rpr[k..].find('>').map(|j| k + j + 1)) else { return rpr };
    format!("{}<w:sz w:val=\"{:.0}\"/>{}", &rpr[..k], co * 2.0, &rpr[k..])
}

/// Dat w:position dung thu tu trong rPr
fn dat_vi_tri(rpr: &str, vt: i32) -> String {
    let p = format!(r#"<w:position w:val="{vt}"/>"#);
    let Ok(c) = Cay::doc(rpr) else { return format!("<w:rPr>{p}</w:rPr>") };
    if c.n.len() < 2 || c.n[1].dong == c.n[1].cuoi { return format!("<w:rPr>{p}</w:rPr>"); }
    if let Some(x) = c.con(1, "w:position") { return format!("{}{p}{}", &rpr[..c.n[x].dau], &rpr[c.n[x].cuoi..]); }
    let sau = ["w:sz", "w:szCs", "w:highlight", "w:u", "w:effect", "w:bdr", "w:shd", "w:fitText", "w:vertAlign", "w:rtl", "w:cs", "w:em", "w:lang", "w:eastAsianLayout", "w:specVanish", "w:oMath", "w:rPrChange"];
    let k = c.n[1].con.iter().find(|&&x| sau.contains(&c.ten(x)) || c.ten(x).starts_with("w14:")).map_or(c.n[1].dong, |&x| c.n[x].dau);
    format!("{}{p}{}", &rpr[..k], &rpr[k..])
}

fn gom_omml(c: &Cay, i: usize, ds: &[usize], v: &mut Vec<Vec<u8>>, manh: &mut Vec<Option<String>>, dem: &mut Dem) -> bool {
    for (k, &x) in ds.iter().enumerate() {
        if k > 0 { manh.push(Some("<w:r><w:br/></w:r>".to_string())) }
        match crate::an_toan(|| mtef::tu_omml(c, x)) {
            Ok(ds) => for m in ds { match m { mtef::Manh::Toan(b) => { v.push(b); manh.push(None) } mtef::Manh::Chu(t) => manh.push(Some(format!(r#"<w:r><w:t xml:space="preserve">{}</w:t></w:r>"#, thoat(&t)))) } },
            Err(e) => { dem.loi.push(format!("Equation \"{}\": {e}", chu(c, i))); return false; }
        }
    }
    true
}
fn canh_omml(c: &Cay, i: usize, giua: &mut Vec<(usize, String)>) {
    if c.ten(i) != "m:oMathPara" { return; }
    let Some(p) = c.to_tien(i, "w:p") else { return };
    let co_chu = c.chau(p).into_iter().any(|x| (c.ten(x) == "w:t" && !c.s[c.n[x].mo_het..c.n[x].dong].trim().is_empty()) || c.ten(x) == "w:object" || c.ten(x) == "w:drawing");
    let jc = c.con(i, "m:oMathParaPr").and_then(|q| c.con(q, "m:jc")).and_then(|j| c.tt(j, "m:val")).unwrap_or("center".into());
    if !co_chu && !giua.iter().any(|g| g.0 == p) { giua.push((p, match jc.as_str() { "left" => "left", "right" => "right", _ => "center" }.into())) }
}
fn omml(c: &Cay, i: usize, viec: &mut Vec<Viec>, giua: &mut Vec<(usize, String)>, dem: &mut Dem, theo: Option<&Kieu>) {
    let para = c.ten(i) == "m:oMathPara";
    let ds = if para { c.n[i].con.iter().copied().filter(|&x| c.ten(x) == "m:oMath").collect() } else { vec![i] };
    let (mut v, mut manh) = (vec![], vec![]);
    if !gom_omml(c, i, &ds, &mut v, &mut manh, dem) { return; }
    if v.is_empty() { return; }
    dem.eq += v.len();
    let q = theo.and_then(|_| c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:r").find_map(|r| c.con(r, "w:rPr"))); let (mut ti, mut rpr) = (1.0, String::new());
    if let Some(k) = theo {
        let (mau, co) = k.mau_co(c, q, c.to_tien(i, "w:p"), false); ti = co / 12.0; v = v.into_iter().map(|m| to(m, mau)).collect();
        if let Some(q) = q { rpr = format!("<w:rPr>{}</w:rPr>", c.n[q].con.iter().filter(|&&x| ["w:color", "w:sz", "w:szCs"].contains(&c.ten(x))).map(|&x| c.tho(x)).collect::<String>()) }
    }
    viec.push(Viec { cho: Cho::Omml { chu: chu(c, i), a: c.n[i].dau, b: c.n[i].cuoi, manh, rpr }, mtef: v, ti });
    if para { canh_omml(c, i, giua); }
}
fn chu(c: &Cay, i: usize) -> String { c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:t").map(|x| xml::giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>().chars().take(60).collect() }

/// Mot ky tu trong doan: (ky tu, vi tri goc, nut w:t hoac 0)
type Kt = (char, usize, usize, usize);
fn chu_doan(c: &Cay, p: usize) -> Vec<Kt> {
    let mut m: Vec<Kt> = vec![];
    for r in c.chau(p) {
        if c.ten(r) != "w:r" || c.to_tien(r, "w:p") != Some(p) { continue; }
        for &e in &c.n[r].con {
            match c.ten(e) {
                "w:t" => { let mut i = c.n[e].mo_het; while i < c.n[e].dong { let (k, n) = ky_tu(&c.s[i..c.n[e].dong]); m.push((k, i, i + n, e)); i += n } }
                "w:br" | "w:cr" => m.push(('\n', c.n[e].dau, c.n[e].cuoi, 0)),
                "w:noBreakHyphen" => m.push(('-', c.n[e].dau, c.n[e].cuoi, 0)),
                // dau ngat tu an: xoa cung cong thuc nhung khong tinh la mot ky tu cua TeX
                "w:softHyphen" => m.push(('\u{ad}', c.n[e].dau, c.n[e].cuoi, 0)),
                // chu da xoa khi bat Track Changes: khong thuoc noi dung, de yen cho nguoi dung duyet
                "w:rPr" | "w:lastRenderedPageBreak" | "w:delText" => {}
                _ => m.push(('\0', 0, 0, 0)),
            }
        }
    }
    m
}
/// So trong tieu de phan ("Phần II. ... ($2$ điểm)") la chu thuong, khong phai cong thuc: bo dau $ quanh so, doi so da la MathType ve chu. ole: ma lien ket -> so
fn so_tieu_de(xml: &str, mut ole: impl FnMut(&str) -> Option<String>) -> R<Option<(String, usize)>> {
    static SO: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"\$\s*(\d+(?:[.,]\d+)*)\s*\$").unwrap()); let c = Cay::doc(xml)?; let (mut v, mut n): (Vec<Sua>, usize) = (vec![], 0);
    for p in (1..c.n.len()).filter(|&i| c.ten(i) == "w:p") {
        let m = chu_doan(&c, p); let s: String = m.iter().map(|x| x.0).collect(); if !crate::form::la_phan(&s) { continue; }
        for k in SO.captures_iter(&s) { let vt = |b: usize| s[..b].chars().count(); let (a, g) = (k.get(0).unwrap(), k.get(1).unwrap()); v.extend(m[vt(a.start())..vt(g.start())].iter().chain(&m[vt(g.end())..vt(a.end())]).map(|x| (x.1, x.2, String::new()))); n += 1 }
        for o in c.chau(p).into_iter().filter(|&i| c.ten(i) == "w:object") {
            let Some(so) = c.con(o, "o:OLEObject").filter(|&e| c.tt(e, "ProgID").is_some_and(|x| x.starts_with("Equation"))).and_then(|e| c.tt(e, "r:id")).and_then(|r| ole(&r)) else { continue };
            v.push((c.n[o].dau, c.n[o].cuoi, format!("<w:t>{so}</w:t>"))); if let Some(y) = c.con(c.n[o].cha, "w:rPr").and_then(|q| c.con(q, "w:position")) { v.push((c.n[y].dau, c.n[y].cuoi, String::new())) } n += 1
        }
    }
    if n == 0 { Ok(None) } else { Ok(Some((ap_dung(xml, v)?, n))) }
}
/// Cac khoang phai xoa va the mo cua nhung w:t bi cat
fn khoang(c: &Cay, m: &[Kt]) -> (Vec<Sua>, Vec<(usize, usize)>) {
    let (mut xoa, mut mo): (Vec<Sua>, Vec<(usize, usize)>) = (vec![], vec![]);
    for x in m {
        match xoa.last_mut() { Some(l) if l.1 == x.1 => l.1 = x.2, _ => xoa.push((x.1, x.2, String::new())) }
        if x.3 > 0 { let v = (c.n[x.3].dau, c.n[x.3].mo_het); if mo.last() != Some(&v) { mo.push(v) } }
    }
    (xoa, mo)
}
fn ngan(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ").replace('\0', " ").chars().take(80).collect() }

/// Dau $$ hoac \[ dau tien khong co dau dong trong cung doan: (vi tri, dau dong can tim)
fn dau_le(s: &str) -> Option<(usize, &'static str)> {
    let mut i = 0;
    while i < s.len() {
        let r = &s[i..];
        i += if r.starts_with(r"\\") { 2 }                 // xuong dong trong cong thuc: \\[2pt]
            else if r.starts_with(r"\[") { match r.find(r"\]") { Some(k) => k + 2, None => return Some((i, r"\]")) } }
            else if r.starts_with(r"\(") { r.find(r"\)").map_or(2, |k| k + 2) }
            else if let Some(d) = r.strip_prefix("$$") { match d.find("$$") { Some(k) => k + 4, None => return Some((i, "$$")) } }
            else if let Some(d) = r.strip_prefix('$') { match d.find('$') { Some(k) if la_tien(s, i, i + k + 2) => k + 1, Some(k) => k + 2, None => 1 } }
            else { r.chars().next().unwrap().len_utf8() };
    }
    None
}
/// Cau chu binh thuong, khong phai mot dong cua cong thuc: gap thi thoi khong noi tiep
fn van_xuoi(s: &str) -> bool { !s.contains(['\\', '^', '_', '=']) && s.split_whitespace().filter(|w| { let w = w.trim_matches(|c: char| !c.is_alphanumeric()); w.chars().count() > 1 && w.chars().all(char::is_alphabetic) }).count() > 3 }
/// Doan chi co chu, bo di khong mat gi (tru dau trang, giu rieng)
fn doan_tron(c: &Cay, p: usize) -> bool {
    c.n[p].con.iter().all(|&x| match c.ten(x) {
        "w:pPr" => c.con(x, "w:sectPr").is_none(), "w:proofErr" | "w:bookmarkStart" | "w:bookmarkEnd" => true,
        "w:r" => c.n[x].con.iter().all(|&e| match c.ten(e) { "w:rPr" | "w:t" | "w:cr" | "w:lastRenderedPageBreak" => true, "w:br" => c.tt(e, "w:type").is_none(), _ => false }), _ => false })
}
/// Cong thuc mo o doan nay, dong o doan sau
struct Khoi { t: String, chu: usize, xoa: Vec<Sua>, mo_t: Vec<(usize, usize)> }
/// Nhung khoang con phai tim cong thuc nhu thuong, va cong thuc nhieu doan bat dau o day
#[derive(Default)]
struct Rieng { mien: Vec<(usize, usize)>, khoi: Vec<Khoi>, loi: Vec<String> }

const XA: usize = 40;
fn xep_ngay(c: &Cay) -> Vec<Vec<usize>> {
    let mut day: Vec<Vec<usize>> = vec![];
    for n in &c.n { let mut moi = true; for &x in &n.con { match c.ten(x) { "w:p" => { if moi { day.push(vec![]); moi = false } day.last_mut().unwrap().push(x) } "w:bookmarkStart" | "w:bookmarkEnd" | "w:proofErr" => {} _ => moi = true } } }
    day
}
fn tim_het(v: &[(String, Vec<Kt>)], k: usize, i: usize, dong: &str) -> Option<(usize, usize)> {
    let s = &v[k].0;
    if s[i + 2..].contains('$') { return None; }
    for (j, (t, _)) in v.iter().enumerate().skip(k + 1).take(XA) {
        let e = t.find(dong); let g = &t[..e.unwrap_or(t.len())];
        if g.contains('$') || g.replace(r"\\", "").contains(r"\[") || van_xuoi(g) || (dong == "$$" && e.is_some() && t.matches("$$").count() % 2 == 0) { break; }
        if let Some(e) = e { return Some((j, e)); }
    }
    None
}
fn mo_khoi_nhieu(c: &Cay, ds: &[usize], v: &[(String, Vec<Kt>)], k: usize, i: usize, dong: &str, o: &mut HashMap<usize, Rieng>) -> (usize, usize) {
    let (s, m) = &v[k]; let r = o.entry(ds[k]).or_default();
    let Some((j, e)) = tim_het(v, k, i, dong) else { r.loi.push(format!("TeX ${}$: thiếu dấu đóng {dong}", ngan(&s[i + 2..]))); return (k, i + 2); };
    let t = [&s[i + 2..]].into_iter().chain(v[k + 1..j].iter().map(|x| &x.0[..])).chain([&v[j].0[..e]]).collect::<Vec<_>>().join("\n"); let giua = &ds[k + 1..j];
    if t.contains('\0') || !giua.iter().all(|&p| doan_tron(c, p)) { r.loi.push(format!("TeX ${}$: có Tab hoặc hình nằm giữa hai dấu $", ngan(&t))) }
    else if !t.trim().is_empty() {
        let a = s[..i].chars().count(); let (mut xoa, mut mo_t) = khoang(c, &m[a..]); let cuoi = v[j].0[e + 2..].trim().is_empty() && doan_tron(c, ds[j]);
        for &p in giua.iter().chain(cuoi.then_some(&ds[j])) { xoa.push((c.n[p].dau, c.n[p].cuoi, c.n[p].con.iter().filter(|&&x| c.ten(x).starts_with("w:bookmark")).map(|&x| c.tho(x)).collect())) }
        if !cuoi { let (x, y) = khoang(c, &v[j].1[..v[j].0[..e + 2].chars().count()]); xoa.extend(x); mo_t.extend(y) }
        r.khoi.push(Khoi { t, chu: m[a].3, xoa, mo_t });
    }
    for &p in giua { o.entry(p).or_default(); }
    (j, e + 2)
}
/// Cong thuc $$ hay \[ trai tren nhieu doan lien nhau, kieu chep tu web. Chi noi cac doan cung cap, khong co cau chu xen giua
fn nhieu_doan(c: &Cay) -> HashMap<usize, Rieng> {
    let mut o: HashMap<usize, Rieng> = HashMap::new(); if !c.s.contains(['$', '\\']) { return o; }
    for ds in xep_ngay(c) {
        let v: Vec<(String, Vec<Kt>)> = ds.iter().map(|&p| { let m = chu_doan(c, p); (m.iter().map(|x| x.0).collect(), m) }).collect();
        let (mut k, mut tu) = (0, 0);
        while k < ds.len() {
            let (s, _) = &v[k];
            let Some((i, dong)) = dau_le(&s[tu..]).map(|x| (x.0 + tu, x.1)) else { if tu > 0 { o.entry(ds[k]).or_default().mien.push((tu, s.len())) } k += 1; tu = 0; continue };
            o.entry(ds[k]).or_default().mien.push((tu, i));
            let (nk, ntu) = mo_khoi_nhieu(c, &ds, &v, k, i, dong, &mut o);
            k = nk; tu = ntu;
        }
    }
    o
}

struct BoTex<'a, 'k> { viec: &'a mut Vec<Viec>, dem: &'a mut Dem, theo: Option<&'k Kieu> }
struct DoanTex<'a, 'b> { c: &'a Cay<'a>, p: usize, m: &'b [Kt], vt: &'b HashMap<usize, usize> }
/// Dich mot cong thuc TeX roi ghi vao danh sach viec. e: nut w:t chua dau mo
fn tex_mot(c: &Cay, (p, e, t): (usize, usize, &str), (xoa, mo_t): (Vec<Sua>, Vec<(usize, usize)>), bo: &mut BoTex) {
    let t = t.replace('\u{ad}', "").split_whitespace().collect::<Vec<_>>().join(" ");
    match crate::an_toan(|| mtef::tu_tex(&t)) {
        Err(e) => bo.dem.loi.push(format!("TeX ${}$: {e}", ngan(&t))),
        Ok(b) => {
            let r = c.n[e].cha; bo.dem.tex += 1;
            let mc = bo.theo.map(|k| k.mau_co(c, c.con(r, "w:rPr"), Some(p), true)); let b = if let Some(x) = mc { to(b, x.0) } else { b };
            bo.viec.push(Viec { ti: mc.map_or(1.0, |x| x.1 / 12.0), mtef: vec![b], cho: Cho::Tex { chu: ngan(&t), xoa, rpr: c.con(r, "w:rPr").map_or(String::new(), |x| c.tho(x).into()), tag: c.s[c.n[r].dau..c.n[r].mo_het].into(), mo_t } });
        }
    }
}
fn tex_mien(d: &DoanTex, s: &str, dau: usize, cuoi: usize, re: &Regex, bo: &mut BoTex) {
    let s = &s[..cuoi]; let mut tu = dau;
    while let Some(k) = re.captures_at(s, tu) {
        let ca = k.get(0).unwrap(); tu = ca.end();
        if k.get(2).is_some() && la_tien(s, ca.start(), ca.end()) { tu = ca.end() - 1; continue; }         // dau $ sau co the mo mot cong thuc that
        let g = k.iter().skip(1).flatten().next().unwrap().as_str(); if g.trim().is_empty() { continue; }
        if g.contains('\0') {
            // Dau $ sau dinh lien chu dung sau no thi no mo cong thuc ke tiep, dau $ truoc la dau le: "Dư $[Tab]$x^2$"
            let mo_ke = k.get(2).is_some() && (g.trim_matches(trang).is_empty() || g.starts_with(trang)) && s[ca.end()..].starts_with(|c: char| !trang(c) && !",.;:)$".contains(c));
            if mo_ke { tu = ca.end() - 1; } else if !g.trim_matches(trang).is_empty() && (!(g.starts_with(trang) || g.ends_with(trang)) || g.contains(['\\', '^', '_', '='])) { bo.dem.loi.push(format!("TeX ${}$: có Tab hoặc hình nằm giữa hai dấu $", ngan(g))) }
            continue;
        }
        let a = d.vt[&ca.start()]; let z = a + ca.as_str().chars().count();
        tex_mot(d.c, (d.p, d.m[a].3, g), khoang(d.c, &d.m[a..z]), bo);
    }
    // con mot dau $ mo dau cong thuc ma khong thay dau dong. So dung truoc la tien
    if let Some(k) = s[tu..].find('$') {
        let g = &s[tu + k + 1..];
        if !s[..tu + k].ends_with(|c: char| c.is_ascii_digit() || c == '\\') && g.starts_with(|c: char| !trang(c) && !",.;:)$".contains(c)) && g.contains(['\\', '^', '_']) { bo.dem.loi.push(format!("TeX ${}$: thiếu dấu đóng $", ngan(g))) }
    }
}
fn tex_doan(c: &Cay, p: usize, re: &Regex, rieng: Option<&Rieng>, viec: &mut Vec<Viec>, dem: &mut Dem, theo: Option<&Kieu>) {
    let m = chu_doan(c, p); if !m.iter().any(|x| x.0 == '$' || x.0 == '\\') { return; }
    let s: String = m.iter().map(|x| x.0).collect(); let vt: HashMap<usize, usize> = s.char_indices().enumerate().map(|(k, (b, _))| (b, k)).collect();
    let d = DoanTex { c, p, m: &m, vt: &vt }; let mut bo = BoTex { viec, dem, theo };
    let ca_doan = [(0, s.len())];
    for &(dau, cuoi) in rieng.map_or(&ca_doan[..], |r| &r.mien) { tex_mien(&d, &s, dau, cuoi, re, &mut bo); }
    if let Some(r) = rieng {
        for k in &r.khoi { tex_mot(c, (p, k.chu, &k.t), (k.xoa.clone(), k.mo_t.clone()), &mut bo) }
        bo.dem.loi.extend(r.loi.iter().cloned())
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Cac cong thuc tim thay trong mot doan
    fn tim(t: &str) -> Vec<String> { let x = format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", thoat(t)); let c = Cay::doc(&x).unwrap(); let (mut v, mut d) = (vec![], Dem::default()); tex_doan(&c, 1, re_tex(), None, &mut v, &mut d, None); assert!(d.loi.is_empty(), "{:?}", d.loi); v.iter().map(|v| match &v.cho { Cho::Tex { xoa, .. } => xml::giai(&x[xoa[0].0..xoa.last().unwrap().1]), _ => String::new() }).collect() }
    /// (so cong thuc doi duoc, loi) cua mot doan cho san XML
    fn doan(x: &str) -> (usize, Vec<String>) { let x = format!("<w:p><w:r>{x}</w:r></w:p>"); let c = Cay::doc(&x).unwrap(); let (mut v, mut d) = (vec![], Dem::default()); tex_doan(&c, 1, re_tex(), None, &mut v, &mut d, None); (v.len(), d.loi) }
    #[test] fn tab_giua_tien_va_cong_thuc() { for t in ["Giá 5$</w:t><w:tab/><w:t>$x^2$ và $y^2$", "Giá 5$</w:t><w:tab/><w:t>một cái, tính $x^2$ và $y^2$", "Dư $</w:t><w:tab/><w:t>$x^2$ và $y^2$"] { assert_eq!(doan(&format!("<w:t>{t}</w:t>")), (2, vec![]), "{t}") } }
    #[test] fn cong_thuc_bi_cat_ngang_thi_bao() {
        for (t, n) in [("Cho $a</w:t><w:tab/><w:t>=b$ và $x$", 1), ("Cho $x^2</w:t><w:drawing/><w:t>+1$ nhé", 0)] { let (k, l) = doan(&format!("<w:t>{t}</w:t>")); assert_eq!((k, l.len()), (n, 1), "{t} {l:?}"); assert!(crate::loinoi::cong_thuc(&l[0]).contains("Tab hoặc hình"), "{l:?}"); }
        assert_eq!(doan("<w:t>Tờ $ của </w:t><w:drawing/><w:t> là đô la, viết $ ở trước</w:t>"), (0, vec![]));
    }
    #[test] fn lien_ket_con_dung() {
        let v = trong_nhay(r#"<a r:id="rId1" t="x>y" r:pict="rId2"/><w:t>nói "to rId3</w:t><b r:id="rId4"/>"#);
        for i in ["rId1", "rId2", "rId4"] { assert!(v.contains(i), "{i}") } assert!(!v.contains("rId3") && !v.contains("rId"));
    }
    #[test] fn tien_khong_phai_cong_thuc() { for t in ["Áo giá 100$ hoặc 200$ tùy loại", "Bán 5$ một cái, mua 3$ một cái", "Giá 100 $ hoặc 200 $", "Giá $5 và $7", "có 3$, 4$."] { assert_eq!(tim(t), Vec::<String>::new(), "{t}") } }
    #[test] fn cong_thuc_canh_tien() { assert_eq!(tim("Vé 20$ và 30$; tính $x^2$ rồi $y$"), ["$x^2$", "$y$"]); assert_eq!(tim("Lãi 5$ biết $x=3$"), ["$x=3$"]); }
    #[test] fn cong_thuc_binh_thuong() { for t in ["$x=1 hoặc x=2$", "$ x $", "2$x$", "$100$", "Câu 1 $ x+1 $", "Câu 1 $ y $", "$2 nghiệm$", "$V_{chóp}$", "$$x$$", "$5$"] { assert_eq!(tim(t).len(), 1, "{t}") } assert_eq!(tim("$x$ và $y$, $3$ hoặc $4$").len(), 4); }

    // ---- ca file: doc, ghi roi doc lai, khong can MathType
    struct Tep(std::path::PathBuf);
    impl Drop for Tep { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }
    fn cho_tep() -> Tep { static SO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); Tep(std::env::temp_dir().join(format!("mtn_docx_{}_{}.docx", std::process::id(), SO.fetch_add(1, std::sync::atomic::Ordering::SeqCst)))) }
    /// File Word nho nhat co than bai cho san
    fn tep(than: &str) -> Tep { tep_(than, &[]) }
    fn tep_(than: &str, them: &[(&str, &[u8])]) -> Tep {
        let t = cho_tep(); let mut z = ZipWriter::new(Cursor::new(vec![])); let op = SimpleFileOptions::default();
        for (n, b) in [("[Content_Types].xml", r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/></Types>"#.to_string()), ("word/document.xml", format!("<w:document><w:body>{than}</w:body></w:document>")), ("word/la.dat", "giữ nguyên".into())] { z.start_file(n, op).unwrap(); z.write_all(b.as_bytes()).unwrap(); }
        for (n, b) in them { z.start_file(*n, op).unwrap(); z.write_all(b).unwrap(); }
        fs::write(&t.0, z.finish().unwrap().into_inner()).unwrap(); t
    }
    fn phan(f: &Path, ten: &str) -> Option<Vec<u8>> { lay(&mut goi::mo(&fs::read(f).unwrap()).unwrap(), ten) }
    fn than(f: &Path) -> String { String::from_utf8(phan(f, "word/document.xml").unwrap()).unwrap() }
    /// Anh gia cho moi cong thuc, tru nhung cong thuc bo() chon
    fn anh_gia(d: &TaiLieu, bo: impl Fn(&[u8]) -> bool) -> HashMap<Vec<u8>, Anh> { d.can_ve().into_iter().filter(|m| !bo(m)).map(|m| (m.to_vec(), Anh { mtef: m.to_vec(), wmf: vec![0; 60], dims: [640, 480, 96] })).collect() }
    /// Sua ca than bai voi anh gia: (than bai moi, loi, so cong thuc MathType dung chuan doc lai duoc)
    fn sua(than_: &str) -> (String, Vec<String>, usize) {
        let (a, b) = (tep(than_), cho_tep()); let d = TaiLieu::doc(&a.0, false).unwrap(); let k = anh_gia(&d, |_| false); d.ghi(|m| k.get(m), &b.0).unwrap();
        (than(&b.0), d.dem.loi, TaiLieu::doc(&b.0, false).unwrap().dem.san)
    }
    /// Moi dong mot doan
    fn doan_(v: &[&str]) -> String { v.iter().map(|t| format!(r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#, thoat(t))).collect() }
    /// Chu con lai cua tung doan; ♦ la cong thuc
    fn doc_lai(x: &str) -> Vec<String> { let c = Cay::doc(x).unwrap(); (1..c.n.len()).filter(|&i| c.ten(i) == "w:p").map(|p| c.chau(p).into_iter().map(|i| match c.ten(i) { "w:t" => xml::giai(&c.s[c.n[i].mo_het..c.n[i].dong]), "w:object" => "♦".into(), _ => String::new() }).collect()).collect() }

    #[test] fn cong_thuc_qua_nhieu_doan() {
        for (v, ra) in [
            (&["Ta có", "$$", "x^2+1", "$$", "nên"][..], &["Ta có", "♦", "nên"][..]),
            (&[r"\[", r"\frac{1}{2}", "", "+x", r"\]"], &["♦"]),
            (&["Ta có $$x^2", "=4$$ nên $y$ lớn"], &["Ta có ♦", " nên ♦ lớn"]),
            (&["Cho $a$ và $$", "b", "$$", "$$", "c", "$$"], &["Cho ♦ và ♦", "♦"]),
            (&["$$", r"\begin{cases} x=1 \\[2pt] y=2", r"\end{cases}", "$$"], &["♦"]),
        ] { let (x, l, _) = sua(&doan_(v)); assert_eq!(l, Vec::<String>::new(), "{v:?}"); assert_eq!(doc_lai(&x), ra, "{v:?}"); }
    }
    #[test] fn so_trong_tieu_de_phan_la_chu_thuong() {
        let (x, loi, n) = sua(&doan_(&["PHẦN II. Câu đúng sai ($2$ điểm). Thí sinh trả lời từ câu $1$ đến câu $ 4 $.", "Phần thưởng gồm $5$ quyển, $x$", "[P_DS] ($2$ điểm)", "A. $5$.", "PHẦN III. Cho $x^2$ và $2,5$ điểm"])); assert!(loi.is_empty());
        assert_eq!(doc_lai(&x), ["PHẦN II. Câu đúng sai (2 điểm). Thí sinh trả lời từ câu 1 đến câu 4.", "Phần thưởng gồm ♦ quyển, ♦", "[P_DS] (2 điểm)", "A. ♦.", "PHẦN III. Cho ♦ và 2,5 điểm"]); assert_eq!(n, 4);
        // so da la MathType tu ban cu; cong thuc khac thi giu
        let o = |r: &str| format!(r#"<w:r><w:rPr><w:position w:val="-4"/><w:b/></w:rPr><w:object><v:shape/><o:OLEObject ProgID="Equation.DSMT4" r:id="{r}"/></w:object></w:r>"#); let p = |a: &str| format!("<w:p><w:r><w:t>{a}</w:t></w:r>{}{}</w:p>", o("a"), o("b"));
        let xem = |r: &str| crate::ngoac::so_thuong(&mtef::tu_tex(if r == "a" { "12" } else { "x+1" }).unwrap()); let (y, n) = so_tieu_de(&p("PHẦN I. Điểm "), xem).unwrap().unwrap(); assert_eq!((n, doc_lai(&y)), (1, vec!["PHẦN I. Điểm 12♦".to_string()])); assert_eq!(y.matches("w:position").count(), 1);
        assert!(so_tieu_de(&p("Câu 1. Điểm "), xem).unwrap().is_none()); for (t, k) in [("27,7", Some("27,7")), ("-3", None), ("x", None), ("2^3", None), (r"\frac{1}{2}", None)] { assert_eq!(crate::ngoac::so_thuong(&mtef::tu_tex(t).unwrap()).as_deref(), k, "{t}") }
    }
    #[test] fn bang_tex_thanh_bang_word() {
        let v = [r"\begin{tabular}{|c|c|}", r"\hline Điểm & $x^2$ \\ \hline", r"\end{tabular}", "sau"]; let (x, loi, n) = sua(&doan_(&v)); assert_eq!((loi.len(), n), (0, 1)); assert_eq!(x.matches("<w:tbl>").count(), 1); assert_eq!(doc_lai(&x), ["Điểm", "♦", "sau"]);
        // bang khong co cong thuc nao van phai duoc ghi
        let (x, ..) = sua(&doan_(&[r"\begin{tabular}{c}Điểm\end{tabular}", "sau"])); assert_eq!(x.matches("<w:tbl>").count(), 1); assert_eq!(doc_lai(&x), ["Điểm", "sau"]);
        let t = tep(&doan_(&[r"\begin{tabular}{c}Điểm"])); let d = TaiLieu::doc(&t.0, false).unwrap(); assert_eq!((d.dem.bang, d.dem.bang_loi.len()), (0, 1));
    }
    #[test] fn dau_mo_khong_dong_thi_bao() {
        for (v, ra) in [
            (&["Ta có $$x^2", "Câu 2. Cho hình chóp có đáy là hình vuông", "Tính $$y$$"][..], &["Ta có $$x^2", "Câu 2. Cho hình chóp có đáy là hình vuông", "Tính ♦"][..]),
            (&[r"\[ x^2"], &[r"\[ x^2"]),
            (&["Cho $x^2+1 là số dương"], &["Cho $x^2+1 là số dương"]),
            (&["Tính $$", "$a$", "$$"], &["Tính $$", "♦", "$$"]),
        ] { let (x, l, _) = sua(&doan_(v)); assert!(!l.is_empty() && l.iter().all(|e| crate::loinoi::cong_thuc(e).contains("thiếu dấu đóng")), "{v:?} {l:?}"); assert_eq!(doc_lai(&x), ra, "{v:?}"); }
        for t in ["Lãi 5$ mỗi m^2", "Giá 100$ một cái", "Dấu $ là đô la", r"a\\[2pt] b"] { assert_eq!(sua(&doan_(&[t])).1, Vec::<String>::new(), "{t}") }
    }
    #[test] fn xoa_doan_thua_khong_mat_gi_khac() {
        let p = |x: &str| format!("<w:p>{x}</w:p>"); let t = |x: &str| format!("<w:r><w:t>{x}</w:t></w:r>");
        // dau trang (bookmark) va ngat phan giu lai
        let (x, l, _) = sua(&[p(&t("$$")), p(&format!(r#"<w:bookmarkStart w:id="1" w:name="a"/>{}<w:bookmarkEnd w:id="1"/>"#, t("x^2"))), p(&format!("<w:pPr><w:sectPr/></w:pPr>{}", t("$$")))].concat());
        assert!(l.is_empty(), "{l:?}"); assert_eq!(doc_lai(&x), ["♦", ""]); for k in ["w:bookmarkStart", "w:bookmarkEnd", "<w:sectPr/>"] { assert_eq!(x.matches(k).count(), 1, "{k}: {x}") }
        // co hinh o giua: giu nguyen va bao
        let goc = [p(&t("$$")), p(&format!("{}<w:r><w:drawing/></w:r>", t("x^2"))), p(&t("$$"))].concat(); let (x, l, _) = sua(&goc); assert_eq!(l.len(), 1, "{l:?}"); assert!(x.contains(&goc), "{x}");
        // cong thuc khong noi qua bang
        let goc = [p(&t("$$")), format!("<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>", p(&t("x"))), p(&t("$$"))].concat(); let (x, l, _) = sua(&goc); assert!(!l.is_empty() && x.contains(&goc), "{l:?}");
    }
    #[test] fn khoang_trang_sau_cong_thuc_nhieu_run() { let (x, ..) = sua("<w:p><w:r><w:t>Cho $x</w:t></w:r><w:r><w:t>^2$ là</w:t></w:r></w:p>"); assert!(x.contains(r#"<w:t xml:space="preserve"> là</w:t>"#), "{x}"); }

    /// Mot file co du ba loai: TeX, Equation cua Word, doi tuong MathType khac font (kem anh cu)
    fn tep_du_loai() -> Tep {
        let mut m = mtef::tu_tex("z").unwrap(); m[mt::KIEU + 3] ^= 1; let ole = goi_ole(&m).unwrap(); assert_eq!(mtef_ole(&ole).unwrap(), m);
        let rel = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{RT}image" Target="media/cu.wmf"/><Relationship Id="rId2" Type="{RT}oleObject" Target="embeddings/cu.bin"/><Relationship Id="rId3" Type="{RT}image" Target="media/hinh.png"/></Relationships>"#);
        tep_(r#"<w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Tính $x^2$ &amp; $x^2$</w:t></w:r></w:p><w:p><m:oMathPara><m:oMath><m:r><m:t>y</m:t></m:r></m:oMath></m:oMathPara></w:p><w:p><w:r><w:t>Gần đây có</w:t></w:r><w:r><w:object><v:shape style="width:9pt;height:9pt"><v:imagedata r:id="rId1"/></v:shape><o:OLEObject ProgID="Equation.DSMT4" r:id="rId2"/></w:object></w:r></w:p><w:p><w:r><w:drawing r:embed="rId3"/></w:r></w:p>"#,
            &[("word/_rels/document.xml.rels", rel.as_bytes()), ("word/media/cu.wmf", &[0; 50]), ("word/embeddings/cu.bin", &ole), ("word/media/hinh.png", b"hinh")])
    }
    fn cac_phan(f: &Path) -> Vec<String> { let mut v: Vec<String> = goi::mo(&fs::read(f).unwrap()).unwrap().file_names().flatten().map(|x| x.into()).collect(); v.sort(); v }
    #[test] fn ghi_du_loai() {
        let (a, b) = (tep_du_loai(), cho_tep()); let goc = fs::read(&a.0).unwrap(); let d = TaiLieu::doc(&a.0, false).unwrap(); assert_eq!((d.dem.tex, d.dem.eq, d.dem.mt, d.tong(), d.can_ve().len()), (2, 1, 1, 4, 3)); assert!(d.dem.loi.is_empty());
        // anh gia mang ma cong thuc rieng de biet no nam dung cho
        let chuan = ["x^2", "y", "z"].map(|t| mtef::tu_tex(t).unwrap()); let k: HashMap<Vec<u8>, Anh> = d.can_ve().into_iter().zip(0u8..).map(|(m, i)| { let mtef = chuan.iter().find(|c| *c == m).unwrap_or(&chuan[2]).clone(); (m.to_vec(), Anh { mtef, wmf: vec![i + 1; 60], dims: [640, 480, 96] }) }).collect();
        d.ghi(|m| k.get(m), &b.0).unwrap(); assert_eq!(fs::read(&a.0).unwrap(), goc, "file gốc bị đụng tới");
        let s = TaiLieu::doc(&b.0, false).unwrap(); assert_eq!((s.tong(), s.dem.san), (0, 4)); let x = than(&b.0); assert_eq!(doc_lai(&x), ["Tính ♦ & ♦", "♦", "Gần đây có♦", ""]); assert!(x.contains(r#"<w:jc w:val="center"/>"#) && x.contains("width:20.00pt;height:15.00pt"));
        // moi lien ket trong than bai tro toi dung mot phan co that, dung ma va dung anh cua no
        let c = Cay::doc(&x).unwrap(); let rel = String::from_utf8(phan(&b.0, "word/_rels/document.xml.rels").unwrap()).unwrap(); let rl = ds_rels(&rel).unwrap(); let lay_ = |id: String| phan(&b.0, &duong("word/document.xml", &rl[&id].dich)).unwrap();
        let ds: Vec<(Vec<u8>, Vec<u8>)> = (1..c.n.len()).filter(|&i| c.ten(i) == "w:object").map(|i| (mtef_ole(&lay_(c.tt(c.con(i, "o:OLEObject").unwrap(), "r:id").unwrap())).unwrap(), lay_(c.tt(c.con(c.con(i, "v:shape").unwrap(), "v:imagedata").unwrap(), "r:id").unwrap()))).collect();
        assert_eq!(ds.iter().map(|x| &x.0).collect::<Vec<_>>(), [&chuan[0], &chuan[0], &chuan[1], &chuan[2]]); for (m, w) in &ds { assert_eq!(&k.values().find(|a| a.mtef == *m).unwrap().wmf, w) }
        // anh va cong thuc cu da thay thi bo, phan khac con nguyen
        let p = cac_phan(&b.0); assert!(!p.iter().any(|t| t.contains("/cu.")), "{p:?}"); assert_eq!(phan(&b.0, "word/la.dat").unwrap(), "giữ nguyên".as_bytes()); assert_eq!(phan(&b.0, "word/media/hinh.png").unwrap(), b"hinh"); assert!(!rel.contains("rId1\"") && rel.contains("rId3\""));
        let ct = String::from_utf8(phan(&b.0, "[Content_Types].xml").unwrap()).unwrap(); for t in ["wmf", "bin"] { assert_eq!(ct.matches(&format!(r#"Extension="{t}""#)).count(), 1, "{ct}") }
        assert!(!b.0.with_extension("docx.tam").exists());
    }
    #[test] fn ghi_bo_cong_thuc_hong() {
        for (t, con) in [("x^2", 2), ("y", 3)] {
            let (a, b) = (tep_du_loai(), cho_tep()); let d = TaiLieu::doc(&a.0, false).unwrap(); let hong = mtef::tu_tex(t).unwrap(); let k = anh_gia(&d, |m| m == hong); d.ghi(|m| k.get(m), &b.0).unwrap();
            let x = than(&b.0); assert_eq!(x.matches("<w:object").count(), con, "{t}"); assert!(x.contains(if t == "y" { "<m:oMathPara><m:oMath><m:r><m:t>y</m:t></m:r></m:oMath></m:oMathPara>" } else { "Tính $x^2$ &amp; $x^2$" }), "{x}");
        }
        // cong thuc cu khong ve duoc thi anh, ma cu phai con
        let (a, b) = (tep_du_loai(), cho_tep()); let d = TaiLieu::doc(&a.0, false).unwrap(); let k = anh_gia(&d, |m| !mt::chuan(m)); d.ghi(|m| k.get(m), &b.0).unwrap(); let p = cac_phan(&b.0); assert!(p.contains(&"word/media/cu.wmf".to_string()) && p.contains(&"word/embeddings/cu.bin".to_string()), "{p:?}");
    }
    /// O vuong "Trả lời" cua form la cong thuc khong co chu nao: ve lai chi lam no nho di
    #[test] fn anh_giu_ngoac_khi_xuat_pdf() {
        // MathType ghi font Euclid Symbol voi bang ma 1; Word xuat PDF can bang ma 2 (font ky hieu) moi tim ra font
        let anh = |ma: [u8; 3]| { let mut b = [&[0xd7u8, 0xcd, 0xc6, 0x9a][..], &[0; 18], &[1, 0, 9, 0], &[0; 14]].concat(); for (t, m) in ["Euclid", "Euclid Symbol", "Euclid Math Two"].iter().zip(ma) { let mut d = vec![0u8; 50]; d[13] = m; d[18..18 + t.len()].copy_from_slice(t.as_bytes()); b.extend(28u32.to_le_bytes()); b.extend(0x2fbu16.to_le_bytes()); b.extend(d) } b.extend([3, 0, 0, 0, 0, 0]); b };
        let (cu, moi) = (anh([1, 1, 1]), anh([1, 2, 2])); let ole = goi_ole(&mtef::tu_tex("z").unwrap()).unwrap();
        let rel = format!(r#"<Relationships><Relationship Id="rId1" Type="{RT}image" Target="media/cu.wmf"/><Relationship Id="rId2" Type="{RT}oleObject" Target="embeddings/cu.bin"/></Relationships>"#);
        let than = |tex: &str| format!(r#"<w:p><w:r><w:t>Tính {tex}</w:t></w:r><w:r><w:object><v:shape style="width:9pt;height:9pt"><v:imagedata r:id="rId1"/></v:shape><o:OLEObject ProgID="Equation.DSMT4" r:id="rId2"/></w:object></w:r></w:p>"#);
        for tex in ["", "$x^2$"] {          // ca khi khong co gi de ve
            let a = tep_(&than(tex), &[("word/_rels/document.xml.rels", rel.as_bytes()), ("word/media/cu.wmf", &cu), ("word/media/la.wmf", b"khong phai anh"), ("word/embeddings/cu.bin", &ole)]);
            let d = TaiLieu::doc(&a.0, false).unwrap(); assert_eq!((d.dem.san, d.dem.mat_ngoac), (1, 1)); let k: HashMap<Vec<u8>, Anh> = d.can_ve().into_iter().map(|m| (m.to_vec(), Anh { mtef: m.to_vec(), wmf: cu.clone(), dims: [640, 480, 96] })).collect();
            let b = cho_tep(); d.ghi(|m| k.get(m), &b.0).unwrap(); let t: Vec<String> = cac_phan(&b.0).into_iter().filter(|t| t.ends_with(".wmf") && !t.contains("/la.")).collect(); assert_eq!(t.len(), 1 + !tex.is_empty() as usize); for x in &t { assert_eq!(phan(&b.0, x).unwrap(), moi, "{x}") } assert_eq!(phan(&b.0, "word/media/la.wmf").unwrap(), b"khong phai anh");
            let s = TaiLieu::doc(&b.0, false).unwrap(); assert_eq!((s.tong(), s.dem.mat_ngoac), (0, 0));
        }
    }
    #[test] fn o_trong_de_yen() {
        let ole = goi_ole(&{ let mut m = mtef::tu_tex("z").unwrap(); m[mt::KIEU + 3] ^= 1; m }).unwrap(); let rel = format!(r#"<Relationships><Relationship Id="rId1" Type="{RT}image" Target="media/o.wmf"/><Relationship Id="rId2" Type="{RT}oleObject" Target="embeddings/o.bin"/></Relationships>"#);
        let dau = [&[0xd7u8, 0xcd, 0xc6, 0x9a][..], &[0; 18], &[1, 0, 9, 0], &[0; 14]].concat(); let het = [3u8, 0, 0, 0, 0, 0]; let co_chu = [7u8, 0, 0, 0, 0x32, 0x0a, 0, 0, 0, 0, 1, 0, 0, 0, b'z', 0];
        let mo_ = |dau: &str, anh: &[u8], theo: bool| { let a = tep_(&r#"<w:p><w:r><w:t>@</w:t></w:r><w:r><w:object><v:shape style="width:124pt;height:31pt"><v:imagedata r:id="rId1"/></v:shape><o:OLEObject ProgID="Equation.DSMT4" r:id="rId2"/></w:object></w:r></w:p>"#.replace('@', dau), &[("word/_rels/document.xml.rels", rel.as_bytes()), ("word/media/o.wmf", anh), ("word/embeddings/o.bin", &ole)]); let d = TaiLieu::doc(&a.0, theo).unwrap(); (d.tong(), d.dem.san) }; let mo = |anh: &[u8], theo: bool| mo_("Trả lời: ", anh, theo);
        assert_eq!(mo_("Tính ", &[&dau[..], &het].concat(), false), (1, 0), "công thức thật mà ảnh trống thì vẫn sửa");
        for theo in [false, true] { assert_eq!(mo(&[&dau[..], &het].concat(), theo), (0, 0)); assert_eq!(mo(&[&dau[..], &co_chu, &het].concat(), theo), (1, 0)); }
    }
    #[test] fn goi_ten_cong_thuc_hong() {
        let a = tep_du_loai(); let d = TaiLieu::doc(&a.0, false).unwrap(); let v: Vec<Vec<(String, bool)>> = d.can_ve().into_iter().map(|m| d.ten(m)).collect(); let s = |t: &str, o| (t.to_string(), o);
        assert_eq!(v, [vec![s("TeX $x^2$", false), s("TeX $x^2$", false)], vec![s("Equation \"y\"", false)], vec![s("Công thức gần chữ \"Gần đây có\"", true)]]);
        assert_eq!(crate::loinoi::gom(&v.iter().flatten().map(|x| format!("{}: {}", x.0, crate::dot::SAP)).collect::<Vec<_>>()).iter().map(|x| x.split(": ").next().unwrap().to_string() + if x.ends_with("(2 chỗ)") { "*" } else { "" }).collect::<Vec<_>>(), ["$x^2$*", "y", "Công thức gần chữ \"Gần đây có\""]);
    }
    #[test] fn ghi_len_file_dang_mo() {
        use std::os::windows::fs::OpenOptionsExt; let (a, b) = (tep_du_loai(), cho_tep()); fs::write(&b.0, b"cu").unwrap(); let d = TaiLieu::doc(&a.0, false).unwrap(); let k = anh_gia(&d, |_| false);
        { let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&b.0).unwrap(); assert!(d.ghi(|m| k.get(m), &b.0).unwrap_err().chu.contains("đang mở")); } assert_eq!(fs::read(&b.0).unwrap(), b"cu"); assert!(!b.0.with_extension("docx.tam").exists());
    }
    /// Doc tu bytes va do duoc tran le cua shape rong (de xem truoc do ban cuoi sau khi xep)
    #[test] fn doc_tu_bytes_va_do_tran() {
        let ole = goi_ole(&mtef::tu_tex("z").unwrap()).unwrap();
        let rel = format!(r#"<Relationships><Relationship Id="rId1" Type="{RT}oleObject" Target="embeddings/o.bin"/></Relationships>"#);
        let than = r#"<w:p><w:r><w:t>Tính </w:t></w:r><w:r><w:object><v:shape style="width:9000pt;height:30pt"/><o:OLEObject ProgID="Equation.DSMT4" r:id="rId1"/></w:object></w:r></w:p><w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:left="1440" w:right="1440"/></w:sectPr>"#;
        let a = tep_(than, &[("word/_rels/document.xml.rels", rel.as_bytes()), ("word/embeddings/o.bin", &ole)]);
        let bytes = fs::read(&a.0).unwrap(); let d = TaiLieu::doc_bytes(&bytes, false).unwrap();
        assert_eq!(d.goc(), &bytes[..]); assert!(!d.dem.tran.is_empty(), "phải đo được tràn lề từ bytes");
        assert_eq!(TaiLieu::doc(&a.0, false).unwrap().dem.tran.len(), d.dem.tran.len());
    }
    #[test] fn gach_noi_va_chu_da_xoa_trong_cong_thuc() {
        let ma = |x: &str| { let a = tep(&format!("<w:p>{x}</w:p>")); let d = TaiLieu::doc(&a.0, false).unwrap(); assert!(d.dem.loi.is_empty(), "{x}: {:?}", d.dem.loi); d.can_ve().iter().map(|m| m.to_vec()).collect::<Vec<_>>() }; let mau = |t: &str| vec![mtef::tu_tex(t).unwrap()];
        assert_eq!(ma("<w:r><w:t>$x</w:t><w:noBreakHyphen/><w:t>1$</w:t></w:r>"), mau("x-1"));
        assert_eq!(ma(r"<w:r><w:t>$\al</w:t><w:softHyphen/><w:t>pha$</w:t></w:r>"), mau(r"\alpha"));
        let x = r#"<w:r><w:t>$x</w:t></w:r><w:del w:id="1"><w:r><w:delText>y</w:delText></w:r></w:del><w:r><w:t>+1$ là</w:t></w:r>"#; assert_eq!(ma(x), mau("x+1"));
        // chu da xoa con do de nguoi dung con tu choi duoc
        assert!(sua(&format!("<w:p>{x}</w:p>")).0.contains("<w:delText>y</w:delText>"));
    }
}
