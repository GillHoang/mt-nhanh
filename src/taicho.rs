//! Sua thang vao file: kiem file con mo, sao luu, thay file trong mot buoc.
use std::{fs, io::{Read, Write}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}};
use crate::loi::{Loi, Ma};
use windows_sys::Win32::{Foundation::SYSTEMTIME, Storage::FileSystem::ReplaceFileW, System::{RestartManager::*, SystemInformation::GetLocalTime}};

pub const THU_MUC: &str = "Sao lưu MathType";
pub fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn wp(p: &Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }

/// Ten cac chuong trinh dang giu file
fn ai_giu(f: &Path) -> String {
    unsafe {
        let (mut s, mut k) = (0u32, [0u16; 64]); if RmStartSession(&mut s, 0, k.as_mut_ptr()) != 0 { return String::new(); }
        let p = wp(f); let ds = [p.as_ptr()]; let mut v: Vec<RM_PROCESS_INFO> = vec![std::mem::zeroed(); 16]; let (mut can, mut n, mut ly) = (0u32, 16u32, 0u32);
        let ok = RmRegisterResources(s, 1, ds.as_ptr(), 0, std::ptr::null(), 0, std::ptr::null()) == 0 && RmGetList(s, &mut can, &mut n, v.as_mut_ptr(), &mut ly) == 0;
        RmEndSession(s); if !ok { return String::new(); }
        let mut t: Vec<String> = v[..n as usize].iter().map(|x| String::from_utf16_lossy(&x.strAppName).split('\0').next().unwrap_or("").to_string()).filter(|x| !x.is_empty()).collect(); t.iter_mut().for_each(|x| if x == "Microsoft Word" { *x = "Word".into() }); t.sort(); t.dedup(); t.join(", ")
    }
}

/// Mo doc quyen de chac khong ai dang dung file; tra ve noi dung
pub fn doc_rieng(f: &Path) -> Result<Vec<u8>, Loi> {
    match fs::OpenOptions::new().read(true).write(true).share_mode(0).open(f) {
        Ok(mut h) => { let mut b = vec![]; h.read_to_end(&mut b).map_err(|e| Loi::moi(Ma::KhongMo, format!("không đọc được file: {e}")))?; Ok(b) }
        Err(e) => Err(match e.raw_os_error() {
            Some(32 | 33) => { let a = ai_giu(f); Loi::moi(Ma::DangMo, format!("File đang mở{}", if a.is_empty() { String::new() } else { format!(" trong {a}") })) }
            Some(5) => Loi::moi(Ma::ChiDoc, "file chỉ đọc hoặc không có quyền sửa"),
            Some(2 | 3) => Loi::moi(Ma::KhongThay, "không tìm thấy file"),
            _ => Loi::moi(Ma::KhongMo, format!("không mở được file: {e}")),
        }),
    }
}

/// Ghi file va cho Windows ghi han xuong o dia: mat dien ngay sau do van con nguyen
pub fn ghi_chac(p: &Path, b: &[u8]) -> std::io::Result<()> { let mut f = fs::File::create(p)?; f.write_all(b)?; f.sync_all() }
/// Hai duong dan cung chi mot file dang co (khac hoa thuong, tuong doi hay tuyet doi deu tinh la mot)
pub fn trung(a: &Path, b: &Path) -> bool { matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) }

/// Chep ban goc sang thu muc sao luu canh file, doc lai de chac ban sao dung
pub fn sao_luu(f: &Path, goc: &[u8]) -> Result<PathBuf, Loi> {
    let g = f.parent().unwrap_or(Path::new(".")).join(THU_MUC); let e = |e: std::io::Error| Loi::moi(Ma::KhongSaoLuu, format!("không sao lưu được nên KHÔNG sửa file: {e}"));
    fs::create_dir_all(&g).map_err(e)?;
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    let ten = format!("{} ({:04}-{:02}-{:02} {:02}h{:02}m{:02})", f.file_stem().unwrap_or_default().to_string_lossy(), t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    let mut p = g.join(format!("{ten}.docx")); let mut i = 2; while p.exists() { p = g.join(format!("{ten} {i}.docx")); i += 1 }
    ghi_chac(&p, goc).map_err(e)?;
    if fs::read(&p).map_err(e)? != goc { return Err(Loi::moi(Ma::SaoLuuLech, "bản sao lưu không khớp bản gốc nên KHÔNG sửa file")); }
    Ok(p)
}

/// Thay file goc bang ban moi. goc: noi dung luc bat dau, khac thi co nguoi vua luu de len
pub fn thay(f: &Path, moi: &Path, goc: &[u8]) -> Result<PathBuf, Loi> {
    let nhu_cu = |f: &Path| -> Result<(), Loi> { if doc_rieng(f)? != goc { return Err("file vừa bị thay đổi trong lúc xử lý, chưa sửa gì. Hãy bấm Sửa lại".into()); } Ok(()) };
    nhu_cu(f)?; let sl = sao_luu(f, goc)?;
    let r = nhu_cu(f).and_then(|_| if unsafe { ReplaceFileW(wp(f).as_ptr(), wp(moi).as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null()) } != 0 { Ok(()) } else { Err(format!("không thay được file: {}", std::io::Error::last_os_error()).into()) });
    if let Err(e) = r {
        if !f.exists() { fs::copy(&sl, f).map_err(|x| format!("{e}; bản gốc nằm ở {} ({x})", sl.display()))?; }
        else { let _ = fs::remove_file(&sl); }           // file goc chua dung toi, ban sao thua
        return Err(e);
    }
    Ok(sl)
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn cung_mot_file() {
        let g = std::env::temp_dir().join(format!("mtn_trung_{}", std::process::id())); fs::create_dir_all(&g).unwrap(); let f = g.join("Goc.docx"); ghi_chac(&f, b"x").unwrap(); ghi_chac(&g.join("khac.docx"), b"x").unwrap();
        assert!(trung(&f, &g.join("goc.DOCX")) && trung(&f, &g.join(".").join("Goc.docx"))); assert!(!trung(&f, &g.join("khac.docx")) && !trung(&f, &g.join("chua-co.docx")));
        fs::remove_dir_all(&g).unwrap();
    }
}
