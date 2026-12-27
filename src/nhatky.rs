//! Nhat ky loi tren may nguoi dung (%LOCALAPPDATA%\MTNhanh\nhatky.txt) de gui kem khi bao loi. Khong gui di dau, khong ghi noi dung de.
use std::{fs, io::Write, path::Path};
use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};

pub const TEN: &str = "nhatky.txt"; pub const TEN_CU: &str = "nhatky-cu.txt";
const TOI_DA: u64 = 256 << 10;

/// Ghi them mot dong. Hong thi thoi: nhat ky khong duoc lam hong viec chinh
pub fn ghi(s: &str) {
    if cfg!(test) { return; }
    if let Some(g) = crate::capnhat::cho() { let _ = ghi_vao(&g, TOI_DA, s); }
}
fn ghi_vao(g: &Path, toi_da: u64, s: &str) -> std::io::Result<()> {
    fs::create_dir_all(g)?; let f = g.join(TEN); if fs::metadata(&f).is_ok_and(|m| m.len() > toi_da) { fs::rename(&f, g.join(TEN_CU))?; }
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    let dong = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} v{} [{}] {}\r\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, crate::caidat::BAN, std::process::id(), s.split_whitespace().collect::<Vec<_>>().join(" "));
    fs::OpenOptions::new().create(true).append(true).open(f)?.write_all(dong.as_bytes())       // ghi mot lan: nhieu tien trinh cung ghi khong xen vao nhau
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn ghi_va_xoay() {
        let g = std::env::temp_dir().join(format!("mtn_nk_{}", std::process::id())); let _ = fs::remove_dir_all(&g); let doc = |t: &str| fs::read_to_string(g.join(t)).unwrap_or_default();
        ghi_vao(&g, 200, "một\nhai\r\nba").unwrap(); let t = doc(TEN); assert_eq!(t.lines().count(), 1, "{t}"); assert!(t.contains("một hai ba") && t.contains(crate::caidat::BAN));
        for i in 0..50 { ghi_vao(&g, 200, &format!("dong {i}")).unwrap(); } assert!(doc(TEN).contains("dong 49") && doc(TEN).len() < 400 && doc(TEN_CU).len() < 400 && !doc(TEN_CU).is_empty());
        fs::remove_dir_all(&g).unwrap();
    }
}
