//! Cap nhat tu GitHub: hoi ban moi nhat, tai bo cai, doi chieu ma SHA-256 roi moi chay. Khong gui thong tin gi cua nguoi dung.
use crate::{caidat::BAN, taicho::w};
use regex::Regex;
use std::{fs, path::PathBuf, ptr::{null, null_mut}, time::{SystemTime, UNIX_EPOCH}};
use windows_sys::Win32::{Networking::WinHttp::*, Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE}};

// Kho van ten mt-nhanh: ban cu chi nhan dia chi nay, doi ten kho la nguoi dang dung het cap nhat duoc
const API: &str = "https://api.github.com/repos/GillHoang/mt-nhanh/releases/latest";
const TOI_DA: usize = 64 << 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Moi { pub ban: String, pub url: String, pub ma: String }

pub fn cho() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("MTNhanh")) }
pub const SO: &str = "capnhat.txt";
fn so(b: &str) -> Vec<u32> { b.split('.').map(|x| x.parse().unwrap_or(0)).collect() }

struct H(*mut core::ffi::c_void);
impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { WinHttpCloseHandle(self.0); } } } }

/// Tai mot dia chi https; tien(da tai, tong) de bao tien do
fn tai(url: &str, tien: impl Fn(usize, usize)) -> Result<Vec<u8>, String> {
    let loi = || "Không tải được. Hãy kiểm tra mạng rồi thử lại.".to_string();
    let (may, duong) = url.strip_prefix("https://").and_then(|x| x.split_once('/')).ok_or_else(loi)?;
    unsafe {
        let s = H(WinHttpOpen(w("TDE-Tools").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0)); if s.0.is_null() { return Err(loi()); }
        WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 30000);
        let c = H(WinHttpConnect(s.0, w(may).as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0)); if c.0.is_null() { return Err(loi()); }
        let r = H(WinHttpOpenRequest(c.0, w("GET").as_ptr(), w(&format!("/{duong}")).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE)); if r.0.is_null() { return Err(loi()); }
        if WinHttpSendRequest(r.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(r.0, null_mut()) == 0 { return Err(loi()); }
        let hoi = |k: u32| { let (mut v, mut n) = (0u32, 4u32); (WinHttpQueryHeaders(r.0, k | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut v as *mut _ as _, &mut n, null_mut()) != 0).then_some(v) };
        if hoi(WINHTTP_QUERY_STATUS_CODE) != Some(200) { return Err(loi()); }
        let tong = hoi(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize; let (mut o, mut b) = (vec![], vec![0u8; 65536]);
        loop {
            let mut n = 0; if WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n) == 0 { return Err(loi()); }
            if n == 0 { break; } o.extend(&b[..n as usize]); if o.len() > TOI_DA { return Err(loi()); } tien(o.len(), tong);
        }
        if tong > 0 && o.len() != tong { return Err(loi()); }
        Ok(o)
    }
}
fn doc(t: &str) -> Option<Moi> {
    let ban = Regex::new(r#""tag_name"\s*:\s*"v?(\d+(?:\.\d+)+)""#).unwrap().captures(t)?[1].to_string();
    // ma va dia chi phai cua cung mot file, va dung kho cua tac gia
    let m = Regex::new(r#""digest"\s*:\s*"sha256:([0-9a-f]{64})"[^{}]*?"browser_download_url"\s*:\s*"(https://github\.com/GillHoang/mt-nhanh/releases/download/[^"\\]+\.exe)""#).unwrap().captures(t)?;
    Some(Moi { ban, ma: m[1].to_string(), url: m[2].to_string() })
}
fn moi_hon(a: &str, b: &str) -> bool { so(a) > so(b) }
/// Hoi GitHub. Ok(None): dang dung ban moi nhat
pub fn hoi() -> Result<Option<Moi>, String> {
    let m = doc(&String::from_utf8_lossy(&tai(API, |_, _| {})?)).ok_or("Không đọc được thông tin bản mới.")?;
    Ok(moi_hon(&m.ban, BAN).then_some(m))
}
fn sha256(b: &[u8]) -> Option<String> { let mut o = [0u8; 32]; (unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, b.as_ptr(), b.len() as u32, o.as_mut_ptr(), 32) } == 0).then(|| o.iter().map(|x| format!("{x:02x}")).collect()) }
fn dung(b: &[u8], ma: &str) -> bool { b.starts_with(b"MZ") && sha256(b).as_deref() == Some(ma) }
/// Tai bo cai ve va kiem. Tra ve duong dan file da dung ma
pub fn lay(m: &Moi, tien: impl Fn(usize, usize)) -> Result<PathBuf, String> {
    let b = tai(&m.url, tien)?; if !dung(&b, &m.ma) { return Err("File tải về bị hỏng nên không cài. Hãy thử lại.".into()); }
    let g = cho().ok_or("không thấy LOCALAPPDATA")?; let f = g.join(format!("MT-Nhanh-Setup-v{}.exe", m.ban));
    fs::create_dir_all(&g).and_then(|_| fs::write(&f, b)).map_err(|_| "Không lưu được bản mới vào máy. Hãy khởi động lại máy rồi thử lại.".to_string())?; Ok(f)
}
/// Xoa bo cai cu da tai
pub fn don() { if let Some(g) = cho() { for f in fs::read_dir(g).into_iter().flatten().flatten() { if f.file_name().to_string_lossy().starts_with("MT-Nhanh-Setup-v") { let _ = fs::remove_file(f.path()); } } } }

// ---------------------------------------------------------------- nhac trong Word: moi ngay hoi mot lan, moi ban nhac mot lan
fn doc_so() -> (u64, String, String) { let t = cho().and_then(|g| fs::read_to_string(g.join(SO)).ok()).unwrap_or_default(); let mut l = t.lines().map(|x| x.to_string()); (l.next().and_then(|x| x.parse().ok()).unwrap_or(0), l.next().unwrap_or_default(), l.next().unwrap_or_default()) }
fn ghi_so(luc: u64, moi: &str, nhac: &str) { if let Some(g) = cho() { let _ = fs::create_dir_all(&g); let _ = fs::write(g.join(SO), format!("{luc}\n{moi}\n{nhac}\n")); } }
pub fn hoi_ngam() {
    let nay = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |x| x.as_secs()); if nay.abs_diff(doc_so().0) < 86400 { return; }
    std::thread::spawn(move || if let Ok(m) = hoi() { ghi_so(nay, &m.map_or(String::new(), |m| m.ban), &doc_so().2) });
}
/// Ban moi chua nhac lan nao
pub fn nhac() -> Option<String> { let (l, m, n) = doc_so(); if m.is_empty() || m == n || !moi_hon(&m, BAN) { return None; } ghi_so(l, &m, &m); Some(m) }

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn so_ban() { assert!(moi_hon("2026.12.10", "2026.12.9")); assert!(moi_hon("2027.1.0", "2026.12.31")); assert!(!moi_hon("2026.12.5", "2026.12.5")); assert!(!moi_hon("2026.12.4", "2026.12.5")); }
    #[test] fn ma_sai() { let b = b"MZabc"; let m = sha256(b).unwrap(); assert!(dung(b, &m)); assert!(!dung(b"MZabd", &m)); assert!(!dung(b"<html>", &sha256(b"<html>").unwrap())); assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); }
    #[test] fn mat_mang() { assert!(tai("https://khong-co-that.invalid/x", |_, _| {}).unwrap_err().contains("mạng")); assert!(tai("http://github.com/x", |_, _| {}).is_err()); }
    #[test] fn doc_tin() {
        let d = "a".repeat(64); let j = |u: &str| format!(r#"{{"tag_name":"v2099.1.2","assets":[{{"name":"x","uploader":{{"id":1}},"digest":"sha256:{d}","browser_download_url":"{u}"}}],"body":"\"tag_name\":\"v1\""}}"#);
        assert_eq!(doc(&j("https://github.com/GillHoang/mt-nhanh/releases/download/v2099.1.2/a.exe")).unwrap().ban, "2099.1.2"); assert!(doc(&j("https://github.com/ke-gian/mt-nhanh/releases/download/v1/a.exe")).is_none()); assert!(doc("{}").is_none());
    }
    #[test] #[ignore] fn that() { let m = doc(&String::from_utf8_lossy(&tai(API, |_, _| {}).unwrap())).unwrap(); println!("{m:?}"); let f = lay(&m, |_, _| {}).unwrap(); println!("{} {}", f.display(), fs::metadata(&f).unwrap().len()); let sai = Moi { ma: "0".repeat(64), ..m }; println!("{:?}", lay(&sai, |_, _| {})); }
}
