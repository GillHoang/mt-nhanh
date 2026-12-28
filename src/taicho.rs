//! Sua thang vao file: kiem file con mo, sao luu, thay file trong mot buoc.
use std::{fs, io::{Read, Write}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}};
use crate::{goi, loi::{Loi, Ma}};
use windows_sys::Win32::{Foundation::SYSTEMTIME, Storage::FileSystem::{MoveFileExW, ReplaceFileW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH}, System::{RestartManager::*, SystemInformation::GetLocalTime}};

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
/// Ghi qua file tạm cùng thư mục rồi thay nguyên tử: mất điện/AV chặn giữa chừng không để lại file cụt
pub fn ghi_thay(p: &Path, b: &[u8]) -> std::io::Result<()> {
    let ten = p.file_name().unwrap_or_default().to_string_lossy();
    let tam = p.with_file_name(format!("~mtn-{}-{}.tmp", std::process::id(), ten));
    if let Err(e) = ghi_chac(&tam, b) { let _ = fs::remove_file(&tam); return Err(e); }
    let r = unsafe { MoveFileExW(wp(&tam).as_ptr(), wp(p).as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) };
    if r == 0 { let e = std::io::Error::last_os_error(); let _ = fs::remove_file(&tam); Err(e) } else { Ok(()) }
}
/// Ghi file cấu hình/font/nút đang có thể bị Word/MathType giữ: thử thay nguyên tử, rồi ghi đè tại chỗ;
/// nếu vẫn bị giữ và file cũ còn đó thì giữ bản cũ (trả Ok(false)) để cập nhật không dừng giữa chừng.
pub fn ghi_thay_mem(p: &Path, b: &[u8]) -> std::io::Result<bool> {
    let bi_giu = |e: &std::io::Error| matches!(e.raw_os_error(), Some(5 | 32 | 33));
    match ghi_thay(p, b) {
        Ok(()) => Ok(true),
        Err(e) if bi_giu(&e) => match fs::write(p, b) {
            Ok(()) => Ok(true),
            Err(e2) if bi_giu(&e2) && p.exists() => Ok(false),
            Err(e2) => Err(e2),
        },
        Err(e) => Err(e),
    }
}
pub fn ra_mo(p: &Path) -> Loi { Loi::moi(Ma::RaDangMo, format!("{} đang mở, hãy đóng rồi chạy lại", p.display())) }
/// Ghi file ket qua o cho nguoi goi chon. Dang co chuong trinh giu file cu thi bao dung ma
pub fn ghi_ra(p: &Path, b: &[u8]) -> Result<(), Loi> { ghi_chac(p, b).map_err(|e| if matches!(e.raw_os_error(), Some(5 | 32 | 33)) { ra_mo(p) } else { format!("không ghi được {}: {e}", p.display()).into() }) }
/// Cho ghi con bi giu thi bao ngay, khoi ton cong ve
pub fn thu_ra(p: &Path) -> Result<(), Loi> { if p.exists() && fs::OpenOptions::new().write(true).open(p).is_err() { Err(ra_mo(p)) } else { Ok(()) } }
/// Hai duong dan cung chi mot file dang co (khac hoa thuong, tuong doi hay tuyet doi deu tinh la mot)
pub fn trung(a: &Path, b: &Path) -> bool { matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) }

/// Thư mục sao lưu của file f
pub fn thu_muc(f: &Path) -> PathBuf { f.parent().unwrap_or(Path::new(".")).join(THU_MUC) }

/// Chep ban goc sang thu muc sao luu canh file, doc lai de chac ban sao dung
pub fn sao_luu(f: &Path, goc: &[u8]) -> Result<PathBuf, Loi> {
    let g = thu_muc(f); let e = |e: std::io::Error| Loi::moi(Ma::KhongSaoLuu, format!("không sao lưu được nên KHÔNG sửa file: {e}"));
    fs::create_dir_all(&g).map_err(e)?;
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    let ten = format!("{} ({:04}-{:02}-{:02} {:02}h{:02}m{:02})", f.file_stem().unwrap_or_default().to_string_lossy(), t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    let mut p = g.join(format!("{ten}.docx")); let mut i = 2; while p.exists() { p = g.join(format!("{ten} {i}.docx")); i += 1 }
    ghi_chac(&p, goc).map_err(e)?;
    if fs::read(&p).map_err(e)? != goc { return Err(Loi::moi(Ma::SaoLuuLech, "bản sao lưu không khớp bản gốc nên KHÔNG sửa file")); }
    Ok(p)
}

/// Moi file giu ban sao luu dau tien (ban goc that) va chung nay ban moi nhat; con lai qua GIU_NGAY ngay thi cho vao Thung rac
const GIU_BAN: usize = 10; const GIU_NGAY: i64 = 30;
/// So thu tu cua ngay trong lich (tinh tu 1/3 nam 0)
fn ngay(n: i64, t: i64, d: i64) -> i64 { let (n, t) = if t < 3 { (n - 1, t + 9) } else { (n, t - 3) }; 365 * n + n / 4 - n / 100 + n / 400 + (153 * t + 2) / 5 + d }
/// [nam, thang, ngay, gio, phut, giay, thu tu] ghi trong ten ban sao luu cua file goc ten; None: file khac
fn luc(goc: &str, ten: &str) -> Option<[i64; 7]> {
    let (t, stt) = ten.strip_prefix(goc)?.strip_prefix(" (")?.strip_suffix(".docx")?.split_once(')')?; let b = t.as_bytes();
    if b.len() != 19 || !t.is_ascii() || [(4, b'-'), (7, b'-'), (10, b' '), (13, b'h'), (16, b'm')].iter().any(|&(i, c)| b[i] != c) { return None; }
    let so = |a: usize, z: usize| t[a..z].parse().ok(); Some([so(0, 4)?, so(5, 7)?, so(8, 10)?, so(11, 13)?, so(14, 16)?, so(17, 19)?, if stt.is_empty() { 1 } else { stt.trim().parse().ok()? }])
}
/// Danh sach ban sao luu cua file f, ban moi nhat truoc
pub fn ds_sao_luu(f: &Path) -> Vec<(PathBuf, [i64; 7])> {
    let g = thu_muc(f); let goc = f.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let mut v: Vec<(PathBuf, [i64; 7])> = fs::read_dir(&g).into_iter().flatten().flatten()
        .filter(|x| x.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|x| { let ten = x.file_name().into_string().ok()?; Some((x.path(), luc(&goc, &ten)?)) })
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1)); v
}
fn thua(goc: &str, ds: &[String], nay: i64) -> Vec<String> {
    let mut v: Vec<([i64; 7], &String)> = ds.iter().filter_map(|t| Some((luc(goc, t)?, t))).collect(); v.sort();
    let n = v.len().saturating_sub(GIU_BAN); v.into_iter().take(n).skip(1).filter(|(l, _)| nay - ngay(l[0], l[1], l[2]) > GIU_NGAY).map(|x| x.1.clone()).collect()
}
pub fn thung_rac(p: &Path) {
    use windows_sys::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
    let Ok(p) = std::path::absolute(p) else { return }; let mut t = wp(&p); t.push(0);
    let r = unsafe { let mut o: SHFILEOPSTRUCTW = std::mem::zeroed(); o.wFunc = FO_DELETE; o.pFrom = t.as_ptr(); o.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16; SHFileOperationW(&mut o) };
    if r != 0 { crate::nhatky::ghi(&format!("không chuyển được bản sao lưu cũ vào Thùng rác (mã {r:#x})")); }
}
/// Don ban sao luu cu cua dung file f. Hong thi thoi, file da sua xong roi. Khong dong toi ban giu
fn don_sao_luu_giu(f: &Path, giu: Option<&Path>, bo: impl Fn(&Path)) {
    let g = thu_muc(f); let ds: Vec<String> = fs::read_dir(&g).into_iter().flatten().flatten().filter_map(|x| x.file_name().into_string().ok()).collect();
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    for x in thua(&f.file_stem().unwrap_or_default().to_string_lossy(), &ds, ngay(t.wYear as i64, t.wMonth as i64, t.wDay as i64)) {
        let p = g.join(x); if giu.is_some_and(|k| trung(&p, k)) { continue; } bo(&p)
    }
}
/// Thay file goc bang ban moi. goc: noi dung luc bat dau, khac thi co nguoi vua luu de len
pub fn thay(f: &Path, moi: &Path, goc: &[u8]) -> Result<PathBuf, Loi> { thay_giu(f, moi, goc, None) }
fn thay_giu(f: &Path, moi: &Path, goc: &[u8], giu: Option<&Path>) -> Result<PathBuf, Loi> {
    let nhu_cu = |f: &Path| -> Result<(), Loi> { if doc_rieng(f)? != goc { return Err("file vừa bị thay đổi trong lúc xử lý, chưa sửa gì. Hãy bấm Sửa lại".into()); } Ok(()) };
    nhu_cu(f)?; let sl = sao_luu(f, goc)?;
    let r = nhu_cu(f).and_then(|_| if unsafe { ReplaceFileW(wp(f).as_ptr(), wp(moi).as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null()) } != 0 { Ok(()) } else { Err(format!("không thay được file: {}", std::io::Error::last_os_error()).into()) });
    if let Err(e) = r {
        if !f.exists() { fs::copy(&sl, f).map_err(|x| format!("{e}; bản gốc nằm ở {} ({x})", sl.display()))?; }
        else { let _ = fs::remove_file(&sl); }           // file goc chua dung toi, ban sao thua
        return Err(e);
    }
    don_sao_luu_giu(f, giu, thung_rac); Ok(sl)
}

/// Ban sao luu phai la file Word mo duoc, khong nhan file rac
fn doc_ban_sao_luu(ban: &Path) -> Result<Vec<u8>, Loi> {
    let b = fs::read(ban).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Loi::moi(Ma::Khac, "không thấy bản sao lưu này") } else { Loi::moi(Ma::Khac, format!("không đọc được bản sao lưu: {e}")) })?;
    let hop = b.starts_with(b"PK\x03\x04") && goi::mo(&b).ok().is_some_and(|mut z| z.by_name("word/document.xml").is_ok());
    if !hop { return Err(Loi::moi(Ma::Khac, "bản sao lưu không phải file Word hợp lệ nên không khôi phục")); }
    Ok(b)
}
/// Khoi phuc file f tu ban sao luu (None: ban moi nhat). Ban dang co duoc cat lai truoc khi thay.
/// Tra ve duong dan ban sao luu da dung. Ban vua dung khong bi don vao Thung rac.
pub fn hoan_tac(f: &Path, ban: Option<&Path>) -> Result<PathBuf, Loi> {
    let ban = match ban {
        Some(p) => {
            if !p.is_file() { return Err(Loi::moi(Ma::Khac, "không thấy bản sao lưu này")); }
            let (Ok(g), Ok(pc)) = (fs::canonicalize(thu_muc(f)), fs::canonicalize(p)) else { return Err("không kiểm được đường dẫn bản sao lưu".into()); };
            let goc = f.file_stem().unwrap_or_default().to_string_lossy().to_string(); let ten = pc.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or("");
            if pc.parent() != Some(g.as_path()) || luc(&goc, ten).is_none() { return Err("bản sao lưu phải nằm trong thư mục \"Sao lưu MathType\" cạnh file và đúng tên bản sao lưu của file này".into()); }
            p.to_path_buf()
        }
        None => ds_sao_luu(f).into_iter().next().map(|x| x.0).ok_or_else(|| Loi::moi(Ma::Khac, "không có bản sao lưu nào cho file này"))?,
    };
    let b = doc_ban_sao_luu(&ban)?;
    match doc_rieng(f) {
        Ok(hien_tai) => {
            let tmp = f.with_file_name(format!("~mtnhoantac{}.tmp", std::process::id()));
            ghi_chac(&tmp, &b).map_err(|e| format!("không ghi được bản tạm: {e}"))?;
            if let Err(e) = thay_giu(f, &tmp, &hien_tai, Some(&ban)) { let _ = fs::remove_file(&tmp); return Err(e); }
            Ok(ban)
        }
        Err(e) if e.ma == Ma::KhongThay => { ghi_chac(f, &b).map_err(|e| Loi::moi(Ma::KhongMo, format!("không ghi được {}: {e}", f.display())))?; Ok(ban) }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn cho_thu(ten: &str) -> PathBuf { let g = std::env::temp_dir().join(format!("mtn_{ten}_{}", std::process::id())); let _ = fs::remove_dir_all(&g); fs::create_dir_all(&g).unwrap(); g }
    fn trong(g: &Path) -> usize { fs::read_dir(g.join(THU_MUC)).map_or(0, |d| d.count()) }
    #[test] fn thay_va_sao_luu() {
        let g = cho_thu("thay"); let (f, m) = (g.join("Đề 1.docx"), g.join("moi.tmp")); fs::write(&f, b"cu").unwrap(); fs::write(&m, b"moi").unwrap();
        let s = thay(&f, &m, b"cu").unwrap(); assert_eq!((fs::read(&f).unwrap(), fs::read(&s).unwrap()), (b"moi".to_vec(), b"cu".to_vec())); assert!(!m.exists() && s.starts_with(g.join(THU_MUC)));
        // sua hai lan trong mot giay: ban sao sau khong de len ban truoc
        fs::write(&m, b"moi2").unwrap(); let s2 = thay(&f, &m, b"moi").unwrap(); assert_ne!(s, s2); assert_eq!(fs::read(&s).unwrap(), b"cu"); assert_eq!(trong(&g), 2); for x in [&s, &s2] { assert!(luc("Đề 1", &x.file_name().unwrap().to_string_lossy()).is_some(), "{x:?}") }
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn thay_hong_thi_file_con_nguyen() {
        let g = cho_thu("hong"); let (f, m) = (g.join("a.docx"), g.join("moi.tmp")); fs::write(&f, b"nguoi dung vua luu").unwrap(); fs::write(&m, b"moi").unwrap();
        assert!(thay(&f, &m, b"cu").unwrap_err().chu.contains("vừa bị thay đổi")); assert_eq!(trong(&g), 0);
        { let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&f).unwrap(); assert_eq!(thay(&f, &m, b"nguoi dung vua luu").unwrap_err().ma, Ma::DangMo); }
        // khong co ban moi de thay: ban sao thua duoc don
        fs::remove_file(&m).unwrap(); assert!(thay(&f, &m, b"nguoi dung vua luu").is_err()); assert_eq!((fs::read(&f).unwrap(), trong(&g)), (b"nguoi dung vua luu".to_vec(), 0));
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn chon_ban_sao_cu() {
        let t = |ten: &str, d: u32| format!("{ten} (2026-{:02}-{:02} 08h00m00).docx", 1 + d / 28, 1 + d % 28); let v: Vec<String> = (0..20).map(|d| t("Đề (2)", d)).collect(); let het = ngay(2026, 12, 26);
        // ban dau tien la ban goc that, 10 ban moi nhat de quay lai
        assert_eq!(thua("Đề (2)", &v, het), v[1..10]);
        assert_eq!(thua("Đề (2)", &v, ngay(2026, 2, 5)), v[1..5]);        // chua qua 30 ngay thi giu
        assert!(thua("Đề (2)", &v[..11], het).is_empty()); assert!(thua("Đề", &v, het).is_empty());
        let la: Vec<String> = (0..20).map(|i| format!("Đề (2) cua toi {i}.docx")).collect(); assert!(thua("Đề (2)", &la, het).is_empty());
    }
    #[test] fn cat_ban_sao_cu() {
        let g = cho_thu("don"); let s = g.join(THU_MUC); fs::create_dir_all(&s).unwrap(); let f = g.join("mtn thu.docx"); for d in 1..=14 { fs::write(s.join(format!("mtn thu (2020-01-{d:02} 08h00m00).docx")), b"x").unwrap() } fs::write(s.join("khac.docx"), b"x").unwrap();
        don_sao_luu_giu(&f, None, |p| fs::remove_file(p).unwrap()); assert_eq!(trong(&g), 12); assert!(s.join("mtn thu (2020-01-01 08h00m00).docx").exists() && s.join("khac.docx").exists() && !s.join("mtn thu (2020-01-02 08h00m00).docx").exists());
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn cung_mot_file() {
        let g = std::env::temp_dir().join(format!("mtn_trung_{}", std::process::id())); fs::create_dir_all(&g).unwrap(); let f = g.join("Goc.docx"); ghi_chac(&f, b"x").unwrap(); ghi_chac(&g.join("khac.docx"), b"x").unwrap();
        assert!(trung(&f, &g.join("goc.DOCX")) && trung(&f, &g.join(".").join("Goc.docx"))); assert!(!trung(&f, &g.join("khac.docx")) && !trung(&f, &g.join("chua-co.docx")));
        fs::remove_dir_all(&g).unwrap();
    }
    fn docx_mau(chu: &str) -> Vec<u8> {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
        z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(chu.as_bytes()).unwrap(); z.finish().unwrap().into_inner()
    }
    #[test] fn hoan_tac_ban_gan_nhat() {
        let g = cho_thu("undo"); let (f, m) = (g.join("Đề 1.docx"), g.join("moi.tmp"));
        let (cu, moi, lai) = (docx_mau("cu"), docx_mau("moi"), docx_mau("moi nua"));
        fs::write(&f, &cu).unwrap(); fs::write(&m, &moi).unwrap();
        let sl = thay(&f, &m, &cu).unwrap(); assert_eq!(fs::read(&f).unwrap(), moi);
        let dung = hoan_tac(&f, None).unwrap(); assert_eq!(dung, sl); assert_eq!(fs::read(&f).unwrap(), cu);
        assert_eq!(fs::read(&sl).unwrap(), cu, "khong xoa ban vua dung"); assert_eq!(ds_sao_luu(&f).len(), 2, "ban hien tai duoc cat lai");
        // hoan tac lan hai: lay ban cua "moi" vua cat lai
        fs::write(&f, &lai).unwrap();
        let _ = hoan_tac(&f, None).unwrap(); assert_eq!(fs::read(&f).unwrap(), moi);
        // file goc da bi xoa van khoi phuc duoc
        fs::remove_file(&f).unwrap(); hoan_tac(&f, None).unwrap(); assert_eq!(fs::read(&f).unwrap(), lai);
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn hoan_tac_tu_choi_ban_hong_hoac_sai_cho() {
        let g = cho_thu("undo_hong"); let f = g.join("a.docx"); fs::write(&f, docx_mau("moi")).unwrap();
        assert!(hoan_tac(&f, None).unwrap_err().chu.contains("không có bản sao lưu"));
        fs::create_dir_all(thu_muc(&f)).unwrap();
        let hong = thu_muc(&f).join("a (2026-01-01 00h00m00).docx"); fs::write(&hong, b"rac").unwrap();
        assert!(hoan_tac(&f, Some(&hong)).unwrap_err().chu.contains("không phải file Word hợp lệ"));
        let ngoai = g.join("a (2026-01-01 00h00m00).docx"); fs::write(&ngoai, docx_mau("cu")).unwrap();
        assert!(hoan_tac(&f, Some(&ngoai)).unwrap_err().chu.contains("Sao lưu MathType"));
        let sai_ten = thu_muc(&f).join("b (2026-01-01 00h00m00).docx"); fs::write(&sai_ten, docx_mau("cu")).unwrap();
        assert!(hoan_tac(&f, Some(&sai_ten)).is_err());
        assert_eq!(fs::read(&f).unwrap(), docx_mau("moi"), "loi thi khong doi file goc");
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn hoan_tac_khi_file_dang_mo() {
        let g = cho_thu("undo_mo"); let f = g.join("a.docx"); let hien = docx_mau("moi");
        fs::write(&f, &hien).unwrap(); fs::create_dir_all(thu_muc(&f)).unwrap(); fs::write(thu_muc(&f).join("a (2026-01-01 00h00m00).docx"), docx_mau("cu")).unwrap();
        { let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&f).unwrap(); let e = hoan_tac(&f, None).unwrap_err(); assert_eq!(e.ma, Ma::DangMo, "{e}"); }
        assert_eq!(fs::read(&f).unwrap(), hien); fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn ds_sao_luu_thu_tu_va_ten_trung() {
        let g = cho_thu("ds_sl"); let f = g.join("Đề 1.docx"); fs::write(&f, docx_mau("x")).unwrap(); let s = g.join(THU_MUC); fs::create_dir_all(&s).unwrap();
        for n in ["Đề 1 (2026-01-01 08h00m00).docx", "Đề 1 (2026-01-01 08h00m00) 2.docx", "Đề 1 (2026-01-02 08h00m00).docx", "khac (2026-01-03 08h00m00).docx"] { fs::write(s.join(n), b"x").unwrap() }
        fs::create_dir_all(s.join("Đề 1 (2026-01-04 08h00m00).docx")).unwrap();
        let v: Vec<String> = ds_sao_luu(&f).into_iter().map(|x| x.0.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(v, ["Đề 1 (2026-01-02 08h00m00).docx", "Đề 1 (2026-01-01 08h00m00) 2.docx", "Đề 1 (2026-01-01 08h00m00).docx"]);
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn giu_ban_dang_khoi_phuc_khi_don() {
        let g = cho_thu("undo_giu"); let s = g.join(THU_MUC); fs::create_dir_all(&s).unwrap(); let f = g.join("b.docx"); fs::write(&f, docx_mau("moi")).unwrap();
        for d in 1..=13 { fs::write(s.join(format!("b (2020-01-{d:02} 08h00m00).docx")), b"x").unwrap() }
        let giu = s.join("b (2020-01-03 08h00m00).docx");
        don_sao_luu_giu(&f, Some(&giu), |p| fs::remove_file(p).unwrap());
        let con: Vec<_> = ds_sao_luu(&f).into_iter().map(|x| x.0.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert!(giu.exists() && !s.join("b (2020-01-02 08h00m00).docx").exists() && s.join("b (2020-01-04 08h00m00).docx").exists(), "{con:?}");
        assert_eq!(con.first().unwrap(), "b (2020-01-13 08h00m00).docx", "{con:?}");
        let mut c2: Vec<_> = ds_sao_luu(&f).into_iter().map(|x| x.0.file_name().unwrap().to_string_lossy().into_owned()).collect(); c2.sort(); assert_eq!(c2, con.into_iter().rev().collect::<Vec<_>>());
        fs::remove_dir_all(&g).unwrap();
    }
}
