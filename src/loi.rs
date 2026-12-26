//! Loi cua ca file, kem ma de chuong trinh biet phai lam gi. Cau chu chi de nguoi doc: sua cau chu khong lam doi viec xu ly.
use std::fmt;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ma { /// khong can xu ly rieng, cau chu da de hieu
    Khac, DangMo, /// cho ghi file moi dang bi chuong trinh khac giu
    RaDangMo, ChiDoc, KhongThay, KhongMo, KhongPhaiDocx, FileHong, KhongSaoLuu, SaoLuuLech, ChuaCaiMt, MtBan, /// MathType khong khoi dong duoc
    MtKhongLen, /// MathType het phien: moi cong thuc sau cung hong nen dung luon
    QuaPhien, /// panic trong chuong trinh
    Sap }
#[derive(Clone, PartialEq, Debug)]
pub struct Loi { pub ma: Ma, pub chu: String }
impl Ma {
    /// Ten co dinh cho chuong trinh khac doc (--json)
    pub fn ten(self) -> &'static str { match self { Ma::DangMo => "dang_mo", Ma::RaDangMo => "ra_dang_mo", Ma::ChuaCaiMt => "chua_cai_mathtype", Ma::MtKhongLen => "mathtype_khong_len", Ma::MtBan | Ma::QuaPhien => "mathtype_ban", Ma::KhongThay | Ma::KhongMo => "khong_mo_duoc", Ma::KhongPhaiDocx | Ma::FileHong => "file_hong", _ => "khac" } }
}
impl Loi { pub fn moi(ma: Ma, chu: impl Into<String>) -> Self { Loi { ma, chu: chu.into() } } }
impl fmt::Display for Loi { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.chu) } }
impl From<String> for Loi { fn from(s: String) -> Self { Loi::moi(Ma::Khac, s) } }
impl From<&str> for Loi { fn from(s: &str) -> Self { Loi::moi(Ma::Khac, s) } }
/// Loi cua mot cong thuc chi can cau chu
impl From<Loi> for String { fn from(e: Loi) -> Self { e.chu } }

#[cfg(test)]
mod thu {
    use super::*;
    use crate::{goi, loinoi::ca_file, taicho, xml};
    use std::{fs, os::windows::fs::OpenOptionsExt};
    /// Loi that sinh ra o dau thi mang dung ma o do, va cau noi voi nguoi dung dung voi ma
    #[test] fn ma_dung_cho() {
        let g = std::env::temp_dir().join(format!("mtn_loi_{}", std::process::id())); fs::create_dir_all(&g).unwrap(); let f = g.join("a.docx"); let la = |e: Loi, ma: Ma, dau: &str| { assert_eq!(e.ma, ma, "{e}"); assert!(ca_file(&e).starts_with(dau), "{}", ca_file(&e)) };
        la(taicho::doc_rieng(&f).unwrap_err(), Ma::KhongThay, "Không thấy file này nữa"); fs::write(&f, b"x").unwrap();
        { let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&f).unwrap(); let e = taicho::doc_rieng(&f).unwrap_err(); assert!(ca_file(&e).ends_with(". Hãy đóng file rồi bấm Sửa lại.") && !ca_file(&e).contains(',')); la(e, Ma::DangMo, "File đang mở"); }
        let mut p = fs::metadata(&f).unwrap().permissions(); p.set_readonly(true); fs::set_permissions(&f, p.clone()).unwrap(); la(taicho::doc_rieng(&f).unwrap_err(), Ma::ChiDoc, "File đang bị khóa"); #[allow(clippy::permissions_set_readonly_false)] p.set_readonly(false); fs::set_permissions(&f, p).unwrap();
        la(goi::mo(b"x").err().unwrap(), Ma::KhongPhaiDocx, "Đây không phải file .docx"); la(xml::Cay::doc("<a><b></a>").err().unwrap(), Ma::FileHong, "File Word này bị lỗi"); la(xml::ap_dung("abc", vec![(0, 2, String::new()), (1, 3, String::new())]).unwrap_err(), Ma::FileHong, "File Word này bị lỗi");
        la(crate::an_toan::<(), Loi>(|| panic!("co y")).unwrap_err(), Ma::Sap, "Tâm Đức Education gặp trục trặc"); la("câu dễ hiểu".into(), Ma::Khac, "câu dễ hiểu");
        for (ma, dau) in [(Ma::ChuaCaiMt, "Máy chưa cài MathType 7"), (Ma::RaDangMo, "x"), (Ma::MtBan, "MathType đang bận"), (Ma::QuaPhien, "MathType đang bận"), (Ma::MtKhongLen, "MathType không khởi động được"), (Ma::KhongMo, "Không mở được file"), (Ma::KhongSaoLuu, "Chưa cất được bản cũ"), (Ma::SaoLuuLech, "Bản cũ cất chưa đúng")] { la(Loi::moi(ma, "x"), ma, dau) }
        fs::remove_dir_all(&g).unwrap();
    }
}
