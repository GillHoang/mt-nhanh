//! Bo cai: chinh file exe nay, khi ten bat dau bang "TDE-Tools-Setup" (hay "MT-Nhanh-Setup": ban cu tai ve luu ten do). Phan mem truoc day ten la MT Nhanh; thu muc cai, ten exe va file nut giu ten cu de cai de len nhau. Cai cho rieng nguoi dung, khong can quyen quan tri.
use crate::{cuaso, goviet, loi::{Loi, Ma}, mt, nut, taicho::w, viet};
use std::{ffi::c_void, fs, os::windows::process::CommandExt, path::{Path, PathBuf}, ptr::{null, null_mut}};
use windows_sys::{core::GUID, Win32::{System::{Com::*, Registry::*}, UI::{Shell::*, WindowsAndMessaging::*}}};

pub const BAN: &str = env!("CARGO_PKG_VERSION");
const KHOA: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MTNhanh";

fn cho() -> Result<PathBuf, String> { Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("không thấy LOCALAPPDATA")?).join(r"Programs\MT Nhanh")) }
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
        for (t, v) in [("DisplayName", "TDE Tools (MathType Euclid 12)".to_string()), ("DisplayVersion", BAN.into()), ("Publisher", "Tâm Đức".into()), ("Contact", cuaso::TAC_GIA.into()), ("HelpLink", cuaso::BAO_LOI.into()), ("InstallLocation", exe.parent().unwrap().to_string_lossy().into()), ("DisplayIcon", e.to_string()), ("UninstallString", format!("\"{e}\" --go-cai")), ("QuietUninstallString", format!("\"{e}\" --go-cai --im"))] { let v = w(&v); RegSetValueExW(k, w(t).as_ptr(), 0, REG_SZ, v.as_ptr() as _, v.len() as u32 * 2); }
        for (t, v) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", fs::metadata(exe).map_or(3000, |m| m.len() as u32 / 1024))] { RegSetValueExW(k, w(t).as_ptr(), 0, REG_DWORD, &v as *const _ as _, 4); }
        RegCloseKey(k);
    }
    Ok(())
}
fn ban(e: &std::io::Error) -> bool { matches!(e.raw_os_error(), Some(5 | 32 | 33)) }
fn sap() -> bool { mt::file_font().exists() }

/// Lam f; Word hay TDE Tools dang giu file thi hoi thu lai
fn kien_nhan(im: bool, f: impl Fn() -> Result<(), Loi>) -> Result<(), Loi> {
    loop { match f() { Err(e) if !im && e.ma == Ma::DangMo => if cuaso::hoi_chung(&e.chu, MB_RETRYCANCEL | MB_ICONWARNING) != IDRETRY { return Err(e); }, r => return r } }
}
/// true: vua doi tu ten MT Nhanh sang TDE Tools
fn cai_that(im: bool, tv: bool) -> Result<bool, Loi> {
    let g = cho()?; let exe = g.join("MT-Nhanh.exe"); let minh = std::env::current_exe().map_err(|e| e.to_string())?; let nut_f = nut::cho_cai()?.join(nut::TEN);
    fs::create_dir_all(&g).map_err(|e| format!("không tạo được thư mục cài: {e}"))?; fs::create_dir_all(nut_f.parent().unwrap()).map_err(|e| e.to_string())?;
    goviet::tat();
    if minh != exe { kien_nhan(im, || fs::copy(&minh, &exe).map(|_| ()).map_err(|e| if ban(&e) { Loi::moi(Ma::DangMo, "TDE Tools đang mở. Hãy đóng nó rồi bấm Retry.") } else { format!("không chép được chương trình: {e}").into() }))?; }
    let doi = doi_loi_tat(&cho_loi_tat(), &exe)?;
    ghi_so(&exe)?;
    if tv { viet::cai()? } else { viet::go() }
    if nut::giong(&nut_f, &exe) { return Ok(doi); }       // nut y het dang nam san: khoi bat dong Word
    kien_nhan(im, || nut::tao(&nut_f, &exe)).map(|_| doi)
}
/// Bo cai do chinh TDE Tools tai ve: nguoi dung da bam Cap nhat nen khong hoi lai, giu nguyen lua chon tieng Viet cu
pub fn cap_nhat() -> i32 {
    goviet::tat();
    // cho cua so cu dong han
    if let Ok(exe) = cho().map(|g| g.join("MT-Nhanh.exe")) { for _ in 0..50 { if !exe.exists() || fs::OpenOptions::new().write(true).open(&exe).is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); } }
    match cai_that(false, viet::da_cai()) {
        Ok(doi) => { cuaso::bao(&format!("Đã cập nhật TDE Tools lên v{BAN}.\n\n{}Mở lại Word là dùng được.", if doi { "MT Nhanh nay đổi tên thành TDE Tools, lối tắt ở Desktop cũng mang tên mới. Cách dùng không đổi.\n\n" } else { "" }), false); if let Ok(g) = cho() { let _ = std::process::Command::new(g.join("MT-Nhanh.exe")).current_dir(&g).spawn(); } 0 }
        Err(e) => { crate::nhatky::ghi(&format!("cập nhật: {e}")); cuaso::bao(&format!("Chưa cập nhật xong: {e}"), true); 2 }
    }
}
pub fn cai(im: bool, mut tv: bool) -> i32 {
    if !im {
        let thieu = if sap() { "" } else { "\n\nCHÚ Ý: máy này chưa thấy MathType 7. Vẫn cài được, nhưng phải có MathType 7 thì chương trình mới chạy." };
        match cuaso::hoi_cai(&format!("Cài TDE Tools v{BAN}?"), &format!("• Chương trình TDE Tools, có lối tắt ở Desktop và Start\n• Nút Chuẩn Euclid 12 cuối thẻ Home của Word\n\nCài riêng cho người dùng này, không cần quyền quản trị.{thieu}"), "Cài tiếng Việt cho MathType: gõ $x=1 hoặc x=2$ trong Word rồi bấm nút là được", tv) { Some(x) => tv = x, None => return 1 }
    }
    match cai_that(im, tv) {
        Ok(_) => { println!("Đã cài v{BAN}"); if !im { cuaso::bao(&format!("Đã cài TDE Tools v{BAN}.\n\nĐóng hết Word rồi mở lại: nút Chuẩn Euclid 12 nằm cuối thẻ Home.\n\nVẫn chưa thấy nút? Có Word đang chạy ngầm: hãy khởi động lại máy.\n\nTác giả: {}\nBáo lỗi: {}", cuaso::TAC_GIA, cuaso::BAO_LOI), false) } 0 }
        Err(e) => { crate::nhatky::ghi(&format!("cài: {e}")); println!("LỖI: {e}"); if !im { cuaso::bao(&format!("Chưa cài xong: {e}"), true) } 2 }
    }
}
/// File trong %LOCALAPPDATA%\MTNhanh do chuong trinh tao ra: go cai dat thi xoa. Them file moi thi them vao day, khong thi thu muc con sot
fn cua_minh(t: &str) -> bool { t.starts_with("congthuc-") || t.starts_with("MT-Nhanh-Setup-v") || [crate::capnhat::SO, crate::nhatky::TEN, crate::nhatky::TEN_CU, cuaso::KET_QUA, cuaso::TEP_NGUON].contains(&t) }
pub fn go(im: bool) -> i32 {
    if !im && cuaso::hoi_chung("Gỡ TDE Tools và nút trong Word?\n\nFile Word và các bản sao lưu của bạn được giữ nguyên.", MB_YESNO | MB_ICONQUESTION) != IDYES { return 1; }
    let r = (|| -> Result<(), Loi> {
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
        let _ = fs::remove_dir(&g);
        if exe.exists() { std::process::Command::new("cmd").raw_arg(format!("/d /c ping -n 3 127.0.0.1 >nul & del \"{}\" & rmdir \"{}\"", exe.display(), g.display())).current_dir(std::env::temp_dir()).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?; }
        Ok(())
    })();
    match r { Ok(()) => { println!("Đã gỡ"); if !im { cuaso::bao("Đã gỡ TDE Tools.", false) } 0 } Err(e) => { println!("LỖI: {e}"); if !im { cuaso::bao(&format!("Chưa gỡ xong: {e}"), true) } 2 } }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn go_het_file_cua_minh() {
        for t in ["congthuc-5.kho", "MT-Nhanh-Setup-v2026.1.1.exe", crate::capnhat::SO, "nhatky.txt", "nhatky-cu.txt", cuaso::KET_QUA, "nguon.txt"] { assert!(cua_minh(t), "{t}") }
        for t in ["cua toi.docx", "ghi chu.txt"] { assert!(!cua_minh(t), "{t}") }
    }
    #[test] fn doi_ten() {
        let g = std::env::temp_dir().join(format!("mtn_ten_{}", std::process::id())); let _ = fs::remove_dir_all(&g); let ds = [g.join("a"), g.join("b")]; for x in &ds { fs::create_dir_all(x).unwrap() }
        fs::write(ds[0].join(LOI_TAT_CU), b"x").unwrap(); let exe = std::env::current_exe().unwrap();
        assert!(doi_loi_tat(&ds, &exe).unwrap()); for x in &ds { assert!(x.join(LOI_TAT).exists() && !x.join(LOI_TAT_CU).exists()) } assert!(!doi_loi_tat(&ds, &exe).unwrap());
        fs::remove_dir_all(&g).unwrap();
    }
}
