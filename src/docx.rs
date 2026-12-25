//! Tim moi loai cong thuc trong file Word va ghep ket qua vao ban moi.
use crate::{goi::{self, ds_rels, duong, lay, ten_rels}, mt::{self, Anh}, kieu::{do_dai, Kieu}, mtef, loi::{Loi, Ma}, ngoac::{self, Mau}, xml::{self, ap_dung, ky_tu, thoat, Cay, Sua}};
use regex::Regex;
use std::{collections::{HashMap, HashSet}, fs, io::{Cursor, Read, Write}, path::Path};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

type R<T> = Result<T, Loi>;
const RT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const KHUNG: &str = r##"<v:shapetype id="_x0000_t75" coordsize="21600,21600" o:spt="75" o:preferrelative="t" path="m@4@5l@4@11@9@11@9@5xe" filled="f" stroked="f"><v:stroke joinstyle="miter"/><v:formulas><v:f eqn="if lineDrawn pixelLineWidth 0"/><v:f eqn="sum @0 1 0"/><v:f eqn="sum 0 0 @1"/><v:f eqn="prod @2 1 2"/><v:f eqn="prod @3 21600 pixelWidth"/><v:f eqn="prod @3 21600 pixelHeight"/><v:f eqn="sum @0 0 1"/><v:f eqn="prod @6 1 2"/><v:f eqn="prod @7 21600 pixelWidth"/><v:f eqn="sum @8 21600 0"/><v:f eqn="prod @7 21600 pixelHeight"/><v:f eqn="sum @10 21600 0"/></v:formulas><v:path o:extrusionok="f" gradientshapeok="t" o:connecttype="rect"/><o:lock v:ext="edit" aspectratio="t"/></v:shapetype>"##;

#[derive(Default)]
pub struct Dem { pub tex: usize, pub eq: usize, pub cu: usize, pub mt: usize, pub san: usize, /// ky tu trong than bai, tinh ca dau cach, khong tinh cong thuc
    pub chu: usize, pub loi: Vec<String>, /// cong thuc rong hon dong: (chu gan do, rong, dong rong) theo pt
    pub tran: Vec<(String, f64, f64)> }

enum Cho {
    /// TeX: cac doan chu bi xoa (doan dau la noi chen), rPr cua run chua no
    Tex { xoa: Vec<(usize, usize)>, rpr: String, tag: String, mo_t: (usize, usize) },
    /// None: cong thuc ke tiep; Some: doan chu Word
    Omml { a: usize, b: usize, manh: Vec<Option<String>>, rpr: String },
    Ole { obj: usize },
}
/// ti: phong anh theo co chu Word (1 = co 12)
struct Viec { cho: Cho, mtef: Vec<Vec<u8>>, ti: f64 }
struct Phan { ten: String, xml: String, rels: String, viec: Vec<Viec>, giua: Vec<(usize, String)> }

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
fn trong_nhay(x: &str) -> HashSet<&str> { Regex::new(r#""([^"<]*)""#).unwrap().captures_iter(x).map(|m| m.get(1).unwrap().as_str()).collect() }
fn re_tex() -> Regex { Regex::new(r"(?s)\$\$(.+?)\$\$|\$([^$]+)\$|\\\[(.+?)\\\]|\\\((.+?)\\\)").unwrap() }

impl TaiLieu {
    /// theo: moi cong thuc lay mau va co chu cua Word tai cho do
    pub fn doc(f: &Path, theo: bool) -> R<Self> {
        let goc = fs::read(f).map_err(|e| Loi::moi(Ma::KhongMo, format!("không đọc được file: {e}")))?;
        let mut z = goi::mo(&goc)?;
        let re_phan = Regex::new(r"^word/(document|header\d*|footer\d*|footnotes|endnotes|comments)\d*\.xml$").unwrap(); let ds: Vec<String> = z.file_names().flatten().filter(|n| re_phan.is_match(n)).map(|x| x.into()).collect();
        if !ds.iter().any(|x| x.starts_with("word/document")) { return Err(Loi::moi(Ma::FileHong, "file Word lạ, không có nội dung chính")); }
        let (mut phan, mut dem, re) = (vec![], Dem::default(), re_tex());
        let ki = Kieu::doc(&lay(&mut z, "word/styles.xml").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()); let theo = theo.then_some(&ki);
        for ten in ds {
            let xml = String::from_utf8(lay(&mut z, &ten).ok_or_else(hong)?).map_err(|_| Loi::moi(Ma::FileHong, format!("{ten} không phải UTF-8")))?;
            let rels = lay(&mut z, &ten_rels(&ten)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#.into());
            let (mut viec, mut giua) = (vec![], vec![]);
            {
                let c = Cay::doc(&xml)?; let rl = ds_rels(&rels)?; let muc = Kieu::cac_muc(&c);
                for i in 1..c.n.len() {
                    match c.ten(i) {
                        // mc:Fallback la ban lap lai cua hop chu cho Word doi cu
                        "w:t" if ten.starts_with("word/document") && c.to_tien(i, "mc:Fallback").is_none() => dem.chu += xml::giai(&c.s[c.n[i].mo_het..c.n[i].dong]).chars().count(),
                        "w:p" => tex_doan(&c, i, &re, &mut viec, &mut dem, theo),
                        "m:oMathPara" => { omml(&c, i, &mut viec, &mut giua, &mut dem, theo) }
                        "m:oMath" if c.to_tien(i, "m:oMathPara").is_none() => { omml(&c, i, &mut viec, &mut giua, &mut dem, theo) }
                        "w:object" => {
                            let Some(o) = c.con(i, "o:OLEObject") else { continue }; let id = c.tt(o, "ProgID").unwrap_or_default();
                            if !id.starts_with("Equation") || c.con(i, "v:shape").is_none() { continue; }
                            let r = c.tt(o, "r:id").and_then(|r| rl.get(&r)).ok_or(Loi::from("mất liên kết")).and_then(|x| lay(&mut z, &duong(&ten, &x.dich)).ok_or("mất dữ liệu".into())).and_then(|b| mtef_ole(&b));
                            let kho = c.con(i, "v:shape").and_then(|s| c.tt(s, "style")).unwrap_or_default(); let rong = do_dai(&kho, "width");
                            if ten.starts_with("word/document") { if let (Some(w), Some(d)) = (rong, ki.rong_dong(&c, i, &muc)) { if w > d + 4.0 { dem.tran.push((gan_do(&c, i), w, d)) } } }
                            let anh = c.con(i, "v:shape").and_then(|s| c.con(s, "v:imagedata")).and_then(|x| c.tt(x, "r:id")).and_then(|r| rl.get(&r)).and_then(|x| lay(&mut z, &duong(&ten, &x.dich)));
                            // theo mau, co chu Word
                            let mc = theo.map(|k| k.mau_co(&c, c.to_tien(i, "w:r").and_then(|r| c.con(r, "w:rPr")), c.to_tien(i, "w:p"), false)); let ti = mc.map_or(1.0, |x| x.1 / 12.0);
                            let dung = |m: &[u8]| mc.is_none_or(|x| ngoac::dat_mau(m, x.0).is_none() && matches!((rong, anh.as_deref().and_then(rong_anh)), (Some(a), Some(b)) if (a - b * ti).abs() < 0.6));
                            match r {
                                Ok(m) if id == "Equation.DSMT4" && mt::chuan(&m) && crate::font::sua(&m).0.is_none() && crate::ngoac::sua(&m).is_none() && !anh.as_deref().is_some_and(crate::viet::con_font) && dung(&m) => dem.san += 1,
                                Ok(m) => { if id == "Equation.DSMT4" { dem.mt += 1 } else { dem.cu += 1 } let m = if let Some(x) = mc { to(m, x.0) } else { m }; viec.push(Viec { cho: Cho::Ole { obj: i }, mtef: vec![m], ti }) }
                                Err(e) => dem.loi.push(format!("một công thức {id}: {e}")),
                            }
                        }
                        _ => {}
                    }
                }
            }
            phan.push(Phan { ten, xml, rels, viec, giua });
        }
        Ok(TaiLieu { theo: theo.is_some(), goc, phan, dem })
    }
    pub fn can_ve(&self) -> Vec<&[u8]> { let mut s = HashSet::new(); self.phan.iter().flat_map(|p| &p.viec).flat_map(|v| &v.mtef).map(|m| &m[..]).filter(|m| s.insert(*m)).collect() }
    pub fn goc(&self) -> &[u8] { &self.goc }
    pub fn tong(&self) -> usize { self.phan.iter().flat_map(|p| &p.viec).map(|v| v.mtef.len()).sum() }

    /// eq: ma goc -> anh. Cong thuc khong co trong eq thi giu nguyen
    pub fn ghi<'a>(&self, eq: impl Fn(&[u8]) -> Option<&'a Anh>, ra: &Path) -> R<()> {
        let mut z = goi::mo(&self.goc)?;
        let ten: Vec<String> = z.file_names().flatten().map(|x| x.into()).collect();
        let mut tien = "mtn".to_string(); while ten.iter().any(|x| x.contains(&format!("/{tien}"))) { tien.push('n') }
        let (mut moi, mut thay, mut them): (_, HashMap<String, Vec<u8>>, Vec<(String, Vec<u8>)>) = (0usize, HashMap::new(), vec![]);
        let mut ole: Vec<(String, &Vec<u8>)> = vec![]; let mut bo_rels: Vec<String> = vec![]; let mut con_lai: HashSet<String> = HashSet::new();
        for p in self.phan.iter().filter(|p| !p.viec.is_empty()) {
            let c = Cay::doc(&p.xml)?; let mut sua: Vec<Sua> = vec![]; let mut rel = String::new(); let mut rid = "rIdMt".to_string(); while p.rels.contains(&rid) { rid.push('n') }       // file da qua TDE Tools mot lan: khong duoc trung ten lien ket cu
            let mut anh: HashMap<&[u8], String> = HashMap::new(); let mut cu: Vec<String> = vec![];
            let mut khung = p.xml.contains(r#"id="_x0000_t75""#);
            let ids: HashSet<&str> = Regex::new(r#"_x0000_i(\d+)"#).unwrap().find_iter(&p.xml).map(|m| m.as_str()).collect(); let mut so = 5000 + 20000 * thay.len();
            let mut mo_t = HashSet::new();
            for v in &p.viec {
                if v.mtef.iter().any(|m| eq(m).is_none()) { continue; }       // hong mot manh thi giu nguyen ca cong thuc
                let mut ghep = vec![]; let dat = |r: &str, vt: i32| dat_co(dat_vi_tri(r, vt), self.theo.then_some(v.ti * 12.0));
                for ma in &v.mtef {
                let a = eq(ma).unwrap();
                moi += 1; let n = moi;
                let ri = anh.entry(&a.mtef[..]).or_insert_with(|| {
                    them.push((format!("word/media/{tien}{n}.wmf"), a.wmf.clone()));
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
                    Cho::Tex { xoa, rpr, tag, mo_t: m } => {
                        if mo_t.insert(m.0) { sua.push((m.0, m.1, r#"<w:t xml:space="preserve">"#.into())) }
                        sua.push((xoa[0].0, xoa[0].1, format!(r#"</w:t></w:r>{}{tag}{rpr}<w:t xml:space="preserve">"#, vat(rpr))));
                        sua.extend(xoa[1..].iter().map(|x| (x.0, x.1, String::new())));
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
            let r = if r.contains("</Relationships>") { r } else { Regex::new(r"(<Relationships[^>]*)/>").unwrap().replace(&r, format!("$1>{rel}</Relationships>")).into_owned() };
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
            let co = { let c = Cay::doc(&ct)?; let r = (1..c.n.len()).find(|&i| c.ten(i).ends_with("Default") && c.tt(i, "Extension").is_some_and(|e| e.eq_ignore_ascii_case(duoi))).map(|i| c.tt(i, "ContentType").unwrap_or_default()); r };
            match co { None => chen += &format!(r#"<Default Extension="{duoi}" ContentType="{kieu}"/>"#), Some(k) if k != kieu => for (t, _) in them.iter().filter(|x| x.0.ends_with(duoi)) { chen += &format!(r#"<Override PartName="/{t}" ContentType="{kieu}"/>"#) }, _ => {} }
        }
        let boct: Vec<Sua> = { let c = Cay::doc(&ct)?; let v = (1..c.n.len()).filter(|&i| c.tt(i, "PartName").is_some_and(|p| bo.contains(p.trim_start_matches('/')))).map(|i| (c.n[i].dau, c.n[i].cuoi, String::new())).collect(); v };
        ct = ap_dung(&ct, boct)?.replacen("</Types>", &format!("{chen}</Types>"), 1); thay.insert("[Content_Types].xml".into(), ct.into_bytes());

        let mut o = ZipWriter::new(Cursor::new(Vec::with_capacity(self.goc.len()))); let op = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let e = |e: zip::result::ZipError| e.to_string();
        for i in 0..z.len() {
            let f = z.by_index_raw(i).map_err(e)?; let t = goi::ten(&f);
            if bo.contains(&t) { continue; }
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
        fs::rename(&tam, ra).map_err(|_| { let _ = fs::remove_file(&tam); format!("{} đang mở, hãy đóng rồi chạy lại", ra.display()).into() })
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

fn omml(c: &Cay, i: usize, viec: &mut Vec<Viec>, giua: &mut Vec<(usize, String)>, dem: &mut Dem, theo: Option<&Kieu>) {
    let para = c.ten(i) == "m:oMathPara";
    let ds = if para { c.n[i].con.iter().copied().filter(|&x| c.ten(x) == "m:oMath").collect() } else { vec![i] };
    let (mut v, mut manh) = (vec![], vec![]);
    for (k, x) in ds.iter().enumerate() {
        if k > 0 { manh.push(Some("<w:r><w:br/></w:r>".to_string())) }
        match crate::an_toan(|| mtef::tu_omml(c, *x)) {
            Ok(ds) => for m in ds { match m { mtef::Manh::Toan(b) => { v.push(b); manh.push(None) } mtef::Manh::Chu(t) => manh.push(Some(format!(r#"<w:r><w:t xml:space="preserve">{}</w:t></w:r>"#, thoat(&t)))) } },
            Err(e) => { dem.loi.push(format!("Equation \"{}\": {e}", chu(c, i))); return; }
        }
    }
    if v.is_empty() { return; }
    dem.eq += v.len();
    let q = theo.and_then(|_| c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:r").find_map(|r| c.con(r, "w:rPr"))); let (mut ti, mut rpr) = (1.0, String::new());
    if let Some(k) = theo {
        let (mau, co) = k.mau_co(c, q, c.to_tien(i, "w:p"), false); ti = co / 12.0; v = v.into_iter().map(|m| to(m, mau)).collect();
        if let Some(q) = q { rpr = format!("<w:rPr>{}</w:rPr>", c.n[q].con.iter().filter(|&&x| ["w:color", "w:sz", "w:szCs"].contains(&c.ten(x))).map(|&x| c.tho(x)).collect::<String>()) }
    }
    viec.push(Viec { cho: Cho::Omml { a: c.n[i].dau, b: c.n[i].cuoi, manh, rpr }, mtef: v, ti });
    if para {
        if let Some(p) = c.to_tien(i, "w:p") {
            let co_chu = c.chau(p).into_iter().any(|x| (c.ten(x) == "w:t" && !c.s[c.n[x].mo_het..c.n[x].dong].trim().is_empty()) || c.ten(x) == "w:object" || c.ten(x) == "w:drawing");
            let jc = c.con(i, "m:oMathParaPr").and_then(|q| c.con(q, "m:jc")).and_then(|j| c.tt(j, "m:val")).unwrap_or("center".into());
            if !co_chu && !giua.iter().any(|g| g.0 == p) { giua.push((p, match jc.as_str() { "left" => "left", "right" => "right", _ => "center" }.into())) }
        }
    }
}
fn chu(c: &Cay, i: usize) -> String { c.chau(i).into_iter().filter(|&x| c.ten(x) == "m:t").map(|x| xml::giai(&c.s[c.n[x].mo_het..c.n[x].dong])).collect::<String>().chars().take(60).collect() }

fn tex_doan(c: &Cay, p: usize, re: &Regex, viec: &mut Vec<Viec>, dem: &mut Dem, theo: Option<&Kieu>) {
    // (ky tu, vi tri goc, nut w:t hoac 0)
    let mut m: Vec<(char, usize, usize, usize)> = vec![];
    for r in c.chau(p) {
        if c.ten(r) != "w:r" || c.to_tien(r, "w:p") != Some(p) { continue; }
        for &e in &c.n[r].con {
            match c.ten(e) {
                "w:t" => { let mut i = c.n[e].mo_het; while i < c.n[e].dong { let (k, n) = ky_tu(&c.s[i..c.n[e].dong]); m.push((k, i, i + n, e)); i += n } }
                "w:br" | "w:cr" => m.push(('\n', c.n[e].dau, c.n[e].cuoi, 0)),
                "w:rPr" | "w:lastRenderedPageBreak" => {}
                _ => m.push(('\0', 0, 0, 0)),
            }
        }
    }
    if !m.iter().any(|x| x.0 == '$' || x.0 == '\\') { return; }
    let s: String = m.iter().map(|x| x.0).collect(); let vt: HashMap<usize, usize> = s.char_indices().enumerate().map(|(k, (b, _))| (b, k)).collect();
    let mut tu = 0;
    while let Some(k) = re.captures_at(&s, tu) {
        let ca = k.get(0).unwrap(); tu = ca.end();
        if k.get(2).is_some() && la_tien(&s, ca.start(), ca.end()) { tu = ca.end() - 1; continue; }         // dau $ sau co the mo mot cong thuc that
        let g = k.iter().skip(1).flatten().next().unwrap().as_str(); let t = g.split_whitespace().collect::<Vec<_>>().join(" ");
        if t.is_empty() { continue; }
        if t.contains('\0') {
            // Dau $ sau dinh lien chu dung sau no thi no mo cong thuc ke tiep, dau $ truoc la dau le: "Dư $[Tab]$x^2$"
            let mo_ke = k.get(2).is_some() && (g.trim_matches(trang).is_empty() || g.starts_with(trang)) && s[ca.end()..].starts_with(|c: char| !trang(c) && !",.;:)$".contains(c));
            if mo_ke { tu = ca.end() - 1; } else if !g.trim_matches(trang).is_empty() && (!(g.starts_with(trang) || g.ends_with(trang)) || g.contains(['\\', '^', '_', '='])) { dem.loi.push(format!("TeX ${}$: có Tab hoặc hình nằm giữa hai dấu $", t.replace('\0', " ").chars().take(80).collect::<String>())) }
            continue;
        }
        match crate::an_toan(|| mtef::tu_tex(&t)) {
            Err(e) => dem.loi.push(format!("TeX ${}$: {e}", t.chars().take(80).collect::<String>())),
            Ok(b) => {
                let a = vt[&k.get(0).unwrap().start()]; let z = a + k.get(0).unwrap().as_str().chars().count();
                let mut xoa: Vec<(usize, usize)> = vec![];
                for x in &m[a..z] { match xoa.last_mut() { Some(l) if l.1 == x.1 => l.1 = x.2, _ => xoa.push((x.1, x.2)) } }
                let e = m[a].3; let r = c.n[e].cha;
                dem.tex += 1;
                let mc = theo.map(|k| k.mau_co(c, c.con(r, "w:rPr"), Some(p), true)); let b = if let Some(x) = mc { to(b, x.0) } else { b };
                viec.push(Viec { ti: mc.map_or(1.0, |x| x.1 / 12.0), mtef: vec![b], cho: Cho::Tex { xoa, rpr: c.con(r, "w:rPr").map_or(String::new(), |x| c.tho(x).into()), tag: c.s[c.n[r].dau..c.n[r].mo_het].into(), mo_t: (c.n[e].dau, c.n[e].mo_het) } });
            }
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Cac cong thuc tim thay trong mot doan
    fn tim(t: &str) -> Vec<String> { let x = format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", thoat(t)); let c = Cay::doc(&x).unwrap(); let (mut v, mut d) = (vec![], Dem::default()); tex_doan(&c, 1, &re_tex(), &mut v, &mut d, None); assert!(d.loi.is_empty(), "{:?}", d.loi); v.iter().map(|v| match &v.cho { Cho::Tex { xoa, .. } => xml::giai(&x[xoa[0].0..xoa.last().unwrap().1]), _ => String::new() }).collect() }
    /// (so cong thuc doi duoc, loi) cua mot doan cho san XML
    fn doan(x: &str) -> (usize, Vec<String>) { let x = format!("<w:p><w:r>{x}</w:r></w:p>"); let c = Cay::doc(&x).unwrap(); let (mut v, mut d) = (vec![], Dem::default()); tex_doan(&c, 1, &re_tex(), &mut v, &mut d, None); (v.len(), d.loi) }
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
}
