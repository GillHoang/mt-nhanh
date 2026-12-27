//! Nhat ky loi tren may nguoi dung (%LOCALAPPDATA%\MTNhanh\nhatky.txt) de gui kem khi bao loi. Khong gui di dau, khong ghi noi dung de.
use std::{fs, io::Write, path::Path, sync::atomic::{AtomicBool, Ordering::SeqCst}};
use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};

pub const TEN: &str = "nhatky.txt"; pub const TEN_CU: &str = "nhatky-cu.txt";
pub const TEN_THONG_KE: &str = "thong-ke.txt";
const TOI_DA: u64 = 256 << 10;
const TOI_DA_TK: u64 = 64 << 10;
static DA_BAO_LOI_GHI: AtomicBool = AtomicBool::new(false);

/// Cac dong nhat ky cuoi trong thu muc g (file xoay vong truoc, file hien tai sau), toi da so dong
pub fn doc_cuoi_o(g: &Path, so: usize) -> String {
    let doc = |t: &str| fs::read_to_string(g.join(t)).unwrap_or_default();
    let tat = format!("{}{}", doc(TEN_CU), doc(TEN));
    let v: Vec<&str> = tat.lines().collect();
    v[v.len().saturating_sub(so)..].join("\n")
}
/// Cac dong nhat ky cuoi cua thu muc du lieu hien tai (dung cho chan doan)
pub fn doc_cuoi(so: usize) -> String { crate::paths::du_lieu().map_or_default(|g| doc_cuoi_o(&g, so)) }

/// Ghi them mot dong. Hong thi thoi: nhat ky khong duoc lam hong viec chinh
pub fn ghi(s: &str) {
    if cfg!(test) { return; }
    if let Some(g) = crate::paths::du_lieu() { if let Err(e) = ghi_vao(&g, TOI_DA, s) { bao_loi_ghi(&e); } }
}
/// Su kien co level/role/op de loc va tuong quan giua tien trinh cha/con; dinh dang van tuong thich nhat ky cu
pub fn su_kien(level: &str, role: &str, op: &str, s: &str) {
    if cfg!(test) { return; }
    let op = if op.is_empty() { String::new() } else { format!(" op={op}") };
    ghi(&format!("level={level} role={role}{op} {s}"));
}
fn bao_loi_ghi(e: &std::io::Error) {
    if !DA_BAO_LOI_GHI.swap(true, SeqCst) { eprintln!("TDE Tools: không ghi được nhật ký: {e}"); }
}
fn ghi_vao(g: &Path, toi_da: u64, s: &str) -> std::io::Result<()> {
    fs::create_dir_all(g)?; let f = g.join(TEN); if fs::metadata(&f).is_ok_and(|m| m.len() > toi_da) { if let Err(e) = fs::rename(&f, g.join(TEN_CU)) { if e.kind() != std::io::ErrorKind::NotFound { bao_loi_ghi(&e); } } }
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    let dong = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} v{} [{}] {}\r\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, crate::paths::BAN, std::process::id(), s.split_whitespace().collect::<Vec<_>>().join(" "));
    fs::OpenOptions::new().create(true).append(true).open(f)?.write_all(dong.as_bytes())       // ghi mot lan: nhieu tien trinh cung ghi khong xen vao nhau
}
/// Ghi mot dong thong ke me vao thong-ke.txt (xoay vong nho); file chi o tren may nguoi dung
pub fn them_thong_ke(s: &str) {
    if cfg!(test) { return; }
    if let Some(g) = crate::paths::du_lieu() { let _ = them_thong_ke_vao(&g, TOI_DA_TK, s); }
}
fn them_thong_ke_vao(g: &Path, toi_da: u64, s: &str) -> std::io::Result<()> {
    fs::create_dir_all(g)?; let f = g.join(TEN_THONG_KE);
    if fs::metadata(&f).is_ok_and(|m| m.len() > toi_da) { fs::rename(&f, g.join("thong-ke-cu.txt"))?; }
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() }; unsafe { GetLocalTime(&mut t) }
    let dong = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}\r\n", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, s.split_whitespace().collect::<Vec<_>>().join(" "));
    fs::OpenOptions::new().create(true).append(true).open(f)?.write_all(dong.as_bytes())
}
/// Cac dong thong ke cuoi trong thu muc du lieu hien tai
pub fn doc_thong_ke(so: usize) -> String {
    let Some(g) = crate::paths::du_lieu() else { return String::new() };
    let t = format!("{}{}", fs::read_to_string(g.join("thong-ke-cu.txt")).unwrap_or_default(), fs::read_to_string(g.join(TEN_THONG_KE)).unwrap_or_default());
    let v: Vec<&str> = t.lines().collect(); v[v.len().saturating_sub(so)..].join("\n")
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn ghi_va_xoay() {
        let g = std::env::temp_dir().join(format!("mtn_nk_{}", std::process::id())); let _ = fs::remove_dir_all(&g); let doc = |t: &str| fs::read_to_string(g.join(t)).unwrap_or_default();
        ghi_vao(&g, 200, "một\nhai\r\nba").unwrap(); let t = doc(TEN); assert_eq!(t.lines().count(), 1, "{t}"); assert!(t.contains("một hai ba") && t.contains(crate::paths::BAN));
        for i in 0..50 { ghi_vao(&g, 200, &format!("dong {i}")).unwrap(); } assert!(doc(TEN).contains("dong 49") && doc(TEN).len() < 400 && doc(TEN_CU).len() < 400 && !doc(TEN_CU).is_empty());
        let cuoi = doc_cuoi_o(&g, 1000); assert!(cuoi.contains("dong 49") && cuoi.lines().count() > 1 && cuoi.lines().last().unwrap().contains("dong 49"), "{cuoi}");
        let mot = doc_cuoi_o(&g, 1); assert_eq!(mot.lines().count(), 1); assert!(mot.contains("dong 49")); assert!(doc_cuoi_o(&g, 0).is_empty());
        assert!(doc_cuoi_o(&g.join("khong-co"), 5).is_empty());
        fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn thong_ke_va_xoay() {
        let g = std::env::temp_dir().join(format!("mtn_tk_{}", std::process::id())); let _ = fs::remove_dir_all(&g);
        them_thong_ke_vao(&g, 50, "mẻ 1 file=2 giay=1.5").unwrap(); them_thong_ke_vao(&g, 50, "mẻ 2 file=3 giay=2.0").unwrap();
        let t = fs::read_to_string(g.join(TEN_THONG_KE)).unwrap(); assert!(t.contains("mẻ 1") && t.contains("mẻ 2") && t.lines().count() == 2, "{t}");
        for i in 0..10 { them_thong_ke_vao(&g, 50, &format!("mẻ {i} dữ liệu dài")) .unwrap(); }
        assert!(fs::read_to_string(g.join(TEN_THONG_KE)).unwrap().len() < 200);
        assert!(g.join("thong-ke-cu.txt").exists());
        fs::remove_dir_all(&g).unwrap();
    }
}
