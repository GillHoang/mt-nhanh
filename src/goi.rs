//! Goi .docx (zip): mo co gioi han, doc tung phan, lien ket giua cac phan. Dung chung cho docx, form, nguon.
use crate::{loi::{Loi, Ma}, xml::Cay};
use std::{collections::HashMap, io::{Cursor, Read}};
use zip::ZipArchive;

/// Mot phan XML/rels giai nen ra qua co nay thi khong nhan: file nho xiu van co the phinh thanh hang chuc GB lam treo may. De that ca nghin cau chi vai chuc MB
const TOI_DA: u64 = if cfg!(test) { 1 << 20 } else { 64 << 20 };
/// Part nhị phân (ảnh, ole, media): giới hạn riêng cao hơn để file hợp lệ có media lớn không bị từ chối oan
const TOI_DA_NP: u64 = if cfg!(test) { 4 << 20 } else { 256 << 20 };
/// Tổng dung lượng giải nén khai báo của cả file (XML + media + tệp nhúng): chặn file nhiều phần nhỏ cộng lại thành quá lớn
pub const TONG_TOI_DA: u64 = if cfg!(test) { 8 << 20 } else { 256 << 20 };
/// Số phần tối đa trong file người dùng: sách nhiều công thức sau khi thay MathType có thể ~2 phần/công thức (WMF + OLE), thực tế đã gặp 9.599 phần
pub const SO_PHAN_TOI_DA_MAY: usize = 50_000;
/// Số phần tối đa trong một file .docx (bản test dùng ngưỡng nhỏ để chạy nhanh)
pub const SO_PHAN_TOI_DA: usize = if cfg!(test) { 64 } else { SO_PHAN_TOI_DA_MAY };
fn la_xml_hoac_rels(t: &str) -> bool { let b = t.as_bytes(); (b.len() >= 4 && b[b.len() - 4..].eq_ignore_ascii_case(b".xml")) || (b.len() >= 5 && b[b.len() - 5..].eq_ignore_ascii_case(b".rels")) }
fn gioi_han(t: &str) -> u64 { if la_xml_hoac_rels(t) { TOI_DA } else { TOI_DA_NP } }
pub type Zip<'a> = ZipArchive<Cursor<&'a [u8]>>;
/// Lien ket: vi tri cua the trong file .rels de xoa hay sua
pub struct Rel { pub kieu: String, pub dich: String, pub ngoai: bool, pub cho: (usize, usize) }

fn kiem_ngan_sach_voi(so_phan: usize, tong: u64, max_phan: usize, max_tong: u64) -> Result<(), Loi> {
    if so_phan > max_phan { return Err(format!("File có quá nhiều phần ({so_phan} > {max_phan}) nên không mở. Hãy tách làm nhiều file.").into()); }
    if tong > max_tong { return Err(format!("File này giải nén ra quá lớn ({} MB > {} MB) nên không mở. Hãy tách làm nhiều file.", tong >> 20, max_tong >> 20).into()); }
    Ok(())
}
pub fn mo(goc: &[u8]) -> Result<Zip<'_>, Loi> {
    let mut z = ZipArchive::new(Cursor::new(goc)).map_err(|_| Loi::moi(Ma::KhongPhaiDocx, "không phải file .docx (file .doc cũ: mở bằng Word rồi Lưu thành .docx)"))?;
    // chi xet cac phan phai doc; phim, anh lon chen trong file thi duoc chep nguyen, khong giai nen
    let mut tong = 0u64;
    for i in 0..z.len() {
        if let Ok(f) = z.by_index_raw(i) {
            tong = tong.saturating_add(f.size());
            if f.size() > TOI_DA && la_xml_hoac_rels(&ten(&f)) { return Err(format!("File này giải nén ra quá lớn ({} MB) nên không mở. Hãy tách làm nhiều file.", f.size() >> 20).into()); }
        }
    }
    kiem_ngan_sach_voi(z.len(), tong, SO_PHAN_TOI_DA, TONG_TOI_DA)?;
    Ok(z)
}
/// Ten mot phan. Ten ghi sai ma chu thi van lay duoc de con chep nguyen
pub fn ten<R: Read>(f: &zip::read::ZipFile<R>) -> String { f.name().map_or_else(|_| String::from_utf8_lossy(f.name_raw()).into_owned(), |x| x.into_owned()) }
/// None: khong co, hong, hoac qua lon (kich thuoc khai trong dau goi co the gian)
pub fn lay(z: &mut Zip, t: &str) -> Option<Vec<u8>> { let g = gioi_han(t); let mut o = vec![]; z.by_name(t).ok()?.take(g + 1).read_to_end(&mut o).ok()?; (o.len() as u64 <= g).then_some(o) }
/// Như lay nhưng nói rõ vì sao không lấy được (thiếu file, đọc lỗi, quá lớn)
pub fn lay_loi(z: &mut Zip, t: &str) -> Result<Vec<u8>, String> {
    let g = gioi_han(t); let mut o = vec![];
    let f = z.by_name(t).map_err(|_| format!("file thiếu {t}"))?;
    f.take(g + 1).read_to_end(&mut o).map_err(|e| format!("không đọc được {t}: {e}"))?;
    if o.len() as u64 > g { return Err(format!("phần {t} quá lớn (> {} MB) nên không xử lý được", g >> 20)); }
    Ok(o)
}
pub fn lay_chu(z: &mut Zip, t: &str) -> Option<String> { lay(z, t).map(|b| String::from_utf8_lossy(&b).into_owned()) }

pub fn ten_rels(p: &str) -> String { let (a, b) = p.rsplit_once('/').unwrap_or(("", p)); format!("{a}/_rels/{b}.rels") }
/// Duong dan that cua mot lien ket t nam trong phan
pub fn duong(phan: &str, t: &str) -> String {
    if let Some(x) = t.strip_prefix('/') { return x.into(); }
    let mut v: Vec<&str> = phan.split('/').collect(); v.pop(); for x in t.split('/') { match x { ".." => { v.pop(); } "." => {} _ => v.push(x) } } v.join("/")
}
pub fn ds_rels(s: &str) -> Result<HashMap<String, Rel>, Loi> {
    let c = Cay::doc(s)?; Ok((1..c.n.len()).filter(|&i| c.ten(i).ends_with("Relationship")).filter_map(|i| Some((c.tt(i, "Id")?, Rel { kieu: c.tt(i, "Type").unwrap_or_default(), dich: c.tt(i, "Target")?, ngoai: c.tt(i, "TargetMode").is_some_and(|x| x == "External"), cho: (c.n[i].dau, c.n[i].cuoi) }))).collect())
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::io::Write;
    fn goi(n: usize) -> Vec<u8> { let mut z = zip::ZipWriter::new(Cursor::new(vec![])); z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(&vec![b' '; n]).unwrap(); z.finish().unwrap().into_inner() }
    #[test] fn phinh_to() {
        let t = TOI_DA as usize; let vua = goi(t); assert_eq!(lay(&mut mo(&vua).unwrap(), "word/document.xml").unwrap().len(), t);
        let to = goi(t + 1); assert!(to.len() < 10_000); assert!(mo(&to).err().is_some_and(|e| e.chu.contains("quá lớn")));
        // khai gian kich thuoc trong dau goi: doc toi gioi han thi dung
        let (that, gian) = ((t as u32 + 1).to_le_bytes(), 10u32.to_le_bytes()); let mut x = to.clone(); let mut n = 0; for i in 0..x.len() - 4 { if x[i..i + 4] == that { x[i..i + 4].copy_from_slice(&gian); n += 1 } } assert!(n > 0);
        assert!(lay(&mut mo(&x).unwrap(), "word/document.xml").is_none());
    }
    /// N6: part nhị phân dùng trần riêng cao hơn XML, và báo rõ khi quá lớn
    #[test] fn nhi_phan_co_tran_rieng() {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![])); z.start_file("word/media/a.bin", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(&vec![0u8; TOI_DA as usize + 1]).unwrap(); let b = z.finish().unwrap().into_inner();
        assert_eq!(lay(&mut mo(&b).unwrap(), "word/media/a.bin").unwrap().len(), TOI_DA as usize + 1);
        let mut z = zip::ZipWriter::new(Cursor::new(vec![])); z.start_file("word/media/big.bin", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(&vec![0u8; TOI_DA_NP as usize + 1]).unwrap(); let b = z.finish().unwrap().into_inner();
        assert!(lay(&mut mo(&b).unwrap(), "word/media/big.bin").is_none());
        assert!(lay_loi(&mut mo(&b).unwrap(), "word/media/big.bin").unwrap_err().contains("quá lớn"));
    }
    /// SEC-2: nhiều phần nhỏ dưới ngưỡng từng phần nhưng vượt tổng hoặc quá số phần thì từ chối
    #[test] fn ngan_sach_tong_va_so_phan() {
        assert!(kiem_ngan_sach_voi(10, 100, 10, 100).is_ok());
        assert!(kiem_ngan_sach_voi(11, 100, 10, 100).unwrap_err().chu.contains("quá nhiều phần"));
        assert!(kiem_ngan_sach_voi(10, 101, 10, 100).unwrap_err().chu.contains("quá lớn"));
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for i in 0..(SO_PHAN_TOI_DA + 1) { z.start_file(format!("word/f{i}.xml"), zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b" ").unwrap(); }
        let b = z.finish().unwrap().into_inner(); assert!(mo(&b).err().is_some_and(|e| e.chu.contains("quá nhiều phần")));
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        let n = (SO_PHAN_TOI_DA / 2).max(2); let co = TONG_TOI_DA as usize / n + 1024;
        for i in 0..n { z.start_file(format!("word/t{i}.xml"), zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(&vec![b' '; co]).unwrap(); }
        let b = z.finish().unwrap().into_inner(); assert!(mo(&b).err().is_some_and(|e| e.chu.contains("quá lớn")));
        // sách thật 8.164 công thức sinh ~9.599 phần (mỗi công thức WMF + OLE) phải mở được
        assert!(kiem_ngan_sach_voi(9_599, 64 << 20, SO_PHAN_TOI_DA_MAY, 256 << 20).is_ok());
    }
    #[test] fn duong_dan() {
        assert_eq!(duong("word/document.xml", "media/a.png"), "word/media/a.png"); assert_eq!(duong("word/document.xml", "../x/a.bin"), "x/a.bin"); assert_eq!(duong("word/document.xml", "/word/./a"), "word/./a"); assert_eq!(ten_rels("word/document.xml"), "word/_rels/document.xml.rels");
        let r = ds_rels(r#"<Relationships><Relationship Id="a" Type="t" Target="x"/><Relationship Id="b" Type="t" Target="http://y" TargetMode="External"/></Relationships>"#).unwrap(); assert!(!r["a"].ngoai && r["b"].ngoai && r["a"].dich == "x" && r["a"].cho.0 == 15);
    }
}
