//! Doi thong bao ky thuat thanh cau nguoi khong ranh may tinh cung hieu va biet phai lam gi. Dat bien MT_XEM de xem ban goc.
use crate::loi::{Loi, Ma};

/// 12345 -> 12.345
pub fn so(n: usize) -> String { let s = n.to_string(); s.char_indices().flat_map(|(i, c)| (i > 0 && (s.len() - i) % 3 == 0).then_some('.').into_iter().chain([c])).collect() }
pub fn ky_thuat() -> bool { std::env::var_os("MT_XEM").is_some() }
fn co(s: &str, v: &[&str]) -> bool { v.iter().any(|x| s.contains(x)) }

/// Loi cua mot cong thuc
pub fn cong_thuc(s: &str) -> String {
    if ky_thuat() { return s.into(); }
    let (ten, e) = if let Some((a, e)) = s.strip_prefix("TeX ").and_then(|x| x.split_once("$: ")) { (format!("{a}$"), e) }
        else if let Some((a, e)) = s.strip_prefix("Equation \"").and_then(|x| x.split_once("\": ")) { (if a.trim().is_empty() { "Một công thức".into() } else { a.to_string() }, e) }
        else if let Some((a, e)) = s.strip_prefix("Công thức gần chữ \"").and_then(|x| x.split_once("\": ")) { (format!("Công thức gần chữ \"{a}\""), e) }
        else if let Some((_, e)) = s.strip_prefix("một công thức ").and_then(|x| x.split_once(": ")) { ("Một công thức".into(), e) } else { ("Một công thức".into(), s) };
    let vi = if e.contains("chưa cài phần tiếng Việt") { "máy chưa cài tiếng Việt cho MathType. Chạy lại bộ cài TDE Tools và để nguyên dấu tích tiếng Việt.".into() }
        else if e == crate::dot::SAP { "làm MathType bị sập nên được bỏ qua. Hãy gõ lại công thức này bằng MathType.".into() }
        else if e.contains("Tab hoặc hình") { "có Tab hoặc hình nằm giữa hai dấu $. Hãy đưa Tab, hình ra ngoài rồi làm lại.".into() }
        else if let Some(x) = e.strip_prefix("thiếu dấu đóng ") { format!("thiếu dấu đóng {x}. Hãy gõ thêm {x} ở cuối công thức rồi làm lại.") }
        else if e.contains("thiếu \\end") { "gõ thiếu phần kết thúc \\end{...}.".into() }
        else if let Some(x) = e.strip_prefix("chưa hỗ trợ ") { format!("có {x} mà chương trình chưa đọc được. Hãy gõ lại công thức này bằng MathType.") }
        else if co(e, &["chưa hỗ trợ", " lạ"]) { "có ký hiệu chương trình chưa đọc được. Hãy gõ lại công thức này bằng MathType.".into() }
        else if let Some(x) = e.strip_suffix(" liền nhau").and_then(|x| x.strip_prefix("hai ")) { format!("có hai {x} liền nhau nên không rõ ý. Hãy thêm dấu {{ }}, ví dụ x^{{2^3}}.") }
        else if e.contains("quá nhiều tầng") { "lồng nhau quá nhiều tầng. Hãy tách ra cho gọn.".into() }
        else if e.contains("sai kích thước") { "quá dài, MathType không vẽ nổi. Hãy tách làm hai công thức.".into() }
        else if co(e, &["thiếu", "thừa"]) { "gõ thiếu hoặc thừa dấu ngoặc.".into() }
        else if co(e, &["CFB", "cụt", "mất ", "rỗng", "không có mã", "stream", "sector"]) { "đã bị hỏng sẵn trong file. Hãy gõ lại công thức này.".into() }
        else { String::from("MathType không đọc được. Hãy mở ra xem lại.") };
    format!("{ten}: {vi}")
}

/// Loi cua ca file. Them ma moi thi trinh dich bat phai viet cau o day
pub fn ca_file(e: &Loi) -> String {
    if ky_thuat() { return e.chu.clone(); }
    match e.ma {
        Ma::ChuaCaiMt => "Máy chưa cài MathType 7. Hãy cài MathType 7 rồi thử lại.".into(),
        Ma::Sap => { let ma = e.chu.split_once('(').and_then(|x| x.1.split_once(')')).map_or("", |x| x.0); format!("Tâm Đức Education gặp trục trặc với file này. Hãy bấm \"Báo lỗi qua Facebook\" và gửi kèm file. Mã lỗi: {ma}") }
        Ma::MtBan | Ma::QuaPhien => "MathType đang bận hoặc bị treo. Hãy lưu bài, đóng hết Word và MathType rồi thử lại. Vẫn bị thì khởi động lại máy.".into(),
        Ma::MtKhongLen if e.chu.contains("(mã 740)") => "MathType không khởi động được vì đang đặt chạy quyền quản trị. Hãy bấm chuột phải vào MathType.exe, chọn Properties, Compatibility, bỏ dấu \"Run this program as an administrator\" rồi thử lại.".into(),
        Ma::MtKhongLen => "MathType không khởi động được. Hãy mở thử MathType từ menu Start: hiện hộp thoại thì làm theo, không mở được thì khởi động lại máy hoặc cài lại MathType rồi thử lại.".into(),
        Ma::FileHong => "File Word này bị lỗi. Hãy mở bằng Word, lưu thành file mới (Save As) rồi thử lại.".into(),
        Ma::KhongMo => "Không mở được file này. Hãy xem file còn ở chỗ cũ không rồi thử lại.".into(),
        Ma::KhongSaoLuu => "Chưa cất được bản cũ nên không sửa file. Hãy xem ổ đĩa còn chỗ trống không rồi thử lại.".into(),
        Ma::SaoLuuLech => "Bản cũ cất chưa đúng nên không sửa file. Hãy thử lại.".into(),
        Ma::ChiDoc => "File đang bị khóa, không cho sửa. Hãy chép file sang thư mục khác rồi thử lại.".into(),
        Ma::KhongPhaiDocx => "Đây không phải file .docx. File .doc cũ thì mở bằng Word, lưu lại thành .docx rồi thử lại.".into(),
        Ma::DangMo => format!("{}. Hãy đóng file rồi bấm Sửa lại.", e.chu),
        Ma::KhongThay => "Không thấy file này nữa. Có thể file đã bị xóa, đổi tên hoặc chuyển chỗ.".into(),
        Ma::Khac | Ma::RaDangMo => e.chu.clone(),
    }
}

/// Nhu `ca_file` nhung loi file dang mo noi dung chi danh cho hoan tac
pub fn ca_file_hoan_tac(e: &Loi) -> String {
    if e.ma == Ma::DangMo && !ky_thuat() { format!("{}. Hãy đóng file rồi bấm Hoàn tác lại.", e.chu) } else { ca_file(e) }
}

/// Gom cac dong giong nhau
pub fn gom(v: &[String]) -> Vec<String> {
    use std::collections::HashMap;
    let mut dem: HashMap<String, usize> = HashMap::new(); let mut thu_tu: Vec<String> = vec![];
    for x in v { let x = cong_thuc(x); if !dem.contains_key(&x) { thu_tu.push(x.clone()); } *dem.entry(x).or_insert(0) += 1; }
    thu_tu.into_iter().map(|x| { let n = dem[&x]; match x.strip_prefix("Một công thức") { Some(d) if n > 1 => format!("{n} công thức{d}"), _ if n > 1 => format!("{x} ({n} chỗ)"), _ => x } }).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn loi_hoan_tac_khi_file_dang_mo() {
        let e = Loi::moi(Ma::DangMo, "File đang mở trong Word");
        assert_eq!(ca_file_hoan_tac(&e), "File đang mở trong Word. Hãy đóng file rồi bấm Hoàn tác lại.");
        assert!(ca_file_hoan_tac(&Loi::moi(Ma::KhongThay, "x")).starts_with("Không thấy file"));
    }
}
