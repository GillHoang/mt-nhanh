//! Cap nhat tu GitHub: hoi ban moi nhat, tai bo cai, doi chieu ma SHA-256 va chu ky cua tac gia (chuky.rs) roi moi chay. Khong gui thong tin gi cua nguoi dung.
use crate::{chuky, giu, paths::BAN, taicho::w};
use regex::Regex;
use std::{ffi::c_void, fs, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::{LazyLock, Mutex}, time::{SystemTime, UNIX_EPOCH}};
use windows_sys::Win32::{Foundation::CloseHandle, Networking::WinHttp::*, System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject}};

// Kho van ten mt-nhanh: ban cu chi nhan dia chi nay, doi ten kho la nguoi dang dung het cap nhat duoc
const API: &str = "https://api.github.com/repos/GillHoang/mt-nhanh/releases?per_page=30";
/// Cu hon ban moi nhat tung nay ban thi bat cap nhat
const BAT_BUOC: usize = 10;
const TOI_DA: usize = 64 << 20;

/// cach: so ban da ra sau ban dang dung; tt: tom tat cac ban do, moi nhat truoc
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moi { pub ban: String, pub url: String, pub ma: String, /// dia chi file chu ky; fail-closed: thieu chu ky/khoa thi khong cap nhat
    pub ky: String, pub cach: usize, pub tt: Vec<String> }
impl Moi { pub fn ep(&self) -> bool { self.cach >= BAT_BUOC } }

pub fn cho() -> Option<PathBuf> { crate::paths::du_lieu() }
pub const SO: &str = "capnhat.txt";
fn so(b: &str) -> Vec<u32> { b.split('.').map(|x| x.parse().unwrap_or(0)).collect() }

struct H(*mut core::ffi::c_void);
impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { WinHttpCloseHandle(self.0); } } } }

/// Host duoc phep: chi GitHub va cac host GitHub chuyen huong toi
const MAY_CHO: [&str; 4] = ["api.github.com", "github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"];
fn tach(url: &str) -> Option<(&str, &str)> {
    let (may, duong) = url.strip_prefix("https://")?.split_once('/')?;
    MAY_CHO.iter().any(|x| x.eq_ignore_ascii_case(may)).then_some((may, duong))
}
/// Dia chi redirect tuong doi theo dia chi goc; None neu khong phai https hoac khong thuoc allowlist
fn dia_chi_tiep(goc: &str, vi_tri: &str) -> Option<String> {
    let v = vi_tri.trim(); if v.is_empty() || v.contains(['\r', '\n']) { return None; }
    if v.contains("://") { return tach(v).map(|_| v.to_string()); }
    let (may, duong) = tach(goc)?;
    if let Some(p) = v.strip_prefix('/') { let d = format!("/{p}"); return tach(&format!("https://{may}{d}")).map(|_| format!("https://{may}{d}")); }
    let base = format!("/{duong}"); let thu_muc = base.rsplit_once('/').map_or("/", |(a, _)| a);
    let d = format!("{thu_muc}/{v}"); tach(&format!("https://{may}{d}")).map(|_| format!("https://{may}{d}"))
}
struct LoiTai { buoc: &'static str, ma: u32 }
/// Mot lan tai: Ok(Ok(noi dung)) khi 200, Ok(Err(dia chi tiep)) khi redirect, Err khi loi
fn tai_lan(may: &str, duong: &str, tien: &impl Fn(usize, usize)) -> Result<Result<Vec<u8>, String>, LoiTai> {
    let ma_loi = || unsafe { windows_sys::Win32::Foundation::GetLastError() };
    unsafe {
        let s = H(WinHttpOpen(w("TDE-Tools").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0)); if s.0.is_null() { return Err(LoiTai { buoc: "mở phiên", ma: ma_loi() }); }
        WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 30000);
        let pol: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        if WinHttpSetOption(s.0, WINHTTP_OPTION_REDIRECT_POLICY, &pol as *const _ as _, std::mem::size_of::<u32>() as u32) == 0 { return Err(LoiTai { buoc: "đặt chuyển hướng", ma: ma_loi() }); }
        let c = H(WinHttpConnect(s.0, w(may).as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0)); if c.0.is_null() { return Err(LoiTai { buoc: "kết nối", ma: ma_loi() }); }
        let r = H(WinHttpOpenRequest(c.0, w("GET").as_ptr(), w(&format!("/{duong}")).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE)); if r.0.is_null() { return Err(LoiTai { buoc: "tạo yêu cầu", ma: ma_loi() }); }
        if WinHttpSendRequest(r.0, null(), 0, null(), 0, 0, 0) == 0 { return Err(LoiTai { buoc: "gửi yêu cầu", ma: ma_loi() }); }
        if WinHttpReceiveResponse(r.0, null_mut()) == 0 { return Err(LoiTai { buoc: "nhận phản hồi", ma: ma_loi() }); }
        let hoi = |k: u32| { let (mut v, mut n) = (0u32, 4u32); (WinHttpQueryHeaders(r.0, k | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut v as *mut _ as _, &mut n, null_mut()) != 0).then_some(v) };
        let ma = hoi(WINHTTP_QUERY_STATUS_CODE);
        if matches!(ma, Some(301 | 302 | 303 | 307 | 308)) {
            let (mut n, mut b) = (0u32, Vec::new());
            WinHttpQueryHeaders(r.0, WINHTTP_QUERY_LOCATION, null(), null_mut(), &mut n, null_mut());
            if n > 0 { b = vec![0u16; n as usize / 2 + 1]; if WinHttpQueryHeaders(r.0, WINHTTP_QUERY_LOCATION, null(), b.as_mut_ptr() as _, &mut n, null_mut()) == 0 { b.clear(); } }
            return Ok(Err(String::from_utf16_lossy(&b).trim_end_matches('\0').to_string()));
        }
        if ma != Some(200) { return Err(LoiTai { buoc: "mã HTTP", ma: ma.unwrap_or(0) }); }
        let tong = hoi(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize; let (mut o, mut b) = (vec![], vec![0u8; 65536]);
        loop {
            let mut n = 0; if WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n) == 0 { return Err(LoiTai { buoc: "đọc dữ liệu", ma: ma_loi() }); }
            if n == 0 { break; }
            o.extend(&b[..n as usize]); if o.len() > TOI_DA { return Err(LoiTai { buoc: "quá dung lượng", ma: 0 }); }
            tien(o.len(), tong);
        }
        if tong > 0 && o.len() != tong { return Err(LoiTai { buoc: "thiếu dữ liệu", ma: 0 }); }
        Ok(Ok(o))
    }
}
/// Tai mot dia chi https thuoc allowlist; tien(da tai, tong) de bao tien do. Tu xu ly redirect de kiem tra allowlist tung buoc
fn tai(url: &str, tien: impl Fn(usize, usize)) -> Result<Vec<u8>, String> {
    let may = url.split('/').nth(2).unwrap_or("");
    let loi = |buoc: &str, ma: u32| { crate::nhatky::ghi(&format!("tải {may}: lỗi {buoc} (mã {ma})")); "Không tải được. Hãy kiểm tra mạng rồi thử lại.".to_string() };
    let mut dia = url.to_string();
    for _ in 0..6 {
        let (may, duong) = tach(&dia).ok_or_else(|| loi("địa chỉ", 0))?;
        match tai_lan(may, duong, &tien) {
            Ok(Ok(b)) => return Ok(b),
            Ok(Err(loc)) => { if loc.is_empty() { return Err(loi("chuyển hướng", 0)); } dia = dia_chi_tiep(&dia, &loc).ok_or_else(|| loi("chuyển hướng", 0))?; }
            Err(e) => return Err(loi(e.buoc, e.ma)),
        }
    }
    Err(loi("quá số lần chuyển hướng", 0))
}
static MD_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\([^)]*\)").unwrap());
/// Bo dau markdown, ky tu dieu khien; dai qua thi cat
fn sach(l: &str) -> String {
    let l = MD_LINK.replace_all(l, "$1").replace("**", "").replace('`', ""); let l: String = l.chars().filter(|c| !c.is_control()).collect(); let l = l.trim();
    if l.chars().count() > 160 { format!("{}...", l.chars().take(157).collect::<String>().trim_end()) } else { l.to_string() }
}
/// Phan "### Tóm tắt" trong ghi chu ban phat hanh: toi da 3 gach dau dong. Khong co thi lay dong dau
fn tom_tat(t: &str) -> Vec<String> {
    let gach = |l: &str| l.trim().strip_prefix("- ").or(l.trim().strip_prefix("* ")).map(sach).filter(|x| !x.is_empty());
    let mut v = vec![]; let mut l = t.lines().skip_while(|l| !(l.trim_start().starts_with('#') && sach(l.trim_start_matches([' ', '#'])).trim_end_matches(':').to_lowercase() == "tóm tắt"));
    if l.next().is_some() { for x in l.filter(|x| !x.trim().is_empty()) { match gach(x) { Some(x) => v.push(x), None => break } } }
    if v.is_empty() { v.extend(t.lines().map(|l| gach(l).unwrap_or_else(|| sach(l.trim_start_matches([' ', '#'])))).find(|l| !l.is_empty())) }
    v.truncate(3); v
}
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^v?(\d+(?:\.\d+)+)$").unwrap());
static MA_SHA: LazyLock<Regex> = LazyLock::new(|| Regex::new("^sha256:([0-9a-f]{64})$").unwrap());
static URL_EXE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https://github\.com/GillHoang/mt-nhanh/releases/download/v(\d+(?:\.\d+)+)/([A-Za-z0-9._-]+\.exe)$").unwrap());
/// Doc danh sach ban phat hanh, so voi ban dang dung. Ban nhap, ban thu, ban chua dinh kem bo cai thi bo qua
fn doc(t: &str, dang: &str, co_khoa: bool) -> Option<Moi> {
    let d: serde_json::Value = serde_json::from_str(t).ok()?;
    let mut v: Vec<(Moi, &str)> = d.as_array()?.iter().filter(|r| r["draft"] != true && r["prerelease"] != true).filter_map(|r| {
        let ban = TAG.captures(r["tag_name"].as_str()?)?[1].to_string();
        // ma va dia chi phai cua cung mot file, dung kho va dung phien ban cua tac gia
        let (ma, url) = r["assets"].as_array()?.iter().find_map(|a| { let u = a["browser_download_url"].as_str()?; let c = URL_EXE.captures(u)?; if &c[1] != ban { return None; } Some((MA_SHA.captures(a["digest"].as_str()?)?[1].to_string(), u.to_string())) })?;
        let ky = if co_khoa { let k = format!("{url}.ky"); r["assets"].as_array()?.iter().any(|a| a["browser_download_url"] == k.as_str()).then_some(k)? } else { String::new() };
        Some((Moi { ban, url, ma, ky, cach: 0, tt: vec![] }, r["body"].as_str().unwrap_or("")))
    }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(so(&x.0.ban)));
    let cach = v.iter().filter(|x| moi_hon(&x.0.ban, dang)).count(); let tt = v[..cach].iter().flat_map(|x| tom_tat(x.1)).take(5).collect();
    v.into_iter().next().map(|x| Moi { cach, tt, ..x.0 })
}
fn moi_hon(a: &str, b: &str) -> bool { so(a) > so(b) }
/// Hoi GitHub va ghi lai de nhac trong Word. Ok(None): dang dung ban moi nhat
pub fn hoi() -> Result<Option<Moi>, String> {
    if chuky::khoa().is_empty() { return Err("Chưa có khoá công khai nên không kiểm tra được bản cập nhật.".into()); }
    let m = doc(&String::from_utf8_lossy(&tai(API, |_, _| {})?), BAN, true).ok_or("Không đọc được thông tin bản mới.")?; let m = moi_hon(&m.ban, BAN).then_some(m);
    let (ban, cach, tt) = m.clone().map_or_else(Default::default, |m| (m.ban, m.cach, m.tt));
    { let _g = khoa_so(); ghi_so(&So { luc: bay_gio(), ban, cach, tt, ..doc_so() }); }
    Ok(m)
}
fn sha256(b: &[u8]) -> Option<String> { Some(chuky::hex(&chuky::sha(b)?)) }
fn dung(b: &[u8], ma: &str) -> bool { b.starts_with(b"MZ") && sha256(b).as_deref() == Some(ma) }
/// Fail-closed: khong co khoa cong khai hoac thieu/ sai chu ky thi khong cai
fn nhan(khoa: &[chuky::Khoa], m: &Moi, b: &[u8], ky: &str) -> Result<(), String> {
    let loi = |s: &str, c: &str| { crate::nhatky::ghi(&format!("bộ cài v{}: {s}, {} byte", m.ban, b.len())); Err(c.to_string()) };
    if khoa.is_empty() { return loi("chưa có khoá công khai", "Bản cập nhật chưa được ký kiểm tra nên không cài. Hãy báo cho tác giả."); }
    if !dung(b, &m.ma) { return loi("sai mã SHA-256", "File tải về bị hỏng nên không cài. Hãy thử lại."); }
    if !chuky::dung(khoa, &m.ban, b, ky) { return loi("sai chữ ký", "Bản mới này không phải do tác giả phát hành nên không cài. Hãy bấm \"Báo lỗi qua Facebook\" để báo cho tác giả."); }
    Ok(())
}
/// Tai bo cai ve va kiem. Tra ve duong dan file da dung ma
pub fn lay(m: &Moi, tien: impl Fn(usize, usize)) -> Result<PathBuf, String> {
    let khoa = chuky::khoa();
    if khoa.is_empty() { return Err("Chưa có khoá công khai nên không cài bản cập nhật. Hãy báo cho tác giả.".into()); }
    if m.ky.is_empty() { return Err("Bản cập nhật thiếu chữ ký nên không cài. Hãy báo cho tác giả.".into()); }
    let ky = String::from_utf8_lossy(&tai(&m.ky, |_, _| {})?).into_owned();
    let b = tai(&m.url, tien)?; nhan(&khoa, m, &b, &ky)?;
    let g = cho().ok_or("không thấy LOCALAPPDATA")?; let f = g.join(format!("MT-Nhanh-Setup-v{}.exe", m.ban));
    let loi_luu = || "Không lưu được bản mới vào máy. Hãy khởi động lại máy rồi thử lại.".to_string();
    fs::create_dir_all(&g).map_err(|_| loi_luu())?;
    crate::taicho::ghi_thay(&f, &b).map_err(|_| loi_luu())?;
    if !kiem_file(&f, &m.ma) { let _ = fs::remove_file(&f); return Err("Bản cập nhật lưu xuống không khớp mã SHA-256 nên không cài. Hãy thử lại.".into()); }
    Ok(f)
}
/// Kiểm lại file đã lưu ngay trước khi chạy: đề phòng có tiến trình khác thay file giữa hai bước
pub fn kiem_file(f: &Path, ma: &str) -> bool { fs::read(f).is_ok_and(|b| dung(&b, ma)) }
/// Xoa bo cai cu da tai
pub fn don() { if let Some(g) = cho() { for f in fs::read_dir(g).into_iter().flatten().flatten() { if f.file_name().to_string_lossy().starts_with("MT-Nhanh-Setup-v") { let _ = fs::remove_file(f.path()); } } } }

// ---------------------------------------------------------------- nhac trong Word: moi ngay hoi mot lan, moi ban nhac mot lan
/// Ba dong dau giu nguyen thu tu cua ban truoc 2026.12.15
#[derive(Default, Debug, PartialEq)]
struct So { luc: u64, ban: String, nhac: String, cach: usize, thu: String, tt: Vec<String> }
fn doc_chu(t: &str) -> So { let mut l = t.lines().map(ToString::to_string); let mut k = || l.next().unwrap_or_default(); So { luc: k().parse().unwrap_or(0), ban: k(), nhac: k(), cach: k().parse().unwrap_or(0), thu: k(), tt: l.collect() } }
fn viet_chu(s: &So) -> String { format!("{}\n{}\n{}\n{}\n{}\n{}", s.luc, s.ban, s.nhac, s.cach, s.thu, s.tt.iter().map(|x| format!("{x}\n")).collect::<String>()) }
/// Khoa doc-sua-ghi capnhat.txt giua luong nen va UI trong cung tien trinh
static SO_KHOA: Mutex<()> = Mutex::new(());
/// Them khoa dat ten giua cac tien trinh (nhieu Word / TDE Tools cung ghi mot file)
struct KhoaSo { _trong: std::sync::MutexGuard<'static, ()>, h: *mut c_void, da_giu: bool }
impl Drop for KhoaSo {
    fn drop(&mut self) {
        if !self.h.is_null() { unsafe { if self.da_giu { ReleaseMutex(self.h); } CloseHandle(self.h); } }
    }
}
fn khoa_so() -> KhoaSo {
    let trong = giu(&SO_KHOA);
    let h = unsafe { CreateMutexW(null_mut(), 0, w("TDE-Tools-CapNhat").as_ptr()) };
    let da_giu = !h.is_null() && matches!(unsafe { WaitForSingleObject(h, 5000) }, 0 | 0x80);
    KhoaSo { _trong: trong, h, da_giu }
}
fn doc_so() -> So { doc_chu(&cho().and_then(|g| fs::read_to_string(g.join(SO)).ok()).unwrap_or_default()) }
fn ghi_so(s: &So) {
    if let Some(g) = cho() {
        let _ = fs::create_dir_all(&g); let f = g.join(SO);
        if let Err(e) = crate::taicho::ghi_thay(&f, viet_chu(s).as_bytes()) { crate::nhatky::ghi(&format!("không ghi được {SO}: {e}")); }
    }
}
fn bay_gio() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |x| x.as_secs()) }
pub fn hoi_ngam() { let luc = { let _g = khoa_so(); doc_so().luc }; if bay_gio().abs_diff(luc) >= 86400 { std::thread::spawn(|| { let _ = hoi(); }); } }
/// Ban moi can nhac trong Word: moi ban mot lan, da qua cu thi lan nao cung nhac
pub fn nhac() -> Option<Moi> {
    let _g = khoa_so();
    let s = doc_so(); if !moi_hon(&s.ban, BAN) { return None; } let m = Moi { ban: s.ban.clone(), cach: s.cach, tt: s.tt.clone(), ..Default::default() };
    if s.ban == s.nhac { return m.ep().then_some(m); } ghi_so(&So { nhac: s.ban.clone(), ..s }); Some(m)
}
/// Bat buoc cap nhat ma da thu ban nay roi van con ban cu (bi chan, dang mo Word...): lan sau cho dung tam, khong khoa nguoi dung o ngoai
pub fn ghi_thu(ban: &str) { let _g = khoa_so(); ghi_so(&So { thu: ban.into(), ..doc_so() }) }
pub fn da_thu(ban: &str) -> bool { let _g = khoa_so(); doc_so().thu == ban }

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn so_ban() { assert!(moi_hon("2026.12.10", "2026.12.9")); assert!(moi_hon("2027.1.0", "2026.12.31")); assert!(!moi_hon("2026.12.5", "2026.12.5")); assert!(!moi_hon("2026.12.4", "2026.12.5")); }
    #[test] fn ma_sai() { let b = b"MZabc"; let m = sha256(b).unwrap(); assert!(dung(b, &m)); assert!(!dung(b"MZabd", &m)); assert!(!dung(b"<html>", &sha256(b"<html>").unwrap())); assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); }
    #[test] fn mat_mang() { assert!(tai("https://khong-co-that.invalid/x", |_, _| {}).unwrap_err().contains("mạng")); assert!(tai("http://github.com/x", |_, _| {}).is_err()); }
    #[test] fn chan_redirect_va_dia_chi_la() {
        for u in ["https://github.com.evil/x", "https://evil.com/x", "http://github.com/x", "https://github.com@evil.com/x"] { assert!(tai(u, |_, _| {}).is_err(), "{u}"); }
        assert_eq!(dia_chi_tiep("https://github.com/a/b", "/c/d").as_deref(), Some("https://github.com/c/d"));
        assert_eq!(dia_chi_tiep("https://github.com/a/b", "c.exe").as_deref(), Some("https://github.com/a/c.exe"));
        assert_eq!(dia_chi_tiep("https://github.com/a/b", "https://objects.githubusercontent.com/x").as_deref(), Some("https://objects.githubusercontent.com/x"));
        assert!(dia_chi_tiep("https://github.com/a/b", "http://objects.githubusercontent.com/x").is_none());
        assert!(dia_chi_tiep("https://github.com/a/b", "https://evil.com/x").is_none());
    }
    fn r(ban: &str, kho: &str, them: &str, chu: &str) -> String { format!(r#"{{"tag_name":"v{ban}","draft":false,"prerelease":false,{them}"assets":[{{"name":"x","uploader":{{"id":1}},"digest":"sha256:{}","browser_download_url":"https://github.com/{kho}/mt-nhanh/releases/download/v{ban}/a.exe"}}],"body":{}}}"#, "a".repeat(64), serde_json::Value::from(chu)) }
    #[test] fn doc_tin() {
        let g = "GillHoang"; let d = |v: &[String], dang: &str| doc(&format!("[{}]", v.join(",")), dang, false);
        let m = d(&[r("2099.1.2", g, "", "\"tag_name\":\"v9999.1\""), r("2099.1.10", g, "", "### Tóm tắt\n- A"), r("2099.1.1", g, "", "x")], "2099.1.1").unwrap(); assert_eq!((m.ban.as_str(), m.cach, m.tt[0].as_str()), ("2099.1.10", 2, "A")); assert!(m.url.contains("/v2099.1.10/") && !m.ep());
        assert_eq!(d(&[r("2099.1.1", g, "", "")], "2099.1.1").unwrap().cach, 0);
        assert!(d(&[r("2099.1.2", "ke-gian", "", "")], "1.0").is_none()); assert!(doc("{}", "1.0", false).is_none()); assert!(doc("[]", "1.0", false).is_none()); assert!(doc("<html>", "1.0", false).is_none());
        let thieu = r#"{"tag_name":"v2099.9.9","draft":false,"prerelease":false,"assets":[],"body":null}"#.to_string(); assert_eq!(d(&[thieu, r("2099.8.8", g, r#""x":1,"#, "")], "1.0").unwrap().ban, "2099.8.8");
        let nhap = r("2099.9.9", g, "", "").replace(r#""prerelease":false"#, r#""prerelease":true"#); assert_eq!(d(&[nhap, r("2099.8.8", g, "", "")], "1.0").unwrap().ban, "2099.8.8");
    }
    /// Da co khoa: ban phat hanh thieu chu ky coi nhu chua ra, file chu ky phai nam canh dung bo cai do
    #[test] fn can_chu_ky() {
        let g = "GillHoang"; let co = |ban: &str, ten: &str| r(ban, g, "", "").replace(r#"a.exe"}"#, &format!(r#"a.exe"}},{{"digest":null,"browser_download_url":"https://github.com/GillHoang/mt-nhanh/releases/download/v{ban}/{ten}"}}"#)); let d = |v: &[String], k: bool| doc(&format!("[{}]", v.join(",")), "1.0", k);
        let v = [r("2099.1.4", g, "", ""), co("2099.1.3", "b.exe.ky"), co("2099.1.2", "a.exe.ky")]; let m = d(&v, true).unwrap(); assert_eq!((m.ban.as_str(), m.cach), ("2099.1.2", 1)); assert!(m.ky.ends_with("/v2099.1.2/a.exe.ky")); let m = d(&v, false).unwrap(); assert_eq!((m.ban.as_str(), m.cach, m.ky.as_str()), ("2099.1.4", 3, "")); assert!(d(&v[..2], true).is_none());
    }
    #[test] fn nhan_ban_moi() {
        let b = b"MZthu"; let k = chuky::doc_khoa("5caf560f6ed180017d4348d71a56b95f81a5d1ec1b50e8cb89fd5061db8ff88e33eed3d27d5bae6f13dde45b1a58229c24ae48fd11daaa3d5fc2ba6e8c459eed"); let ky = "321ff3460c191596b97c9a500e4074399a161afd0737ed2d8604311200eb83636853e590d921c716068b5571a3a3c08ca1e914c847dba50ae4c65a17c7b8772d";
        let m = Moi { ban: "2099.1.2".into(), ma: sha256(b).unwrap(), ..Default::default() }; assert!(nhan(&[], &m, b, "").unwrap_err().contains("chưa được ký"), "không có khoá thì phải từ chối cập nhật"); assert!(nhan(&k, &m, b, ky).is_ok()); assert!(nhan(&k, &m, b, "").unwrap_err().contains("không phải do tác giả")); assert!(nhan(&k, &Moi { ban: "2099.1.3".into(), ..m.clone() }, b, ky).is_err()); assert!(nhan(&k, &m, b"MZthv", "").unwrap_err().contains("bị hỏng"));
    }
    #[test] fn qua_cu() { for (n, ep) in [(9, false), (10, true), (11, true)] { let v: Vec<_> = (1..=n).map(|i| r(&format!("2099.1.{i}"), "GillHoang", "", &format!("### Tóm tắt\n- Mục {i}\n- Hai"))).collect(); let m = doc(&format!("[{}]", v.join(",")), "2099.1.0", false).unwrap(); assert_eq!((m.cach, m.ep(), m.tt.len()), (n, ep, 5)); assert_eq!(m.tt[0], format!("Mục {n}")); } }
    #[test] fn tom() {
        assert_eq!(tom_tat("Chào\r\n\r\n## Tóm tắt:\r\n\r\n- **Mới:** gõ `x`, xem [ở đây](https://a.b)\r\n* Hai\r\n\r\n### Chi tiết\r\n- Ba"), ["Mới: gõ x, xem ở đây", "Hai"]);
        assert_eq!(tom_tat("**Sửa lỗi gõ.**\n- Một"), ["Sửa lỗi gõ."]); assert_eq!(tom_tat("### Tóm tắt\n- 1\n- 2\n- 3\n- 4").len(), 3); assert!(tom_tat(" \n").is_empty()); assert_eq!(tom_tat(&"ă".repeat(300))[0].chars().count(), 160);
    }
    /// Quen viet ghi chu cho ban sap phat hanh thi test hong
    #[test] fn ghi_chu_ban_nay() { let t = include_str!(concat!("../ghi-chu/v", env!("CARGO_PKG_VERSION"), ".md")); assert!(t.lines().any(|l| l == "### Tóm tắt")); let v = tom_tat(t); assert!(!v.is_empty() && v.iter().all(|x| !x.ends_with("...")), "{v:?}"); }
    #[test] fn so_nho() {
        let s = So { luc: 5, ban: "2099.1.2".into(), nhac: String::new(), cach: 12, thu: "2099.1.1".into(), tt: vec!["A".into(), "B".into()] }; assert_eq!(doc_chu(&viet_chu(&s)), s); assert_eq!(doc_chu(""), So::default());
        let cu = doc_chu("7\n2099.1.2\n2099.1.2\n"); assert_eq!((cu.luc, cu.ban.as_str(), cu.nhac.as_str(), cu.cach), (7, "2099.1.2", "2099.1.2", 0));
    }
    #[test] #[ignore] fn that() { let m = doc(&String::from_utf8_lossy(&tai(API, |_, _| {}).unwrap()), "2026.12.3", true).unwrap(); println!("{m:#?}"); let f = lay(&m, |_, _| {}).unwrap(); println!("{} {}", f.display(), fs::metadata(&f).unwrap().len()); let sai = Moi { ma: "0".repeat(64), ..m }; println!("{:?}", lay(&sai, |_, _| {})); }
    /// N4: tải thật bản mới nhất, xác minh chữ ký; sửa 1 byte hoặc sai phiên bản thì phải từ chối. Chạy tay trước phát hành: cargo test -- --ignored
    #[test] #[ignore] fn tai_va_xac_minh_that() {
        let ds = String::from_utf8_lossy(&tai(API, |_, _| {}).unwrap()).into_owned(); let m = doc(&ds, "1.0", true).unwrap();
        let f = lay(&m, |_, _| {}).unwrap(); let b = fs::read(&f).unwrap(); assert!(b.len() > 100_000 && b.starts_with(b"MZ"));
        let ky = String::from_utf8_lossy(&tai(&m.ky, |_, _| {}).unwrap()).into_owned(); let k = chuky::khoa(); assert!(nhan(&k, &m, &b, &ky).is_ok());
        let mut hong = b.clone(); *hong.last_mut().unwrap() ^= 1; assert!(nhan(&k, &m, &hong, &ky).is_err(), "sửa 1 byte .exe phải từ chối");
        let mut ky_hong = ky.clone(); ky_hong.replace_range(0..1, if ky.starts_with('0') { "1" } else { "0" }); assert!(nhan(&k, &m, &b, &ky_hong).is_err(), "sửa 1 byte .ky phải từ chối");
        assert!(nhan(&k, &Moi { ban: "2099.9.9".into(), ..m.clone() }, &b, &ky).is_err(), "sai phiên bản phải từ chối");
    }
}
