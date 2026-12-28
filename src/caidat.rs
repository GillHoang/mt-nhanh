//! Bo cai: chinh file exe nay, khi ten bat dau bang "TDE-Tools-Setup" (hay "MT-Nhanh-Setup": ban cu tai ve luu ten do). Phan mem truoc day ten la MT Nhanh; thu muc cai, ten exe va file nut giu ten cu de cai de len nhau. Cai cho rieng nguoi dung, khong can quyen quan tri.
use crate::{goviet, hodo, loi::{Loi, Ma}, mt, nut, paths, taicho::w, viet};
pub use crate::paths::BAN;
use std::{ffi::c_void, fs, os::windows::process::CommandExt, path::{Path, PathBuf}, ptr::{null, null_mut}};
use windows_sys::{core::GUID, Win32::{System::{Com::*, Registry::*}, UI::{Shell::*, WindowsAndMessaging::*}}};

const KHOA: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MTNhanh";

fn cho() -> Result<PathBuf, String> { Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("không thấy LOCALAPPDATA")?).join(r"Programs\MT Nhanh")) }
/// Lenh mt-nhanh go trong Terminal hay cho AI goi: ban sao cua exe, doi sang kieu console de noi goi biet cho xong va nhan ma thoat. Nam thu muc rieng vi Windows coi mt-nhanh.exe va MT-Nhanh.exe la mot
const LENH: &str = "lenh"; const LENH_EXE: &str = "mt-nhanh.exe"; const KHOA_PATH: &str = "Environment";
/// Tien trinh nay la lenh mt-nhanh, khong phai cua so
pub fn la_lenh() -> bool { std::env::current_exe().is_ok_and(|p| p.parent().and_then(Path::file_name).is_some_and(|t| t == LENH)) }
fn exe_cua_so() -> Option<PathBuf> { Some(std::env::current_exe().ok()?.parent()?.parent()?.join("MT-Nhanh.exe")) }
/// Go mt-nhanh khong kem gi: mo cua so roi tra lai dau nhac ngay
pub fn mo_cua_so() { if let Some(p) = exe_cua_so() { unsafe { ShellExecuteW(null_mut(), w("open").as_ptr(), w(&p.to_string_lossy()).as_ptr(), null(), null(), SW_SHOWNORMAL); } } }
/// Doi kieu chuong trinh trong dau file PE: 2 cua so, 3 console
fn doi_kieu(b: &mut [u8], kieu: u16) -> bool {
    let Some(p) = b.get(0x3c..0x40).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize) else { return false }; if b.get(p..p + 4) != Some(b"PE\0\0") { return false; }
    let Some(x) = b.get_mut(p + 92..p + 94) else { return false }; if !matches!(x, [2 | 3, 0]) { return false; } x.copy_from_slice(&kieu.to_le_bytes()); true
}
fn cung(a: &str, b: &str) -> bool { let s = |x: &str| x.trim().trim_matches('"').trim_end_matches('\\').to_lowercase(); s(a) == s(b) }
/// None: khong phai doi gi. Cac muc khac giu nguyen tung chu
fn them_path(cu: &str, g: &str) -> Option<String> { if cu.split(';').any(|x| cung(x, g)) { None } else if cu.is_empty() || cu.ends_with(';') { Some(format!("{cu}{g}")) } else { Some(format!("{cu};{g}")) } }
fn bo_path(cu: &str, g: &str) -> Option<String> { cu.split(';').any(|x| cung(x, g)).then(|| cu.split(';').filter(|x| !cung(x, g)).collect::<Vec<_>>().join(";")) }
/// Sua PATH cua rieng nguoi dung. Doc khong duoc hay kieu la thi khong dung vao
fn doi_path(khoa: &str, f: impl Fn(&str) -> Option<String>) -> Result<bool, String> {
    let (ten, mut k): (_, HKEY) = (w("Path"), null_mut());
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, w(khoa).as_ptr(), 0, KEY_READ | KEY_WRITE, &mut k) != 0 { return Err("không mở được PATH".into()); }
        let r = (|| {
            let (mut kieu, mut n) = (REG_EXPAND_SZ, 0u32); let cu = match RegQueryValueExW(k, ten.as_ptr(), null(), &mut kieu, null_mut(), &mut n) {
                2 => { kieu = REG_EXPAND_SZ; String::new() }
                0 if matches!(kieu, REG_SZ | REG_EXPAND_SZ) => { let mut b = vec![0u16; n as usize / 2 + 1]; if RegQueryValueExW(k, ten.as_ptr(), null(), null_mut(), b.as_mut_ptr() as _, &mut n) != 0 { return Err("không đọc được PATH".into()); } b.truncate(n as usize / 2); while b.last() == Some(&0) { b.pop(); } String::from_utf16(&b).map_err(|_| "PATH có chữ lạ")? }
                _ => return Err("không đọc được PATH".to_string()) };
            let Some(moi) = f(&cu) else { return Ok(false) }; let v = w(&moi); let r = if moi.is_empty() { RegDeleteValueW(k, ten.as_ptr()) } else { RegSetValueExW(k, ten.as_ptr(), 0, kieu, v.as_ptr() as _, v.len() as u32 * 2) }; if r == 0 { Ok(true) } else { Err("không ghi được PATH".into()) }
        })(); RegCloseKey(k); r
    }
}
/// Bao cho Explorer doc lai PATH, Terminal mo sau do thay ngay lenh moi
fn bao_path() { unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, w("Environment").as_ptr() as isize, SMTO_ABORTIFHUNG, 300, null_mut()); } }
fn dat_lenh(g: &Path, exe: &Path) -> Result<PathBuf, String> {
    let d = g.join(LENH); let l = d.join(LENH_EXE); fs::create_dir_all(&d).map_err(|e| e.to_string())?; let mut b = fs::read(exe).map_err(|e| e.to_string())?; if !doi_kieu(&mut b, 3) { return Err("file chương trình lạ".into()); }
    for x in fs::read_dir(&d).into_iter().flatten().flatten() { if x.file_name().to_string_lossy().starts_with("cu-") { let _ = fs::remove_file(x.path()); } }
    if fs::read(&l).ok().as_ref() == Some(&b) { return Ok(d); }
    // lenh dang chay thi khong ghi de duoc nhung doi ten duoc
    if l.exists() && fs::remove_file(&l).is_err() { fs::rename(&l, d.join(format!("cu-{}.tmp", std::process::id()))).map_err(|e| e.to_string())? }
    crate::taicho::ghi_thay(&l, &b).map_err(|e| e.to_string())?; Ok(d)
}
/// Lenh chi la phan them: hong thi ghi nhat ky, chuong trinh van cai xong
fn cai_lenh(g: &Path, exe: &Path) { match dat_lenh(g, exe).and_then(|d| doi_path(KHOA_PATH, |p| them_path(p, &d.to_string_lossy()))) { Ok(doi) => if doi { bao_path() }, Err(e) => crate::nhatky::ghi(&format!("lệnh mt-nhanh: {e}")) } }
fn go_lenh(g: &Path) {
    let d = g.join(LENH); match doi_path(KHOA_PATH, |p| bo_path(p, &d.to_string_lossy())) { Ok(true) => bao_path(), Ok(false) => {} Err(e) => crate::nhatky::ghi(&format!("lệnh mt-nhanh: {e}")) }
    for x in fs::read_dir(&d).into_iter().flatten().flatten() { if fs::remove_file(x.path()).is_err() { let _ = fs::rename(x.path(), g.join(format!("go-lenh-{}.tmp", std::process::id()))); } } let _ = fs::remove_dir(&d);
}
const LOI_TAT: &str = "TDE Tools.lnk"; const LOI_TAT_CU: &str = "MT Nhanh.lnk";
/// Desktop va Start
fn cho_loi_tat() -> Vec<PathBuf> {
    [CSIDL_PROGRAMS, CSIDL_DESKTOPDIRECTORY].iter().filter_map(|&c| { let mut b = [0u16; 260]; (unsafe { SHGetFolderPathW(null_mut(), c as i32, null_mut(), 0, b.as_mut_ptr()) } == 0).then(|| PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|&x| x == 0).unwrap_or(0)]))) }).collect()
}
/// Dat loi tat ten moi, bo loi tat ten cu. true: may nay tung cai ban ten MT Nhanh
fn doi_loi_tat(cho: &[PathBuf], exe: &Path) -> Result<bool, String> {
    let mut cu = false; for g in cho { tao_lnk(&g.join(LOI_TAT), exe)?; cu |= fs::remove_file(g.join(LOI_TAT_CU)).is_ok() } Ok(cu)
}
/// Tao file .lnk qua IShellLinkW, goi thang bang ham ao
fn tao_lnk(lnk: &Path, exe: &Path) -> Result<(), String> {
    const LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046); const ISL: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046); const IPF: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);
    type F1 = unsafe extern "system" fn(*mut c_void, *const u16) -> i32;
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32); let (mut l, mut p): (*mut c_void, *mut c_void) = (null_mut(), null_mut());
        if CoCreateInstance(&LINK, null_mut(), CLSCTX_INPROC_SERVER, &ISL, &mut l) < 0 { return Err("không tạo được lối tắt".into()); }
        let ham = |o: *mut c_void, i: usize| *(*(o as *mut *mut *mut c_void)).add(i); let chu = |o, i, s: &str| std::mem::transmute::<*mut c_void, F1>(ham(o, i))(o, w(s).as_ptr());
        chu(l, 20, &exe.to_string_lossy()); chu(l, 9, &exe.parent().unwrap().to_string_lossy()); chu(l, 7, "Mọi công thức trong Word về MathType Euclid 12");
        let r = std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32>(ham(l, 0))(l, &IPF, &mut p);
        let r = if r >= 0 { let r = std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32>(ham(p, 6))(p, w(&lnk.to_string_lossy()).as_ptr(), 1); std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void) -> u32>(ham(p, 2))(p); r } else { r };
        std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void) -> u32>(ham(l, 2))(l); if r < 0 { Err("không lưu được lối tắt".into()) } else { Ok(()) }
    }
}
fn ghi_so(exe: &Path) -> Result<(), String> {
    let e = exe.to_string_lossy(); let mut k: HKEY = null_mut();
    unsafe {
        if RegCreateKeyExW(HKEY_CURRENT_USER, w(KHOA).as_ptr(), 0, null(), 0, KEY_WRITE, null(), &mut k, null_mut()) != 0 { return Err("không ghi được mục gỡ cài đặt".into()); }
        let ghi = |ten: &str, kieu: u32, ptr: *const u16, n: u32| RegSetValueExW(k, w(ten).as_ptr(), 0, kieu, ptr as _, n);
        let mut hong = None;
        for (t, v) in [("DisplayName", "TDE Tools (MathType Euclid 12)".to_string()), ("DisplayVersion", BAN.into()), ("Publisher", "Tâm Đức".into()), ("Contact", paths::TAC_GIA.into()), ("HelpLink", paths::BAO_LOI.into()), ("InstallLocation", exe.parent().unwrap().to_string_lossy().into()), ("DisplayIcon", e.to_string()), ("UninstallString", format!("\"{e}\" --go-cai")), ("QuietUninstallString", format!("\"{e}\" --go-cai --im"))] {
            let v = w(&v); if ghi(t, REG_SZ, v.as_ptr(), v.len() as u32 * 2) != 0 { hong = Some("không ghi được thông tin gỡ cài đặt"); break; }
        }
        if hong.is_none() {
            for (t, v) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", fs::metadata(exe).map_or(6000, |m| m.len() as u32 / 512))] {
                if ghi(t, REG_DWORD, &v as *const _ as *const u16, 4) != 0 { hong = Some("không ghi được thông tin gỡ cài đặt"); break; }
            }
        }
        RegCloseKey(k);
        if let Some(s) = hong { return Err(s.into()); }
    }
    Ok(())
}
fn ban(e: &std::io::Error) -> bool { matches!(e.raw_os_error(), Some(5 | 32 | 33)) }
fn sap() -> bool { mt::file_font().exists() }

/// Lam f; Word hay TDE Tools dang giu file thi hoi thu lai
fn kien_nhan(im: bool, f: impl Fn() -> Result<(), Loi>) -> Result<(), Loi> {
    loop { match f() { Err(e) if !im && e.ma == Ma::DangMo => if hodo::hoi_chung(&e.chu, MB_RETRYCANCEL | MB_ICONWARNING) != IDRETRY { return Err(e); }, r => return r } }
}
/// true: vua doi tu ten MT Nhanh sang TDE Tools
fn cai_that(im: bool, tv: bool) -> Result<bool, Loi> {
    let g = cho()?; let exe = g.join("MT-Nhanh.exe"); let minh = if la_lenh() { exe.clone() } else { std::env::current_exe().map_err(|e| e.to_string())? }; let nut_f = nut::cho_cai()?.join(nut::TEN);
    fs::create_dir_all(&g).map_err(|e| format!("không tạo được thư mục cài: {e}"))?; fs::create_dir_all(nut_f.parent().unwrap()).map_err(|e| e.to_string())?;
    goviet::tat();
    if minh != exe { kien_nhan(im, || { let b = fs::read(&minh).map_err(|e| format!("không đọc được chương trình: {e}"))?; crate::taicho::ghi_thay(&exe, &b).map_err(|e| if ban(&e) { Loi::moi(Ma::DangMo, "TDE Tools đang mở. Hãy đóng nó rồi bấm Retry.") } else { format!("không chép được chương trình: {e}").into() }) })?; }
    let doi = doi_loi_tat(&cho_loi_tat(), &exe)?;
    ghi_so(&exe)?; cai_lenh(&g, &exe);
    if tv { viet::cai()? } else { viet::go() }
    if nut::giong(&nut_f, &exe) { return Ok(doi); }       // nut y het dang nam san: khoi bat dong Word
    if nut::word_dang_chay() && nut_f.exists() { crate::nhatky::ghi("Word đang mở, giữ nút Word cũ và để lần mở TDE Tools sau tự tạo lại"); return Ok(doi); }
    kien_nhan(im, || nut::tao(&nut_f, &exe))?;
    let bo = nut::xoa_disabled(); if bo > 0 { crate::nhatky::ghi(&format!("đã xoá {bo} mục Word vô hiệu hoá nút cũ")); }
    Ok(doi)
}
/// Bo cai do chinh TDE Tools tai ve: nguoi dung da bam Cap nhat nen khong hoi lai, giu nguyen lua chon tieng Viet cu
pub fn cap_nhat() -> i32 {
    goviet::tat();
    // cho cua so cu dong han
    if let Ok(exe) = cho().map(|g| g.join("MT-Nhanh.exe")) { for _ in 0..50 { if !exe.exists() || fs::OpenOptions::new().write(true).open(&exe).is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); } }
    match cai_that(false, viet::da_cai()) {
        Ok(doi) => { hodo::bao(&format!("Đã cập nhật TDE Tools lên v{BAN}.\n\n{}Mở lại Word là dùng được.", if doi { "MT Nhanh nay đổi tên thành TDE Tools, lối tắt ở Desktop cũng mang tên mới. Cách dùng không đổi.\n\n" } else { "" }), false); if let Ok(g) = cho() { let _ = std::process::Command::new(g.join("MT-Nhanh.exe")).current_dir(&g).spawn(); } 0 }
        Err(e) => { crate::nhatky::ghi(&format!("cập nhật: {e}")); hodo::bao(&format!("Chưa cập nhật xong: {e}"), true); 2 }
    }
}
pub fn cai(im: bool, mut tv: bool) -> i32 {
    if !im {
        let thieu = if sap() { "" } else { "\n\nCHÚ Ý: máy này chưa thấy MathType 7. Vẫn cài được, nhưng phải có MathType 7 thì chương trình mới chạy." };
        match hodo::hoi_cai(&format!("Cài TDE Tools v{BAN}?"), &format!("• Chương trình TDE Tools, có lối tắt ở Desktop và Start\n• Nút Chuẩn Euclid 12 cuối thẻ Home của Word\n• Lệnh mt-nhanh để gõ trong Terminal hoặc cho AI gọi\n\nCài riêng cho người dùng này, không cần quyền quản trị.{thieu}"), "Cài tiếng Việt cho MathType: gõ $x=1 hoặc x=2$ trong Word rồi bấm nút là được", tv) { Some(x) => tv = x, None => return 1 }
    }
    match cai_that(im, tv) {
        Ok(_) => { println!("Đã cài v{BAN}"); if !im { hodo::bao(&format!("Đã cài TDE Tools v{BAN}.\n\nĐóng hết Word rồi mở lại: nút Chuẩn Euclid 12 nằm cuối thẻ Home.\n\nVẫn chưa thấy nút? Có Word đang chạy ngầm: hãy khởi động lại máy.\n\nTác giả: {}\nBáo lỗi: {}", paths::TAC_GIA, paths::BAO_LOI), false) } 0 }
        Err(e) => { crate::nhatky::ghi(&format!("cài: {e}")); println!("LỖI: {e}"); if !im { hodo::bao(&format!("Chưa cài xong: {e}"), true) } 2 }
    }
}
/// File trong %LOCALAPPDATA%\MTNhanh do chuong trinh tao ra: go cai dat thi xoa. Them file moi thi them vao day, khong thi thu muc con sot
fn cua_minh(t: &str) -> bool { t.starts_with("congthuc-") || t.starts_with("MT-Nhanh-Setup-v") || t.starts_with("chan-doan-") || [crate::capnhat::SO, crate::nhatky::TEN, crate::nhatky::TEN_CU, crate::nhatky::TEN_THONG_KE, "thong-ke-cu.txt", crate::mt::TEN_PID, paths::KET_QUA, paths::TEP_NGUON].contains(&t) }
fn go_that(im: bool) -> Result<(), Loi> {
    let n = nut::cho_cai()?.join(nut::TEN);
    kien_nhan(im, || match fs::remove_file(&n) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(if ban(&e) { Loi::moi(Ma::DangMo, "Word đang mở. Hãy đóng hết Word rồi thử lại.\n\nNếu không thấy cửa sổ Word nào thì có Word chạy ngầm: hãy khởi động lại máy rồi gỡ lại.") } else { e.to_string().into() }), _ => Ok(()) })?;
    for g in cho_loi_tat() { for t in [LOI_TAT, LOI_TAT_CU] { let _ = fs::remove_file(g.join(t)); } }
    goviet::tat(); viet::go();
    if let Some(d) = std::env::var_os("LOCALAPPDATA") { for f in fs::read_dir(PathBuf::from(&d).join("MTNhanh")).into_iter().flatten().flatten() { if cua_minh(&f.file_name().to_string_lossy()) { let _ = fs::remove_file(f.path()); } } let _ = fs::remove_dir(PathBuf::from(d).join("MTNhanh")); }
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w(KHOA).as_ptr()); }
    // exe dang chay khong tu xoa duoc: nho cmd xoa sau vai giay
    let g = cho()?; let exe = g.join("MT-Nhanh.exe");
    // doi ten truoc: cai lai ngay thi lenh don cham khong dung vao ban moi
    let cu = g.join(format!("go-{}.tmp", std::process::id())); let exe = if fs::remove_file(&exe).is_err() && fs::rename(&exe, &cu).is_ok() { cu } else { exe };
    go_lenh(&g); let _ = fs::remove_dir(&g);
    let lenh = g.join(format!("go-lenh-{}.tmp", std::process::id())); if exe.exists() || lenh.exists() {
        // đường dẫn truyền qua biến môi trường: cmd không mở rộng % lần hai, dấu & trong tên thư mục nằm trong ngoặc kép
        std::process::Command::new("cmd").env("MTN_GO_EXE", &exe).env("MTN_GO_LENH", &lenh).env("MTN_GO_DIR", &g)
            .raw_arg("/d /c ping -n 3 127.0.0.1 >nul & del \"%MTN_GO_EXE%\" \"%MTN_GO_LENH%\" & rmdir \"%MTN_GO_DIR%\"")
            .current_dir(std::env::temp_dir()).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}
pub fn go(im: bool) -> i32 {
    if !im && hodo::hoi_chung("Gỡ TDE Tools và nút trong Word?\n\nFile Word và các bản sao lưu của bạn được giữ nguyên.", MB_YESNO | MB_ICONQUESTION) != IDYES { return 1; }
    match go_that(im) { Ok(()) => { println!("Đã gỡ"); if !im { hodo::bao("Đã gỡ TDE Tools.", false) } 0 } Err(e) => { println!("LỖI: {e}"); if !im { hodo::bao(&format!("Chưa gỡ xong: {e}"), true) } 2 } }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn go_het_file_cua_minh() {
        for t in ["congthuc-5.kho", "MT-Nhanh-Setup-v2026.1.1.exe", "chan-doan-20261228-010203.txt", crate::capnhat::SO, "nhatky.txt", "nhatky-cu.txt", "thong-ke.txt", "thong-ke-cu.txt", crate::mt::TEN_PID, paths::KET_QUA, "nguon.txt"] { assert!(cua_minh(t), "{t}") }
        for t in ["cua toi.docx", "ghi chu.txt"] { assert!(!cua_minh(t), "{t}") }
    }
    #[test] fn path_giu_nguyen_muc_khac() {
        let g = r"C:\Users\Hải Anh\AppData\Local\Programs\MT Nhanh\lenh"; let cu = r"%USERPROFILE%\bin;;C:\a b\;C:\x";
        let m = them_path(cu, g).unwrap(); assert_eq!(m, format!("{cu};{g}")); assert_eq!(them_path(&m, g), None); assert_eq!(them_path(&m.replace("lenh", "LENH\\"), g), None); assert_eq!(bo_path(&m, g).unwrap(), cu); assert_eq!(bo_path(cu, g), None); assert_eq!((them_path("", g).unwrap(), bo_path(g, g).unwrap()), (g.to_string(), String::new())); assert_eq!(them_path("a;", g).unwrap(), format!("a;{g}"));
    }
    #[test] fn path_trong_registry() {
        let khoa = format!(r"Software\TDE-Tools-Thu-{}", std::process::id()); assert!(doi_path(&khoa, |_| Some("x".into())).is_err()); let mut k: HKEY = null_mut(); unsafe { assert_eq!(RegCreateKeyExW(HKEY_CURRENT_USER, w(&khoa).as_ptr(), 0, null(), 0, KEY_ALL_ACCESS, null(), &mut k, null_mut()), 0) }
        let doc = || { let mut s = String::new(); doi_path(&khoa, |p| { s_dat(p); None }).unwrap(); s += &S.lock().unwrap(); s }; static S: std::sync::Mutex<String> = std::sync::Mutex::new(String::new()); fn s_dat(p: &str) { *S.lock().unwrap() = p.into() }
        assert_eq!(doi_path(&khoa, |p| them_path(p, "C:\\Đề")), Ok(true)); assert_eq!(doc(), "C:\\Đề"); assert_eq!(doi_path(&khoa, |p| them_path(p, "C:\\Đề")), Ok(false));
        // kieu cu cua gia tri duoc giu
        let v = w("%A%;b"); unsafe { RegSetValueExW(k, w("Path").as_ptr(), 0, REG_SZ, v.as_ptr() as _, v.len() as u32 * 2) }; doi_path(&khoa, |p| them_path(p, "c")).unwrap(); assert_eq!(doc(), "%A%;b;c"); let mut kieu = 0; unsafe { RegQueryValueExW(k, w("Path").as_ptr(), null(), &mut kieu, null_mut(), null_mut()) }; assert_eq!(kieu, REG_SZ);
        // kieu la: khong dung vao
        unsafe { RegSetValueExW(k, w("Path").as_ptr(), 0, REG_DWORD, &7u32 as *const _ as _, 4) }; assert!(doi_path(&khoa, |_| Some("x".into())).is_err()); unsafe { RegCloseKey(k); RegDeleteTreeW(HKEY_CURRENT_USER, w(&khoa).as_ptr()); }
    }
    #[test] fn lenh_la_ban_console() {
        let g = std::env::temp_dir().join(format!("mtn_lenh_{}", std::process::id())); let _ = fs::remove_dir_all(&g); let exe = std::env::current_exe().unwrap(); let d = dat_lenh(&g, &exe).unwrap(); let l = d.join(LENH_EXE); let (a, b) = (fs::read(&exe).unwrap(), fs::read(&l).unwrap()); let khac: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect(); assert!(a.len() == b.len() && khac.len() <= 1);
        let p = u32::from_le_bytes(b[0x3c..0x40].try_into().unwrap()) as usize; assert_eq!(b[p + 92], 3); let mut c = b.clone(); assert!(doi_kieu(&mut c, 2) && c[p + 92] == 2); assert!(!doi_kieu(&mut b"MZ".to_vec(), 3) && !doi_kieu(&mut vec![0; 200], 3));
        // cap nhat luc lenh dang chay: van thay duoc
        fs::write(&l, b"ban cu").unwrap(); { use std::os::windows::fs::OpenOptionsExt; let _h = fs::OpenOptions::new().read(true).share_mode(5).open(&l).unwrap(); dat_lenh(&g, &exe).unwrap(); } assert_eq!(fs::read(&l).unwrap(), b); dat_lenh(&g, &exe).unwrap(); assert_eq!(fs::read_dir(&d).unwrap().count(), 1); fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn doi_ten() {
        let g = std::env::temp_dir().join(format!("mtn_ten_{}", std::process::id())); let _ = fs::remove_dir_all(&g); let ds = [g.join("a"), g.join("b")]; for x in &ds { fs::create_dir_all(x).unwrap() }
        fs::write(ds[0].join(LOI_TAT_CU), b"x").unwrap(); let exe = std::env::current_exe().unwrap();
        assert!(doi_loi_tat(&ds, &exe).unwrap()); for x in &ds { assert!(x.join(LOI_TAT).exists() && !x.join(LOI_TAT_CU).exists()) } assert!(!doi_loi_tat(&ds, &exe).unwrap());
        fs::remove_dir_all(&g).unwrap();
    }
}
