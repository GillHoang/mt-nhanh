//! Chẩn đoán lỗi: gom thông tin máy, phiên bản, bộ nhớ đệm và nhật ký đã lọc thành file gửi kèm khi báo lỗi.
//! Không ghi nội dung đề, công thức hay đường dẫn tài khoản: đường dẫn được thay bằng tên chung, dòng có `$` bị lọc.
use std::{fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}, sync::LazyLock};
use windows_sys::Win32::{Foundation::{FILETIME, GlobalFree, SYSTEMTIME}, Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW}, System::{DataExchange::*, Memory::*, Registry::*, SystemInformation::GetLocalTime, Time::FileTimeToSystemTime}};

const TOI_DA_DONG: usize = 160;
pub const SO_DONG: usize = 150;
const CF_UNICODETEXT: u32 = 13;
static NGUOI_DUNG: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)\b[A-Z]:\\Users\\[^\\/]+").unwrap());
static DUONG_DOCX: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)(?:[A-Z]:\\|%[A-Z]+%\\|\\\\)[^\r\n:]*?\.docx").unwrap());
static DAU_DOCX: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?m)^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2} v\S+ \[\d+\] )[^:\r\n]*?\.docx").unwrap());

/// Thông tin môi trường cho file chẩn đoán. Tách riêng để test không cần máy thật
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Env {
    pub thoi_gian: String,
    pub windows: String,
    pub word: String,
    pub mathtype: String,
    pub co_font: bool,
    pub co_mong: bool,
    pub cache: String,
    pub du_lieu: String,
    pub hang_doi: String,
    pub sap: String,
    pub thong_ke: String,
    /// (đường dẫn thật, tên thay thế) để lọc đường dẫn tài khoản trong nhật ký
    pub thay: Vec<(String, String)>,
}
impl Env {
    /// Thu thập thông tin thật của máy hiện tại
    pub fn that(hang_doi: String, sap: String) -> Env {
        Env {
            thoi_gian: gio_hien_tai(), windows: phien_ban_windows(), word: phien_ban_word(), mathtype: phien_ban_mathtype(),
            co_font: crate::viet::co_font(), co_mong: crate::viet::co_mong(), cache: thong_tin_cache(),
            du_lieu: thong_tin_thu_muc(&crate::mt::duong_kho()), hang_doi, sap, thong_ke: crate::nhatky::doc_thong_ke(10), thay: duong_rieng(),
        }
    }
}

fn gio_hien_tai() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
fn luc_ten() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
/// Các đường dẫn riêng cần che trong nhật ký, dài trước để thay đúng chỗ
fn duong_rieng() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = vec![];
    for (k, ten) in [("USERPROFILE", "%USERPROFILE%"), ("LOCALAPPDATA", "%LOCALAPPDATA%"), ("APPDATA", "%APPDATA%"), ("TEMP", "%TEMP%"), ("TMP", "%TEMP%")] {
        let Some(x) = std::env::var_os(k) else { continue };
        let s = x.to_string_lossy().into_owned();
        if s.len() > 3 && !v.iter().any(|(a, _)| a.eq_ignore_ascii_case(&s)) { v.push((s, ten.into())); }
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.0.len())); v
}
fn reg_chu(goc: HKEY, khoa: &str, ten: Option<&str>) -> Option<String> {
    let mut h: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(goc, crate::taicho::w(khoa).as_ptr(), 0, KEY_READ, &mut h) != 0 { return None; }
        let (mut kieu, mut n) = (0u32, 0u32);
        let name = ten.map(crate::taicho::w); let p = name.as_ref().map_or(std::ptr::null(), |x| x.as_ptr());
        if RegQueryValueExW(h, p, std::ptr::null(), &mut kieu, std::ptr::null_mut(), &mut n) != 0 || n == 0 || !matches!(kieu, REG_SZ | REG_EXPAND_SZ) { RegCloseKey(h); return None; }
        let mut b = vec![0u8; n as usize + 2]; let mut n2 = n;
        let ok = RegQueryValueExW(h, p, std::ptr::null(), &mut kieu, b.as_mut_ptr(), &mut n2) == 0; RegCloseKey(h); if !ok { return None; }
        let u: Vec<u16> = b[..(n2 as usize).min(b.len())].as_chunks::<2>().0.iter().map(|x| u16::from_le_bytes(*x)).collect();
        let cuoi = u.iter().position(|&x| x == 0).unwrap_or(u.len());
        Some(String::from_utf16_lossy(&u[..cuoi]))
    }
}
fn reg_so(goc: HKEY, khoa: &str, ten: &str) -> Option<u32> {
    let mut h: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(goc, crate::taicho::w(khoa).as_ptr(), 0, KEY_READ, &mut h) != 0 { return None; }
        let (mut kieu, mut n, mut v) = (0u32, 0u32, 0u32);
        let name = crate::taicho::w(ten);
        let ok = RegQueryValueExW(h, name.as_ptr(), std::ptr::null(), &mut kieu, &mut v as *mut u32 as *mut u8, &mut n) == 0 && kieu == REG_DWORD && n == 4;
        RegCloseKey(h); ok.then_some(v)
    }
}
fn phien_ban_windows() -> String {
    const K: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let ten = reg_chu(HKEY_LOCAL_MACHINE, K, Some("ProductName")).unwrap_or_else(|| "Windows".into());
    let ver = reg_chu(HKEY_LOCAL_MACHINE, K, Some("DisplayVersion")).unwrap_or_default();
    let build = reg_chu(HKEY_LOCAL_MACHINE, K, Some("CurrentBuildNumber")).unwrap_or_default();
    if build.is_empty() { return ten; }
    let ubr = reg_so(HKEY_LOCAL_MACHINE, K, "UBR").map_or(String::new(), |x| format!(".{x}"));
    format!("{ten} {ver} (10.0.{build}{ubr})").trim().to_string()
}
fn file_version(p: &Path) -> Option<String> {
    let u = crate::taicho::w(&p.to_string_lossy()); let mut h = 0u32;
    let n = unsafe { GetFileVersionInfoSizeW(u.as_ptr(), &mut h) }; if n == 0 { return None; }
    let mut buf = vec![0u8; n as usize];
    if unsafe { GetFileVersionInfoW(u.as_ptr(), 0, n, buf.as_mut_ptr() as _) } == 0 { return None; }
    let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
    let goc = crate::taicho::w("\\");
    if unsafe { VerQueryValueW(buf.as_ptr() as _, goc.as_ptr(), &mut ptr, &mut len) } == 0 || ptr.is_null() || len < 16 { return None; }
    let b = unsafe { std::slice::from_raw_parts(ptr as *const u8, 16) };
    let ms = u32::from_le_bytes(b[8..12].try_into().ok()?); let ls = u32::from_le_bytes(b[12..16].try_into().ok()?);
    Some(format!("{}.{}.{}.{}", ms >> 16, ms & 0xffff, ls >> 16, ls & 0xffff))
}
fn phien_ban_word() -> String {
    let reg = reg_chu(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\winword.exe", None)
        .map(|x| PathBuf::from(x.trim().trim_matches('"')))
        .filter(|p| p.is_file());
    let p = reg.or_else(|| ["ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(std::env::var_os).map(|x| PathBuf::from(x).join(r"Microsoft Office\root\Office16\WINWORD.EXE")).find(|p| p.is_file()));
    match p { Some(p) => file_version(&p).unwrap_or_else(|| "có nhưng không đọc được phiên bản".into()), None => "không tìm thấy".into() }
}
fn phien_ban_mathtype() -> String {
    let d = crate::mt::thu_muc(); let exe = d.join("MathType.exe");
    let v = file_version(&exe).or_else(|| file_version(&d.join(r"System\64\MT6.dll"))).unwrap_or_else(|| "không rõ phiên bản".into());
    if d.is_dir() { format!("{v} ({})", d.display()) } else { format!("chưa thấy thư mục MathType ({v})") }
}
fn co_mb(n: u64) -> String { format!("{:.1}", n as f64 / (1024.0 * 1024.0)).replace('.', ",") }
fn luc_utc(ft: u64) -> Option<String> {
    let f = FILETIME { dwLowDateTime: ft as u32, dwHighDateTime: (ft >> 32) as u32 }; let mut s: SYSTEMTIME = unsafe { std::mem::zeroed() };
    if unsafe { FileTimeToSystemTime(&f, &mut s) } == 0 { return None; }
    Some(format!("{:04}-{:02}-{:02} {:02}:{:02} UTC", s.wYear, s.wMonth, s.wDay, s.wHour, s.wMinute))
}
fn thong_tin_cache() -> String {
    let p = crate::mt::duong_kho().join(crate::mt::TEN_KHO);
    match fs::metadata(&p) { Ok(m) => { use std::os::windows::fs::MetadataExt; let luc = luc_utc(m.last_write_time()).map_or(String::new(), |x| format!(", sửa {x}")); format!("{} MB{luc}", co_mb(m.len())) } Err(_) => "chưa có".into() }
}
fn thong_tin_thu_muc(g: &Path) -> String {
    let Ok(d) = fs::read_dir(g) else { return "chưa có thư mục".into() };
    let (mut n, mut k) = (0u64, 0usize);
    for f in d.flatten() { if let Ok(m) = f.metadata() { if m.is_file() { n += m.len(); k += 1; } } }
    format!("{} MB, {k} file", co_mb(n))
}

/// Thay đường dẫn tài khoản, tên file và cắt bớt chuỗi quá dài
fn lam_sach(s: &str, thay: &[(String, String)], ten_file: Option<&str>) -> String {
    let mut d = s.trim().to_string();
    if let Some(t) = ten_file.filter(|t| t.chars().count() > 1) { d = d.replace(t, "<file>"); }
    for (that, ten) in thay { d = d.replace(that, ten); }
    d = NGUOI_DUNG.replace_all(&d, "%USERPROFILE%").into_owned();
    d = DUONG_DOCX.replace_all(&d, "<file>").into_owned();
    d = DAU_DOCX.replace(&d, "${1}<file>").into_owned();
    if d.chars().count() > TOI_DA_DONG { d = d.chars().take(TOI_DA_DONG).collect::<String>() + "…"; }
    d
}
/// Lọc một dòng nhật ký: bỏ dòng có công thức, thay đường dẫn tài khoản và tên file
fn loc_dong(dong: &str, thay: &[(String, String)], ten_file: Option<&str>) -> Option<String> {
    if dong.contains('$') { return None; }
    let d = lam_sach(dong, thay, ten_file); if d.is_empty() { None } else { Some(d) }
}
fn loc_log(log: &str, thay: &[(String, String)], ten_file: Option<&str>) -> (String, usize) {
    let mut ra: Vec<String> = vec![]; let mut bo = 0usize;
    for dong in log.lines() { match loc_dong(dong, thay, ten_file) { Some(d) => ra.push(d), None => bo += 1 } }
    let cat = ra.len().saturating_sub(SO_DONG); let giu = ra.split_off(cat);
    (giu.join("\n"), bo + cat)
}

/// Nội dung file chẩn đoán; log là nhật ký thô, sẽ được lọc trước khi đưa vào
pub fn noi_dung(env: &Env, log: &str, ten_file: Option<&str>) -> String {
    let (nhat_ky, bo) = loc_log(log, &env.thay, ten_file);
    let sach = |x: &str| lam_sach(x, &env.thay, ten_file);
    let hang = { let h = sach(&env.hang_doi); if h.is_empty() { "không có".into() } else { h } };
    let co = |b: bool| if b { "có" } else { "không" };
    let sap = if env.sap.is_empty() { "không có".into() } else { sach(&env.sap) };
    let tk = if env.thong_ke.trim().is_empty() { "chưa có".into() } else { env.thong_ke.lines().map(|l| sach(l)).collect::<Vec<_>>().join("\n") };
    format!(
        "TDE Tools v{} — chẩn đoán lỗi\nTạo lúc: {}\nMáy: {}\nWord: {}\nMathType: {}\nFont tiếng Việt cho MathType: chữ thường {}, chữ mạnh {}\nBộ nhớ đệm: {}\nThư mục dữ liệu: {}\nHàng đợi: {}\nLần sập gần nhất: {}\n\n--- Thống kê mẻ gần đây ---\n{}\n--- Nhật ký ({} dòng cuối, đã lọc {} dòng) ---\n{}\n--- Hết ---\nGhi chú: file này không chứa nội dung đề hay công thức; đường dẫn tài khoản đã được thay bằng tên chung.\n",
        crate::caidat::BAN, env.thoi_gian, sach(&env.windows), sach(&env.word), sach(&env.mathtype), co(env.co_font), co(env.co_mong), sach(&env.cache), sach(&env.du_lieu), hang, sap, tk, nhat_ky.lines().count(), bo, nhat_ky
    )
}

/// Ghi file mới trong thư mục goc, không ghi đè file đã có (trùng giây thì thêm -2, -3...)
fn ghi_moi(goc: &Path, goc_ten: &str, s: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(goc).map_err(|e| format!("không tạo được thư mục chẩn đoán: {e}"))?;
    for i in 1..=99 {
        let p = if i == 1 { goc.join(format!("{goc_ten}.txt")) } else { goc.join(format!("{goc_ten}-{i}.txt")) };
        match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(mut f) => { if let Err(e) = f.write_all(s.as_bytes()) { let _ = fs::remove_file(&p); return Err(format!("không ghi được file chẩn đoán: {e}")); } return Ok(p); }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("không tạo được file chẩn đoán: {e}")),
        }
    }
    Err("có quá nhiều file chẩn đoán trùng tên".into())
}
/// Tạo file chẩn đoán mới trong thư mục dữ liệu, trả về đường dẫn file
pub fn xuat(goc: &Path, env: &Env, log: &str, ten_file: Option<&str>) -> Result<PathBuf, String> {
    ghi_moi(goc, &format!("chan-doan-{}", luc_ten()), &noi_dung(env, log, ten_file))
}
/// Ghi nội dung chẩn đoán ra một đường dẫn cụ thể (dòng lệnh)
pub fn ghi_ra(p: &Path, s: &str) -> Result<(), String> { fs::write(p, s).map_err(|e| format!("không ghi được {}: {e}", p.display())) }

/// Chép chữ vào clipboard (dùng khi báo lỗi để người dùng dán đường dẫn file chẩn đoán)
pub fn chep_chu(s: &str) -> bool {
    let mut u: Vec<u16> = s.encode_utf16().collect(); u.push(0); let n = u.len() * 2;
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE, n); if g.is_null() { return false; }
        let p = GlobalLock(g); if p.is_null() { GlobalFree(g); return false; }
        std::ptr::copy_nonoverlapping(u.as_ptr(), p as *mut u16, u.len()); GlobalUnlock(g);
        let mut mo = false;
        for _ in 0..10 { if OpenClipboard(std::ptr::null_mut()) != 0 { mo = true; break; } std::thread::sleep(std::time::Duration::from_millis(10)); }
        if !mo { GlobalFree(g); return false; }
        let ok = EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT, g).is_null();
        CloseClipboard(); if !ok { GlobalFree(g); } ok
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn env_mau() -> Env {
        Env { thoi_gian: "2026-12-28 01:02:03".into(), windows: "Windows 11 Pro 24H2 (10.0.26100.1234)".into(), word: "16.0.1.2".into(), mathtype: "7.0.1 (C:\\Program Files (x86)\\MathType)".into(), co_font: true, co_mong: false, cache: "1,5 MB".into(), du_lieu: "2,0 MB, 3 file".into(), hang_doi: "1 file lỗi".into(), sap: "src\\main.rs:42".into(), thong_ke: "2026-12-28 01:00:00 me file=2 xong=1".into(),
            thay: vec![("C:\\Users\\TenNguoiDung".into(), "%USERPROFILE%".into()), ("D:\\Data\\TenNguoiDung\\Temp".into(), "%TEMP%".into())] }
    }
    #[test] fn noi_dung_va_loc() {
        let env = env_mau(); let dai = format!("{} loichung", "a".repeat(300));
        let log = [
            "2026-12-28 01:00:00 v2026.12.30 [1] Đề thi 1.docx: $x^2$ lỗi", // có công thức: bỏ
            "2026-12-28 01:00:01 v2026.12.30 [1] D:\\Data\\TenNguoiDung\\Temp\\Đề thi 1.docx: lỗi mở",
            "2026-12-28 01:00:02 v2026.12.30 [2] C:\\Users\\TenNguoiDung\\AppData\\Local\\MTNhanh\\nhatky.txt: x",
            "2026-12-28 01:00:03 v2026.12.30 [3] C:\\Users\\NguoiKhac\\tai\\a.docx: lỗi khác",
            "2026-12-28 01:00:04 v2026.12.30 [4] Đề thi 1.docx: hỏng",
            "2026-12-28 01:00:05 v2026.12.30 [5] Đề khác 2.docx: lỗi khác",
            "2026-12-28 01:00:06 v2026.12.30 [6] Đề thi 1 : chú thích",
            "2026-12-28 01:00:07 v2026.12.30 [7] C:\\Users\\Hai Anh\\AppData\\Local\\MTNhanh\\nhatky.txt: y",
            &dai,
            "   ",
        ].join("\r\n");
        let s = noi_dung(&env, &log, Some("Đề thi 1.docx"));
        assert!(s.contains("TDE Tools v") && s.contains("Windows 11 Pro") && s.contains("16.0.1.2") && s.contains("MathType: 7.0.1") && s.contains("chữ thường có, chữ mạnh không"));
        assert!(s.contains("Lần sập gần nhất: src\\main.rs:42") && s.contains("Nhật ký (8 dòng cuối, đã lọc 2 dòng)"), "{s}");
        assert!(!s.contains('$') && !s.contains("TenNguoiDung") && !s.contains("NguoiKhac") && !s.contains("Hai Anh") && !s.contains("Đề thi 1.docx") && !s.contains("Đề khác 2.docx") && !s.contains(&"a".repeat(200)), "{s}");
        assert!(s.contains("%TEMP%\\<file>: lỗi mở") && s.contains("%USERPROFILE%\\AppData\\Local\\MTNhanh\\nhatky.txt: x") && s.contains("[7] %USERPROFILE%\\AppData\\Local\\MTNhanh\\nhatky.txt: y") && s.contains("<file>: hỏng") && s.contains("[5] <file>: lỗi khác"), "{s}");
        assert!(s.contains("[3] <file>: lỗi khác"), "{s}");
        let env_mt = Env { mathtype: "7.0.1 (C:\\Users\\TenNguoiDung\\MathType)".into(), ..env_mau() };
        let t = noi_dung(&env_mt, "", None); assert!(!t.contains("TenNguoiDung") && t.contains("MathType: 7.0.1 (%USERPROFILE%\\MathType)"), "{t}");
        let env_other = Env { mathtype: "7.0.1 (C:\\Users\\Hai Anh\\MathType)".into(), ..env_mau() };
        let t = noi_dung(&env_other, "", None); assert!(!t.contains("Hai Anh") && t.contains("MathType: 7.0.1 (%USERPROFILE%\\MathType)"), "{t}");
        let no = Env { thay: vec![], sap: String::new(), thong_ke: String::new(), ..env_mau() }; let t = noi_dung(&no, "dòng ngắn", None); assert!(t.contains("Lần sập gần nhất: không có") && t.contains("Thống kê mẻ gần đây ---\nchưa có") && t.contains("dòng ngắn"));
    }
    #[test] fn xuat_khong_ghi_de() {
        let g = std::env::temp_dir().join(format!("mtn_cd_{}", std::process::id())); let _ = fs::remove_dir_all(&g);
        let env = env_mau(); let p1 = xuat(&g, &env, "một", None).unwrap(); let p2 = xuat(&g, &env, "hai", None).unwrap();
        // hai lan cung giay co the lech ten; neu trung thi phai co them duoi -2
        assert!(p1.starts_with(&g) && p1.file_name().unwrap().to_string_lossy().starts_with("chan-doan-") && p1.exists());
        if p1 == p2 { panic!("khong duoc ghi de") }
        assert!(fs::read_to_string(&p1).unwrap().contains("một") && fs::read_to_string(&p2).unwrap().contains("hai"));
        let a = ghi_moi(&g, "co-dinh", "lan1").unwrap(); let b = ghi_moi(&g, "co-dinh", "lan2").unwrap();
        assert_eq!((a.file_name().unwrap().to_string_lossy().as_ref(), b.file_name().unwrap().to_string_lossy().as_ref()), ("co-dinh.txt", "co-dinh-2.txt"));
        assert_eq!((fs::read_to_string(&a).unwrap(), fs::read_to_string(&b).unwrap()), ("lan1".to_string(), "lan2".to_string()));
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn ghi_ra_va_env_that() {
        let g = std::env::temp_dir().join(format!("mtn_cdra_{}", std::process::id())); let p = g.join("cd.txt"); let _ = fs::create_dir_all(&g); ghi_ra(&p, "x").unwrap(); assert_eq!(fs::read_to_string(&p).unwrap(), "x");
        assert!(ghi_ra(&g, "x").unwrap_err().contains("không ghi được"));
        let e = Env::that("hang".into(), "sap".into()); assert!(!e.thoi_gian.is_empty() && !e.windows.is_empty() && !e.word.is_empty() && !e.mathtype.is_empty() && !e.cache.is_empty() && !e.du_lieu.is_empty());
        assert_eq!(e.hang_doi, "hang"); assert!(e.thay.iter().all(|(a, b)| !a.is_empty() && !b.is_empty()));
        let _ = fs::remove_dir_all(&g);
    }
}
