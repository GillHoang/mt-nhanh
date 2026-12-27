//! Xem trước trước khi sửa: chỉ đọc file, không ghi file người dùng hay tạo sao lưu.
//! Nhanh: không gọi MathType. Đầy đủ: xếp thử theo format, có gọi MathType và chỉ tạo bản tạm.
use crate::{che, chuan_bi_form_xem, docx::{self, TaiLieu}, form, loi::Loi, loinoi, nguon, ten_nguon};
use serde_json::{json, Value};
use std::path::Path;

pub const KIEU_NHANH: &str = "nhanh";
pub const KIEU_DAY_DU: &str = "day_du";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DemKq {
    pub tex: usize, pub eq: usize, pub cu: usize, pub mt: usize, pub san: usize, pub chu: usize,
    pub mat_ngoac: usize, pub so: usize, pub bang: usize, pub tong: usize, pub loi: usize, pub tran: usize, pub bang_loi: usize,
}
impl DemKq {
    fn tu(d: &docx::Dem, tong: usize) -> Self {
        DemKq { tex: d.tex, eq: d.eq, cu: d.cu, mt: d.mt, san: d.san, chu: d.chu, mat_ngoac: d.mat_ngoac, so: d.so, bang: d.bang, tong, loi: d.loi.len(), tran: d.tran.len(), bang_loi: d.bang_loi.len() }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LamNguonKq { pub moi: usize, pub giu: usize, pub thay: usize, pub the: usize, pub xoa: bool, pub doi: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct NguonKq { pub chua: usize, pub ke: Vec<(String, usize)>, pub se_lam: Option<LamNguonKq> }
#[derive(Clone, Debug, PartialEq)]
pub struct FormatKq { pub ma: String, pub ten: String, pub dem: [usize; 4], pub doan: usize, pub phan: usize }
#[derive(Clone, Debug, PartialEq)]
pub struct Kq {
    pub file: String, pub kieu: String, pub ma: i32, pub se_doi: usize, pub dem: DemKq, pub canh: Vec<String>,
    pub format: Option<FormatKq>, pub nguon: Option<NguonKq>, pub loi: Option<String>,
}
impl Kq {
    fn loi(f: &Path, kieu: &str, e: Loi) -> Kq {
        Kq { file: f.display().to_string(), kieu: kieu.into(), ma: 2, se_doi: 0, dem: DemKq::default(), canh: vec![], format: None, nguon: None, loi: Some(loinoi::ca_file(&e)) }
    }
    pub fn json(&self) -> Value {
        let dem = json!({ "tex": self.dem.tex, "eq": self.dem.eq, "cu": self.dem.cu, "mt": self.dem.mt, "san": self.dem.san, "chu": self.dem.chu, "mat_ngoac": self.dem.mat_ngoac, "so": self.dem.so, "bang": self.dem.bang, "tong": self.dem.tong, "loi": self.dem.loi, "tran": self.dem.tran, "bang_loi": self.dem.bang_loi });
        let format = self.format.as_ref().map_or(Value::Null, |f| json!({ "ma": f.ma, "ten": f.ten, "dem": f.dem, "doan": f.doan, "phan": f.phan }));
        let nguon = self.nguon.as_ref().map_or(Value::Null, |n| {
            let se = n.se_lam.as_ref().map_or(Value::Null, |l| json!({ "moi": l.moi, "giu": l.giu, "thay": l.thay, "the": l.the, "xoa": l.xoa, "doi": l.doi }));
            json!({ "chua": n.chua, "ke": n.ke.iter().map(|(t, c)| json!([t, c])).collect::<Vec<_>>(), "se_lam": se })
        });
        json!({ "file": &self.file, "kieu": &self.kieu, "ma": self.ma, "se_doi": self.se_doi, "dem": dem, "canh": &self.canh, "format": format, "nguon": nguon, "loi": &self.loi })
    }
}

fn se_doi(d: &TaiLieu) -> usize { d.tong() + d.dem.mat_ngoac }
fn canh_nguon(f: &Path, ng: &Option<(String, nguon::Che)>, ten: Option<&str>, ro: bool, k: &nguon::Bao) -> Vec<String> {
    let mut v = vec![];
    let Some(_) = ng else { return v; };
    if let nguon::Che::Cu(x) = che(ng) { if k.thay == 0 { v.push(format!("không có câu nào mang nguồn ({x})")); } }
    if ro && k.moi + k.thay + k.giu == 0 && ten != Some("") { v.push("không thấy câu nào. Mỗi câu phải bắt đầu bằng \"Câu 1:\"".into()); }
    if !ro && k.the == 0 { v.push(format!("Có tên file \"{}\" không giống nguồn đề nên chưa ghi nguồn. Hãy đổi tên file, ví dụ GK2 25-26 THPT Duy Tân, hoặc gõ dòng [NGUỒN] GK2 25-26 THPT Duy Tân ở đầu file.", f.file_stem().unwrap_or_default().to_string_lossy())); }
    v
}
fn nguon_tu_bao(f: &Path, ng: &Option<(String, nguon::Che)>, ten: Option<&str>, ro: bool, k: &nguon::Bao) -> (Option<NguonKq>, Vec<String>) {
    let co = ng.is_some() || k.moi + k.thay > 0;
    let xoa = ng.is_some() && ten == Some("") && k.thay > 0;
    let doi = ng.is_some() && matches!(che(ng), nguon::Che::Cu(_)) && !xoa && k.thay > 0;
    let se = co.then_some(LamNguonKq { moi: k.moi, giu: k.giu, thay: k.thay, the: k.the, xoa, doi });
    let canh = if ng.is_some() { canh_nguon(f, ng, ten, ro, k) } else { vec![] };
    (Some(NguonKq { chua: k.chua, ke: k.ke.clone(), se_lam: se }), canh)
}
fn canh_tu_dem(d: &docx::Dem, loi: &[String], tran: &[(String, f64, f64)], them: Vec<String>) -> Vec<String> {
    let mut v: Vec<String> = loinoi::gom(loi);
    for x in &d.bang_loi { v.push(x.clone()); }
    for (g, w, dep) in tran {
        let gan = if g.is_empty() { String::new() } else { format!(" gần chữ \"{g}\"") };
        v.push(format!("Công thức dài hơn dòng{gan}: dài {:.1} cm, dòng chỉ {:.1} cm", w / 28.3465, dep / 28.3465));
    }
    v.extend(them); v
}
fn nguon_nhanh(f: &Path, d: &TaiLieu, ng: &Option<(String, nguon::Che)>) -> (Option<NguonKq>, Vec<String>) {
    match ng {
        Some(_) => { let (ten, ro) = ten_nguon(f, ng); match nguon::ghi(d.goc(), ten.as_deref(), &che(ng)) { Ok((_, k)) => nguon_tu_bao(f, ng, ten.as_deref(), ro, &k), Err(e) => (None, vec![loinoi::ca_file(&e)]) } }
        None => match nguon::xem(d.goc()) { Ok(b) => (Some(NguonKq { chua: b.chua, ke: b.ke, se_lam: None }), vec![]), Err(e) => (None, vec![loinoi::ca_file(&e)]) },
    }
}

/// Xem trước nhanh: chỉ đọc file, không gọi MathType
pub fn xem_nhanh(f: &Path, theo: bool, ng: &Option<(String, nguon::Che)>) -> Kq {
    let d = match TaiLieu::doc(f, theo) { Ok(d) => d, Err(e) => return Kq::loi(f, KIEU_NHANH, e) };
    let (nguon, canh_ng) = nguon_nhanh(f, &d, ng);
    let canh = canh_tu_dem(&d.dem, &d.dem.loi, &d.dem.tran, canh_ng);
    let ma = if canh.is_empty() { 0 } else { 1 };
    Kq { file: f.display().to_string(), kieu: KIEU_NHANH.into(), ma, se_doi: se_doi(&d), dem: DemKq::tu(&d.dem, d.tong()), canh, format: None, nguon, loi: None }
}

/// Xem trước đầy đủ theo format: có gọi MathType, dùng cùng phần chuẩn bị với `lam_form`, không ghi file đích
pub fn xem_day_du(f: &Path, mau: form::Mau, ng: &Option<(String, nguon::Che)>) -> Kq {
    let d = match TaiLieu::doc(f, false) { Ok(d) => d, Err(e) => return Kq::loi(f, KIEU_DAY_DU, e) };
    let cb = match chuan_bi_form_xem(f, &d, mau, ng) { Ok(cb) => cb, Err(e) => return Kq::loi(f, KIEU_DAY_DU, e) };
    // Đo tràn lề trên bản cuối sau khi xếp, vì công thức TeX/Equation chưa có shape dùng để đo ở file gốc
    let cuoi = match TaiLieu::doc_bytes(&cb.bytes, false) { Ok(x) => x.dem, Err(e) => return Kq::loi(f, KIEU_DAY_DU, e) };
    let (nguon, mut canh) = nguon_tu_bao(f, ng, cb.ten.as_deref(), cb.ro, &cb.kn);
    let mut tat = canh_tu_dem(&d.dem, &cb.loi, &cuoi.tran, cb.bao.canh); tat.append(&mut canh);
    let ma = if tat.is_empty() { 0 } else { 1 };
    let format = FormatKq { ma: mau.ma().into(), ten: mau.ten().into(), dem: cb.bao.dem, doan: cb.bao.doan, phan: cb.bao.phan };
    let mut dem = DemKq::tu(&d.dem, d.tong()); dem.tran = cuoi.tran.len();
    Kq { file: f.display().to_string(), kieu: KIEU_DAY_DU.into(), ma, se_doi: se_doi(&d), dem, canh: tat, format: Some(format), nguon, loi: None }
}

/// Chọn mức xem trước theo tham số: có format thì đầy đủ, không có thì nhanh
pub fn xem(f: &Path, theo: bool, mau: Option<form::Mau>, ng: &Option<(String, nguon::Che)>) -> Kq {
    match mau { Some(m) => xem_day_du(f, m, ng), None => xem_nhanh(f, theo, ng) }
}
/// Boc an_toan cho lan chay xem truoc: file/template la lam panic cung thanh loi co thong bao, khong keo sap tien trinh
pub fn xem_an_toan(f: &Path, theo: bool, mau: Option<form::Mau>, ng: &Option<(String, nguon::Che)>) -> Kq {
    match crate::an_toan(|| Ok::<Kq, Loi>(xem(f, theo, mau, ng))) {
        Ok(k) => k,
        Err(e) => Kq::loi(f, if mau.is_some() { KIEU_DAY_DU } else { KIEU_NHANH }, e),
    }
}

fn so(v: &Value) -> usize { v.as_u64().unwrap_or(0) as usize }
fn them_format(s: &mut String, v: &Value) {
    let Some(f) = v["format"].as_object() else { return };
    let dem = f["dem"].as_array(); let n = |i: usize| dem.and_then(|a| a.get(i)).map_or(0, so);
    s.push_str(&format!("  Format {}: {} câu: {} TN, {} ĐS, {} TLN, {} TL\n", f["ten"].as_str().unwrap_or(""), n(0) + n(1) + n(2) + n(3), n(0), n(1), n(2), n(3)));
    if so(&f["doan"]) > 0 { s.push_str(&format!("  Có {} câu không ghi thẻ, chương trình tự đoán loại.\n", so(&f["doan"]))); }
    if so(&f["phan"]) > 0 { s.push_str(&format!("  Sẽ sửa {} tiêu đề phần cho khớp số câu thật.\n", so(&f["phan"]))); }
}
fn them_nguon(s: &mut String, v: &Value) {
    let Some(ng) = v["nguon"].as_object() else { return };
    if let Some(se) = ng["se_lam"].as_object() {
        let (moi, thay, giu, chua) = (so(&se["moi"]), so(&se["thay"]), so(&se["giu"]), so(&ng["chua"]));
        if moi + thay == 0 { s.push_str(&format!("  Nguồn: không thay đổi (giữ {giu} câu; {chua} câu chưa có nguồn).\n")); }
        else if se["xoa"].as_bool().unwrap_or(false) { s.push_str(&format!("  Nguồn: sẽ xoá nguồn ở {thay} câu, giữ {giu} câu; {chua} câu chưa có nguồn.\n")); }
        else if se["doi"].as_bool().unwrap_or(false) { s.push_str(&format!("  Nguồn: sẽ đổi nguồn ở {thay} câu, giữ {giu} câu; {chua} câu chưa có nguồn.\n")); }
        else { s.push_str(&format!("  Nguồn: sẽ ghi mới {moi} câu, thay/xoá {thay} câu, giữ {giu} câu; {chua} câu chưa có nguồn.\n")); }
    } else if so(&ng["chua"]) > 0 || ng["ke"].as_array().is_some_and(|a| !a.is_empty()) {
        let ke: Vec<String> = ng["ke"].as_array().map_or(vec![], |a| a.iter().filter_map(|x| { let p = x.as_array()?; Some(format!("{} ({} câu)", p.first()?.as_str()?, so(p.get(1)?))) }).collect());
        s.push_str(&format!("  Nguồn hiện có: {} câu chưa có nguồn{}\n", so(&ng["chua"]), if ke.is_empty() { String::new() } else { format!("; {}", ke.join(", ")) }));
    }
}
fn them_thay_doi(s: &mut String, v: &Value) {
    let d = &v["dem"]; let sd = so(&v["se_doi"]); let mat = so(&d["mat_ngoac"]);
    let mut phan: Vec<String> = [("tex", "TeX"), ("eq", "Equation Word"), ("cu", "công thức cũ"), ("mt", "MathType khác font")].into_iter().filter_map(|(k, ten)| { let n = so(&d[k]); (n > 0).then(|| format!("{n} {ten}")) }).collect();
    if mat > 0 { phan.push(format!("{mat} ảnh công thức cũ sẽ vẽ lại")); }
    if sd > 0 { s.push_str(&format!("  Sẽ đổi {sd} công thức: {}.\n", phan.join(", "))); }
    let chuan = so(&d["san"]).saturating_sub(mat); if chuan > 0 { s.push_str(&format!("  Số công thức đã đúng chuẩn: {chuan}.\n")); }
    let bang = so(&d["bang"]); if bang > 0 { s.push_str(&format!("  Sẽ đổi {bang} bảng TeX thành bảng Word.\n")); }
    let se_so = so(&d["so"]); if se_so > 0 { s.push_str(&format!("  Sẽ đổi số ở {se_so} tiêu đề phần thành chữ thường.\n")); }
    if sd == 0 && bang == 0 && se_so == 0 {
        let co_nguon = v["nguon"]["se_lam"].as_object().is_some_and(|se| so(&se["moi"]) + so(&se["thay"]) > 0);
        if v["kieu"].as_str() == Some(KIEU_DAY_DU) { s.push_str("  Không có công thức, bảng TeX hay tiêu đề nào cần đổi.\n"); }
        else if !co_nguon { s.push_str("  Không có gì phải đổi.\n"); }
    }
}
/// Chuyển kết quả JSON thành chữ để hiện cho người dùng (CLI và ô chi tiết)
pub fn chu_json(v: &Value) -> String {
    let mut s = format!("{}\n", v["file"].as_str().unwrap_or(""));
    if let Some(e) = v["loi"].as_str() { s.push_str(&format!("  LỖI: {e}\n")); return s; }
    s.push_str(if v["kieu"].as_str() == Some(KIEU_DAY_DU) { "  Xem trước đầy đủ (format, đã gọi MathType; không ghi file)\n" } else { "  Xem trước nhanh (chưa gồm MathType; không ghi file)\n" });
    them_thay_doi(&mut s, v); them_format(&mut s, v); them_nguon(&mut s, v);
    let canh: Vec<&str> = v["canh"].as_array().map_or(vec![], |a| a.iter().filter_map(Value::as_str).collect());
    if canh.is_empty() { s.push_str("  Không thấy chỗ nào cần xem lại.\n"); }
    else { s.push_str(&format!("  Có {} chỗ cần xem lại:\n", canh.len())); for x in canh { s.push_str(&format!("  - {x}\n")); } }
    s
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::{fs, io::Write, path::PathBuf};
    fn file_mau(ten: &str, chu: &str) -> PathBuf {
        let g = std::env::temp_dir().join(format!("mtn_xt_{ten}_{}", std::process::id())); let _ = fs::remove_dir_all(&g); fs::create_dir_all(&g).unwrap();
        let f = g.join("a.docx"); let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        let ct = r#"<Types><Default Extension="xml" ContentType="application/xml"/></Types>"#; let xml = format!(r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t xml:space="preserve">{chu}</w:t></w:r></w:p></w:body></w:document>"#);
        z.start_file("[Content_Types].xml", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(ct.as_bytes()).unwrap();
        z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(xml.as_bytes()).unwrap();
        fs::write(&f, z.finish().unwrap().into_inner()).unwrap(); f
    }
    #[test] fn nhanh_ma_va_json() {
        let f = file_mau("sach", "Chỉ có chữ"); let kq = xem_nhanh(&f, false, &None); assert_eq!((kq.ma, kq.se_doi, kq.canh.len(), kq.format.is_some()), (0, 0, 0, false));
        let v = kq.json(); let mut khoa: Vec<_> = v.as_object().unwrap().keys().cloned().collect(); khoa.sort(); assert_eq!(khoa, ["canh", "dem", "file", "format", "kieu", "loi", "ma", "nguon", "se_doi"]);
        assert_eq!(v["ma"], 0); assert_eq!(v["kieu"], KIEU_NHANH); assert_eq!(v["format"], Value::Null); assert!(chu_json(&v).contains("Không có gì phải đổi"));
        let hong = file_mau("loi", r"Tính $\khongco{x}$ rồi"); let k = xem_nhanh(&hong, false, &None); assert_eq!(k.ma, 1); assert!(!k.canh.is_empty());
        let x = xem_nhanh(Path::new("khong-co-file-nay.docx"), false, &None); assert_eq!(x.ma, 2); assert!(x.loi.is_some()); assert!(chu_json(&x.json()).contains("LỖI:"));
        for p in [&f, &hong] { fs::remove_dir_all(p.parent().unwrap()).unwrap(); }
    }
    #[test] fn nguon_trong_xem_truoc() {
        let f = file_mau("nguon", "Câu 1: Hỏi"); let goc = fs::read(&f).unwrap(); let ng = Some(("GK2 25-26 A".to_string(), nguon::Che::Moi));
        let k = xem_nhanh(&f, false, &ng); assert_eq!(k.ma, 0); let n = k.nguon.unwrap(); assert_eq!(n.se_lam.unwrap().moi, 1);
        let cu = Some(("GK2 25-26 A".to_string(), nguon::Che::Cu(nguon::khoa("khác")))); let k = xem_nhanh(&f, false, &cu); assert_eq!(k.ma, 1); assert!(k.canh.iter().any(|x| x.contains("không có câu nào mang nguồn")));
        assert_eq!(fs::read(&f).unwrap(), goc); fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test] fn nguon_xoa_va_doi() {
        let f = file_mau("nguon_cu", "Câu 1: (GK2 25-26 A) Hỏi");
        let xoa = Some((String::new(), nguon::Che::Cu(nguon::khoa("GK2 25-26 A"))));
        let k = xem_nhanh(&f, false, &xoa); assert_eq!(k.ma, 0); let se = k.nguon.as_ref().unwrap().se_lam.as_ref().unwrap(); assert!(se.xoa && !se.doi && se.thay == 1);
        assert!(chu_json(&k.json()).contains("sẽ xoá nguồn ở 1 câu"));
        let doi = Some(("GK2 25-26 B".to_string(), nguon::Che::Cu(nguon::khoa("GK2 25-26 A"))));
        let k = xem_nhanh(&f, false, &doi); let se = k.nguon.as_ref().unwrap().se_lam.as_ref().unwrap(); assert!(se.doi && !se.xoa && se.thay == 1);
        assert!(chu_json(&k.json()).contains("sẽ đổi nguồn ở 1 câu"));
        fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test] fn tom_tat_bang_so_va_anh_cu() {
        let bang = file_mau("bang", r"\begin{tabular}{c}Điểm\end{tabular}");
        let k = xem_nhanh(&bang, false, &None); assert_eq!((k.se_doi, k.dem.bang), (0, 1)); let t = chu_json(&k.json());
        assert!(t.contains("Sẽ đổi 1 bảng TeX thành bảng Word") && !t.contains("Không có gì phải đổi"), "{t}");
        let so = file_mau("so", "PHẦN II. ($2$ điểm)");
        let k = xem_nhanh(&so, false, &None); assert_eq!((k.se_doi, k.dem.so), (0, 1)); let t = chu_json(&k.json());
        assert!(t.contains("Sẽ đổi số ở 1 tiêu đề phần") && !t.contains("Không có gì phải đổi"), "{t}");
        let v = json!({"file":"a.docx","kieu":KIEU_NHANH,"ma":0,"se_doi":2,"dem":{"tex":0,"eq":0,"cu":0,"mt":0,"san":2,"chu":0,"mat_ngoac":2,"so":0,"bang":0,"tong":0,"loi":0,"tran":0,"bang_loi":0},"canh":[],"format":null,"nguon":null,"loi":null});
        let t = chu_json(&v); assert!(t.contains("2 ảnh công thức cũ sẽ vẽ lại") && !t.contains("đã đúng chuẩn 2"), "{t}");
        for p in [&bang, &so] { fs::remove_dir_all(p.parent().unwrap()).unwrap(); }
    }
    #[test] fn day_du_format_khong_ghi_file() {
        let f = file_mau("format", "Câu 1: [TL] Hỏi"); let goc = fs::read(&f).unwrap(); let ds = |g: &Path| { let mut v: Vec<_> = fs::read_dir(g).unwrap().map(|x| x.unwrap().file_name()).collect(); v.sort(); v };
        let truoc = ds(f.parent().unwrap()); let k = xem(&f, false, Some(form::Mau::Sach), &None);
        assert_eq!(k.kieu, KIEU_DAY_DU); assert!(k.loi.is_none(), "{:?}", k.loi); assert_eq!(k.ma, 0, "{:?}", k.canh);
        let ff = k.format.as_ref().unwrap(); assert_eq!((ff.ma.as_str(), ff.dem), ("sach", [0, 0, 0, 1])); assert_eq!(fs::read(&f).unwrap(), goc); assert_eq!(ds(f.parent().unwrap()), truoc);
        let v = k.json(); assert!(v["format"].is_object()); let t = chu_json(&v);
        assert!(t.contains("Format Soạn sách: 1 câu: 0 TN, 0 ĐS, 0 TLN, 1 TL") && t.contains("Không có công thức, bảng TeX hay tiêu đề nào cần đổi.") && !t.contains("Không có gì phải đổi."), "{t}");
        fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test] fn tom_tat_khong_mau_thuan_voi_nguon() {
        let f = file_mau("chi_nguon", "Câu 1: Hỏi"); let ng = Some(("GK2 25-26 A".to_string(), nguon::Che::Moi));
        let k = xem_nhanh(&f, false, &ng); let t = chu_json(&k.json());
        assert!(t.contains("sẽ ghi mới 1 câu") && !t.contains("Không có gì phải đổi."), "{t}");
        let f2 = file_mau("xoa_khong", "Câu 1: (GK2 25-26 A) Hỏi"); let ng2 = Some((String::new(), nguon::Che::Moi));
        let k = xem_nhanh(&f2, false, &ng2); let se = k.nguon.as_ref().unwrap().se_lam.as_ref().unwrap();
        assert!(!se.xoa && !se.doi && se.thay == 0); let t = chu_json(&k.json());
        assert!(t.contains("Nguồn: không thay đổi") && !t.contains("sẽ xoá nguồn"), "{t}");
        for p in [&f, &f2] { fs::remove_dir_all(p.parent().unwrap()).unwrap(); }
    }
}
