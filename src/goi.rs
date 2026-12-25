//! Goi .docx (zip): mo co gioi han, doc tung phan, lien ket giua cac phan. Dung chung cho docx, form, nguon.
use crate::{loi::{Loi, Ma}, xml::Cay};
use std::{collections::HashMap, io::{Cursor, Read}};
use zip::ZipArchive;

/// Mot phan giai nen ra qua co nay thi khong mo: file nho xiu van co the phinh thanh hang chuc GB lam treo may. De that ca nghin cau chi vai chuc MB
const TOI_DA: u64 = if cfg!(test) { 1 << 20 } else { 256 << 20 };
pub type Zip<'a> = ZipArchive<Cursor<&'a [u8]>>;
/// Lien ket: vi tri cua the trong file .rels de xoa hay sua
pub struct Rel { pub kieu: String, pub dich: String, pub ngoai: bool, pub cho: (usize, usize) }

pub fn mo(goc: &[u8]) -> Result<Zip<'_>, Loi> {
    let mut z = ZipArchive::new(Cursor::new(goc)).map_err(|_| Loi::moi(Ma::KhongPhaiDocx, "không phải file .docx (file .doc cũ: mở bằng Word rồi Lưu thành .docx)"))?;
    // chi xet cac phan phai doc; phim, anh lon chen trong file thi duoc chep nguyen, khong giai nen
    for i in 0..z.len() { if let Ok(f) = z.by_index_raw(i) { if f.size() > TOI_DA && [".xml", ".rels"].iter().any(|d| ten(&f).to_lowercase().ends_with(d)) { return Err(format!("File này giải nén ra quá lớn ({} MB) nên không mở. Hãy tách làm nhiều file.", f.size() >> 20).into()); } } }
    Ok(z)
}
/// Ten mot phan. Ten ghi sai ma chu thi van lay duoc de con chep nguyen
pub fn ten<R: Read>(f: &zip::read::ZipFile<R>) -> String { f.name().map_or_else(|_| String::from_utf8_lossy(f.name_raw()).into_owned(), |x| x.into_owned()) }
/// None: khong co, hong, hoac qua lon (kich thuoc khai trong dau goi co the gian)
pub fn lay(z: &mut Zip, t: &str) -> Option<Vec<u8>> { let mut o = vec![]; z.by_name(t).ok()?.take(TOI_DA + 1).read_to_end(&mut o).ok()?; (o.len() as u64 <= TOI_DA).then_some(o) }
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
    #[test] fn duong_dan() {
        assert_eq!(duong("word/document.xml", "media/a.png"), "word/media/a.png"); assert_eq!(duong("word/document.xml", "../x/a.bin"), "x/a.bin"); assert_eq!(duong("word/document.xml", "/word/./a"), "word/./a"); assert_eq!(ten_rels("word/document.xml"), "word/_rels/document.xml.rels");
        let r = ds_rels(r#"<Relationships><Relationship Id="a" Type="t" Target="x"/><Relationship Id="b" Type="t" Target="http://y" TargetMode="External"/></Relationships>"#).unwrap(); assert!(!r["a"].ngoai && r["b"].ngoai && r["a"].dich == "x" && r["a"].cho.0 == 15);
    }
}
