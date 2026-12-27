//! Goi MT6.dll cua MathType de ap font Euclid 12 va ve anh. MathType giu kich thuoc trong vung nho chung ca may nen phai ve tuan tu.
use std::{cell::OnceCell, collections::HashMap, ffi::{c_char, c_void, CString}, fs, io::{Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}, time::{Duration, Instant}};

#[repr(C)] #[derive(Default)]
struct Dims([i32; 5]);
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(n: *const u16, h: *mut c_void, f: u32) -> *mut c_void;
    fn AddDllDirectory(n: *const u16) -> *mut c_void;
    fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void;
    fn CreateMutexW(a: *mut c_void, o: i32, n: *const u16) -> *mut c_void;
    fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    fn ReleaseMutex(h: *mut c_void) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn GetShortPathNameW(n: *const u16, o: *mut u16, k: u32) -> u32;
}
use crate::{ketqua::{noi, Tin}, loi::{Loi, Ma}, taicho::w};

pub const PHAN_DAU: &[u8] = include_bytes!("../khuon/phandau.bin");
const DUOI: usize = 28;
/// Vi tri byte kieu (trong dong / rieng dong), ngay sau ten "DSMT7\0": byte duy nhat trong phan dau duoc phep khac
pub const KIEU: usize = 11;
fn ban(s: impl Into<String>) -> Loi { Loi::moi(Ma::MtBan, s) }
const QUA_PHIEN: &str = "MathType báo quá nhiều phiên đang mở. Hãy lưu bài, đóng hết Word và MathType rồi chạy lại.";

#[derive(Clone)]
pub struct Anh { pub mtef: Vec<u8>, pub wmf: Vec<u8>, pub dims: [i32; 3] }

type FEqn = unsafe extern "system" fn(i16, i16, *const u8, i32, i16, i16, *mut u8, i32, *const c_char, *mut Dims) -> i32;
/// Khoa chung cho ca may: moi luc chi mot chuong trinh duoc goi MathType
struct Khoa(*mut c_void);
impl Drop for Khoa { fn drop(&mut self) { unsafe { ReleaseMutex(self.0); CloseHandle(self.0); } } }
/// Cho toi luot, qua lau ms thi thoi: lenh dang giu co the da treo. Lenh do sap (0x80) thi khoa ve minh nhu thuong
fn cho_khoa(ten: &str, lau: u32) -> Result<Khoa, Loi> {
    unsafe {
        let k = CreateMutexW(std::ptr::null_mut(), 0, w(ten).as_ptr()); if k.is_null() { return Err(Loi::moi(Ma::MtBan, "không tạo được khoá chung")); }
        let ngan = lau.min(1500); let mut r = WaitForSingleObject(k, ngan); if r == 0x102 && lau > ngan { noi(Tin::Tien("Đang chờ lệnh khác dùng MathType xong...".into())); r = WaitForSingleObject(k, lau - ngan); }
        if matches!(r, 0 | 0x80) { Ok(Khoa(k)) } else { CloseHandle(k); Err(Loi::moi(Ma::MtBan, format!("MathType đang bận: lệnh khác giữ quá {} giây (mã {r:#x})", lau / 1000))) }
    }
}
/// Mot dot ve lau nhat cung chi vai phut
const CHO_KHOA: u32 = 600_000;
pub struct May { h: *mut c_void, _khoa: Khoa, eqn: FEqn, dim: unsafe extern "system" fn(i16) -> i32, tam: PathBuf, noi: bool }

fn u16_(b: &[u8], i: usize) -> usize { b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize) }
fn u32_(b: &[u8], i: usize) -> usize { b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize) }
fn i16_(b: &[u8], i: usize) -> i32 { u16_(b, i) as u16 as i16 as i32 }

pub fn thu_muc() -> PathBuf { std::env::var_os("MATHTYPE_DIR").map_or(PathBuf::from(r"C:\Program Files (x86)\MathType"), PathBuf::from) }
pub fn file_font() -> PathBuf { thu_muc().join("Preferences").join("Euclid 12.eqp") }

/// Ten ngan 8.3, neu o dia co
fn ten_ngan(p: &Path) -> Option<PathBuf> { let mut b = [0u16; 600]; let n = unsafe { GetShortPathNameW(w(&p.to_string_lossy()).as_ptr(), b.as_mut_ptr(), 600) } as usize; (n > 0 && n < 600).then(|| PathBuf::from(String::from_utf16_lossy(&b[..n]))) }
/// MT6.dll chi hieu duong dan khong dau. Ten nguoi dung Windows co dau (C:\Users\Hải Anh) thi tim cho khac de ghi anh tam
fn cho_tam() -> Result<PathBuf, Loi> {
    let bien = |k: &str| std::env::var_os(k).map(PathBuf::from); let t = std::env::temp_dir();
    let ds = [Some(t.clone()), ten_ngan(&t), bien("PUBLIC"), bien("ProgramData")];
    ds.into_iter().flatten().filter(|p| p.to_string_lossy().is_ascii()).map(|p| p.join(format!("mtnhanh_{}.wmf", std::process::id()))).find(|f| fs::write(f, b"").is_ok()).ok_or_else(|| Loi::moi(Ma::MtBan, "không có chỗ ghi ảnh tạm cho MathType"))
}

/// Cong thuc da dung Euclid 12 san
pub fn chuan(m: &[u8]) -> bool { m.len() > PHAN_DAU.len() && m[..KIEU] == PHAN_DAU[..KIEU] && m[KIEU + 1..PHAN_DAU.len()] == PHAN_DAU[KIEU + 1..] }

/// Chi xet MathType ma chinh chuong trinh nay tung khoi dong (ghi o mt-pids.txt), khong kill MathType an cua chuong trinh khac
pub const TEN_PID: &str = "mt-pids.txt";
fn nho_pid(p: u32) { let g = duong_kho(); let _ = fs::create_dir_all(&g); if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(g.join(TEN_PID)) { let _ = writeln!(f, "{p}"); } }
fn pid_da_nho() -> std::collections::HashSet<u32> { fs::read_to_string(duong_kho().join(TEN_PID)).unwrap_or_default().lines().filter_map(|x| x.trim().parse().ok()).collect() }
/// MathType chay ngam ma chuong trinh mo ra no da tat (vi du TDE Tools bi tat ngang luc dang ve)
fn bo_roi() -> Vec<u32> {
    use windows_sys::Win32::{Foundation::{CloseHandle as Dong, FILETIME, HWND, INVALID_HANDLE_VALUE, LPARAM}, System::{Diagnostics::ToolHelp::*, Threading::*}, UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible}};
    unsafe extern "system" fn hien(h: HWND, v: LPARAM) -> i32 { if IsWindowVisible(h) != 0 { let mut p = 0; GetWindowThreadProcessId(h, &mut p); (*(v as *mut Vec<u32>)).push(p) } 1 }
    unsafe fn sinh(p: u32) -> Option<u64> { let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p); if h.is_null() { return None; } let mut t: [FILETIME; 4] = std::mem::zeroed(); let [a, b, c, d] = &mut t; let ok = GetProcessTimes(h, a, b, c, d) != 0; let song = WaitForSingleObject(h, 0) != 0; Dong(h); (ok && song).then(|| (t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64) }
    let nho = pid_da_nho();
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if s == INVALID_HANDLE_VALUE { return vec![]; } let mut e: PROCESSENTRY32W = std::mem::zeroed(); e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32; let (mut ds, mut song) = (vec![], std::collections::HashSet::new()); let mut co = Process32FirstW(s, &mut e);
        while co != 0 { song.insert(e.th32ProcessID); let t = String::from_utf16_lossy(&e.szExeFile); if t.split('\0').next().unwrap_or("").eq_ignore_ascii_case("MathType.exe") { ds.push((e.th32ProcessID, e.th32ParentProcessID)) } co = Process32NextW(s, &mut e); } Dong(s);
        if ds.is_empty() { return vec![]; } let mut thay: Vec<u32> = vec![]; EnumWindows(Some(hien), &mut thay as *mut _ as LPARAM);
        // so cua chuong trinh me co the da cap cho chuong trinh khac mo sau
        ds.into_iter().filter(|&(p, me)| nho.contains(&p) && !thay.contains(&p) && sinh(p).is_some_and(|t| !song.contains(&me) || sinh(me).is_some_and(|m| m > t))).map(|x| x.0).collect()
    }
}
fn tat(v: impl IntoIterator<Item = u32>) {
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE};
    for p in v { unsafe { let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, p) as *mut c_void; if !h.is_null() { TerminateProcess(h as _, 1); WaitForSingleObject(h, 3000); CloseHandle(h); } } }
}
/// Cua so an MathType dung de nhan lenh. MT6.dll tim dung cua so nay, khong thay thi tu mo MathType
const CUA_SO: &str = "DSI_RPC_Server";
fn co_cua_so(ten: &str) -> bool { use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, HWND_MESSAGE}; unsafe { !FindWindowExW(HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null(), w(ten).as_ptr()).is_null() } }
/// MathType duoc khoi dong lau toi chung nay
const LEN_LAU: Duration = Duration::from_secs(60);
/// MathType treo thi MT6.dll cho 10 giay roi sap, nen qua chung nay la chac chan ket
const THU_LAU: u64 = 15;
#[derive(Debug, PartialEq)]
enum Len { Duoc, Tat(u32), Lau }
/// Cho toi khi xong() dung. p (0: khong co) da thoat thi cho them mot chut: no co the vua giao viec cho MathType khac
fn cho_len(p: *mut c_void, lau: Duration, xong: impl Fn() -> bool) -> Len {
    use windows_sys::Win32::System::Threading::GetExitCodeProcess; let t = Instant::now(); let mut thoat: Option<Instant> = None;
    loop {
        if xong() { return Len::Duoc; }
        if !p.is_null() && thoat.is_none() && unsafe { WaitForSingleObject(p, 0) } == 0 { thoat = Some(Instant::now()) }
        if thoat.is_some_and(|x| x.elapsed() >= Duration::from_secs(2).min(lau)) { let mut m = 0; unsafe { GetExitCodeProcess(p as _, &mut m); } return Len::Tat(m); }
        if t.elapsed() >= lau { return Len::Lau; } std::thread::sleep(Duration::from_millis(50));
    }
}
/// Mo chuong trinh, khong cho no giu ong noi cua minh (giu thi cua so chinh cho mai khong thay het chu). Tra ve (tien trinh, so) hoac ma loi Windows
fn mo_rieng(lenh: &str) -> Result<(*mut c_void, u32), u32> {
    use windows_sys::Win32::{Foundation::GetLastError, System::Threading::{CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW}};
    unsafe {
        let mut s: STARTUPINFOW = std::mem::zeroed(); s.cb = std::mem::size_of::<STARTUPINFOW>() as u32; let mut p: PROCESS_INFORMATION = std::mem::zeroed(); let mut l = w(lenh);
        if CreateProcessW(std::ptr::null(), l.as_mut_ptr(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null(), &s, &mut p) == 0 { return Err(GetLastError()); }
        CloseHandle(p.hThread as _); Ok((p.hProcess as _, p.dwProcessId))
    }
}
/// Mo MathType san truoc khi goi MT6.dll. De MT6.dll tu mo thi no chi cho 10 giay, may cham la bao ma -2, va lan chay sau lai tat ngang MathType dang mo do
fn mo_san() -> Result<(), Loi> {
    let exe = thu_muc().join("MathType.exe"); if co_cua_so(CUA_SO) || !exe.exists() { return Ok(()); }
    let hong = |s: String| Err(Loi::moi(Ma::MtKhongLen, s)); noi(Tin::Tien("Đang chờ MathType khởi động...".into()));
    for lan in 0.. {
        let (h, so) = match mo_rieng(&format!("\"{}\" -mtrpc", exe.display())) { Ok(x) => x, Err(m) => return hong(format!("Windows không mở được MathType (mã {m})")) };
        nho_pid(so);
        let k = cho_len(h, LEN_LAU, || co_cua_so(CUA_SO));
        if k == Len::Lau { tat([so]) }
        unsafe { CloseHandle(h); }
        // MathType bo roi tu lan truoc co the dang chan cai moi: don roi thu lai mot lan
        let cu = if k == Len::Duoc { return Ok(()) } else { bo_roi() }; if lan > 0 || cu.is_empty() { return hong(match k { Len::Tat(m) => format!("MathType mở lên rồi tự tắt (mã {m:#x})"), _ => format!("MathType khởi động quá {} giây chưa xong", LEN_LAU.as_secs()) }); }
        tat(cu);
    }
    unreachable!()
}
/// MathType bo roi ma ket thi moi lan ve deu treo 10 giay roi sap trong MT6.dll: cho tien trinh con noi thu, hong moi tat no
fn go_ket() {
    let v = bo_roi(); if v.is_empty() { return; } let Ok(exe) = std::env::current_exe() else { return };
    use std::os::windows::process::CommandExt; let Ok(mut c) = std::process::Command::new(exe).arg("--thu-mt").creation_flags(0x0800_0000).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() else { return };
    let t = std::time::Instant::now(); while t.elapsed().as_secs() < THU_LAU { match c.try_wait() { Ok(Some(m)) if m.success() => return, Ok(None) => std::thread::sleep(std::time::Duration::from_millis(30)), _ => break } } let _ = c.kill(); let _ = c.wait();
    tat(bo_roi().into_iter().filter(|p| v.contains(p)));
}

impl May {
    pub fn mo() -> Result<Self, Loi> { Self::mo_(false) }
    /// Tien trinh con: chi noi thu, me dang giu khoa nen khong cho khoa
    pub fn thu() -> bool { Self::mo_(true).is_ok() }
    fn mo_(thu: bool) -> Result<Self, Loi> {
        unsafe {
            let khoa = cho_khoa(if thu { "TamDucMathTypeThu" } else { "TamDucMathType" }, CHO_KHOA)?;
            let mut m = May { h: std::ptr::null_mut(), _khoa: khoa, eqn: std::mem::transmute::<usize, FEqn>(1), dim: std::mem::transmute::<usize, _>(1), tam: PathBuf::new(), noi: false };
            let dll = thu_muc().join("System").join("64").join("MT6.dll");
            if !dll.exists() || !file_font().exists() { return Err(Loi::moi(Ma::ChuaCaiMt, format!("Không thấy MathType 7 ở {}. Nếu cài chỗ khác, đặt biến MATHTYPE_DIR.", thu_muc().display()))); }
            m.tam = cho_tam()?;
            AddDllDirectory(w(&thu_muc().join("System").to_string_lossy()).as_ptr());
            m.h = LoadLibraryExW(w(&dll.to_string_lossy()).as_ptr(), std::ptr::null_mut(), 0x1100);
            if m.h.is_null() { return Err(ban("Không nạp được MT6.dll")); }
            m.eqn = std::mem::transmute::<*mut c_void, FEqn>(m.ham("MTXFormEqn")?);
            m.dim = std::mem::transmute::<*mut c_void, _>(m.ham("MTGetLastDimension")?);
            let noi: unsafe extern "system" fn(i16, i16) -> i32 = std::mem::transmute(m.ham("MTAPIConnect")?);
            if !thu { mo_san()?; go_ket(); mo_san()? }
            let r = noi(0, 30);
            if r != 0 { return Err(ban(format!("Không kết nối được MathType (mã {r})"))); }
            m.noi = true;
            let doc: unsafe extern "system" fn(*const c_char, *mut u8, i16) -> i32 = std::mem::transmute(m.ham("MTGetPrefsFromFile")?);
            let f = file_font(); let f = if f.to_string_lossy().is_ascii() { f } else { ten_ngan(&f).unwrap_or(f) }; let f = CString::new(f.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
            let n = doc(f.as_ptr(), std::ptr::null_mut(), 0);
            if n == -12 { return Err(Loi::moi(Ma::QuaPhien, QUA_PHIEN)); }
            if matches!(n, -2 | -6) { return Err(Loi::moi(Ma::MtKhongLen, format!("MathType không khởi động được (mã {n})"))); }
            if n < 0 { return Err(ban(format!("MathType không đọc được bộ font Euclid 12 (mã {n})"))); }
            let dai = i16::try_from(n + 10).map_err(|_| ban(format!("bộ font Euclid 12 dài lạ ({n})")))?; let mut b = vec![0u8; dai as usize];
            doc(f.as_ptr(), b.as_mut_ptr(), dai);
            let xoa: unsafe extern "system" fn() -> i32 = std::mem::transmute(m.ham("MTXFormReset")?);
            let dat: unsafe extern "system" fn(i16, *const u8) -> i32 = std::mem::transmute(m.ham("MTXFormSetPrefs")?);
            if xoa() != 0 || dat(3, b.as_ptr()) != 0 { return Err(ban("MathType không nhận bộ font Euclid 12")); }
            Ok(m)
        }
    }
    unsafe fn ham(&self, t: &str) -> Result<*mut c_void, Loi> {
        let p = GetProcAddress(self.h, CString::new(t).unwrap().as_ptr());
        if p.is_null() { Err(ban(format!("MT6.dll thiếu hàm {t}"))) } else { Ok(p) }
    }
    pub fn ve(&self, e: &[u8]) -> Result<Anh, Loi> {
        let f = CString::new(self.tam.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        for _ in 0..6 {
            let _ = fs::remove_file(&self.tam);
            let mut d = Dims::default();
            let r = unsafe { (self.eqn)(-3, 4, e.as_ptr(), e.len() as i32, -4, 6, std::ptr::null_mut(), 0, f.as_ptr(), &mut d) };
            if r == -12 { return Err(Loi::moi(Ma::QuaPhien, QUA_PHIEN)); }
            if r < 0 { return Err(format!("MathType từ chối công thức (mã {r})").into()); }
            let dims = unsafe { [(self.dim)(1), (self.dim)(2), (self.dim)(3)] };
            let Ok(b) = fs::read(&self.tam) else { continue };
            if b.len() < 60 || dims[0] != i16_(&b, 10) - i16_(&b, 6) || dims[1] != i16_(&b, 12) - i16_(&b, 8) { continue; }
            let Some(m) = mtef_trong_wmf(&b) else { continue };
            return Ok(Anh { mtef: sach_dau(m), wmf: crate::viet::sua_anh(sua_wmf(b)), dims });
        }
        Err("MathType trả ảnh sai kích thước nhiều lần".into())
    }
}
impl Drop for May {
    fn drop(&mut self) {
        unsafe {
            if self.noi { if let Ok(p) = self.ham("MTAPIDisconnect") { let f: unsafe extern "system" fn() -> i32 = std::mem::transmute(p); f(); } }
            let _ = fs::remove_file(&self.tam);
        }
    }
}

/// MathType ghi kem ma cong thuc (da doi font) vao ghi chu cua anh
fn mtef_trong_wmf(b: &[u8]) -> Option<Vec<u8>> {
    let (mut p, mut o) = (40, vec![]);
    while p + 6 <= b.len() {
        let (n, f) = (u32_(b, p) * 2, u16_(b, p + 4));
        if f == 0 || n < 6 || p + n > b.len() { break; }
        if f == 0x626 && b[p + 10..p + n].starts_with(b"AppsMFCC") {
            let d = &b[p + 18..p + n]; let dai = u32_(d, 6); let t = &d[10..];
            if let Some(z) = t.iter().position(|&x| x == 0) {
                let t = &t[z + 1..]; let t = &t[..dai.min(t.len())];
                if !o.is_empty() || t.first() == Some(&5) { o.extend_from_slice(t); if o.len() >= u32_(d, 2) { return Some(o); } }
            }
        }
        p += n;
    }
    if o.is_empty() { None } else { Some(o) }
}

/// Phan dau MathType tra ve doi khi dinh ky tu rac trong ten font: thay bang ban chuan khi cung do dai
fn sach_dau(mut m: Vec<u8>) -> Vec<u8> {
    let n = PHAN_DAU.len();
    if m.len() > n && m[n - DUOI..n] == PHAN_DAU[n - DUOI..] { let c = m[KIEU]; m[..n].copy_from_slice(PHAN_DAU); m[KIEU] = c; }
    m
}

/// Them SetWindowOrg/Ext: thieu hai lenh nay Word ve anh lech kich thuoc
fn sua_wmf(b: Vec<u8>) -> Vec<u8> {
    let tim = |m: &[u8]| b.windows(m.len()).position(|x| x == m);
    if tim(&[5, 0, 0, 0, 0x0c, 2]).is_some_and(|i| i < 90) { return b; }
    let Some(i) = tim(&[5, 0, 0, 0, 0x2e, 1, 0x19, 0, 0, 0]).map(|i| i + 10) else { return b };
    let (l, t, r, d) = (i16_(&b, 6), i16_(&b, 8), i16_(&b, 10), i16_(&b, 12));
    let mut o = b[..28].to_vec();
    o.extend((u32_(&b, 28) as u32 + 10).to_le_bytes()); o.extend(&b[32..i]);
    for (f, y, x) in [(0x20bu16, t, l), (0x20c, d - t, r - l)] {
        o.extend(5u32.to_le_bytes()); o.extend(f.to_le_bytes()); o.extend((y as i16).to_le_bytes()); o.extend((x as i16).to_le_bytes());
    }
    o.extend(&b[i..]);
    o
}

/// Mot muc trong bo nho: chi doc/giai nen khi co nguoi hoi toi
struct MucKho { nen: u64, n: u32, crc: u32, anh: OnceCell<Option<Anh>> }
fn mo_nen(b: &[u8]) -> Option<Anh> {
    let mut v = vec![]; flate2::read::DeflateDecoder::new(b).read_to_end(&mut v).ok()?; if v.len() <= 16 { return None; }
    let j = u32_(&v, 12); let mtef = v.get(16..16 + j)?.to_vec();
    Some(Anh { dims: [u32_(&v, 0) as i32, u32_(&v, 4) as i32, u32_(&v, 8) as i32], mtef, wmf: v[16 + j..].to_vec() })
}
/// Bo nho lon hon chung nay thi lam lai tu dau
const KHO_DAY: usize = 80 << 20;
pub const TEN_KHO: &str = "congthuc-5.kho";
/// Thu muc du lieu cua chuong trinh (%LOCALAPPDATA%\MTNhanh; khong co thi o thu muc tam)
pub fn duong_kho() -> PathBuf { std::env::var_os("LOCALAPPDATA").map_or(std::env::temp_dir(), PathBuf::from).join("MTNhanh") }
/// Bo nho cong thuc tren dia: ghi noi duoi, moi muc co ma kiem tra nen tat may giua chung khong hong
pub struct Kho { f: PathBuf, ghi: Option<fs::File>, doc: Option<fs::File>, lanh: u64, dai: u64, m: HashMap<Vec<u8>, MucKho>, khoa: Vec<u8> }
impl Kho {
    /// Xoa bo nho cua ban cu khong con ai doc. Goi mot lan luc khoi dong, khong goi lai moi lan mo bo nho
    pub fn don_cu() {
        let g = duong_kho();
        for f in fs::read_dir(&g).into_iter().flatten().flatten() { let t = f.file_name(); let t = t.to_string_lossy(); if t.starts_with("congthuc-") && t.ends_with(".kho") && t != TEN_KHO { let _ = fs::remove_file(f.path()); } }
    }
    pub fn mo() -> Self {
        let g = duong_kho();
        let _ = fs::create_dir_all(&g);
        Self::mo_file(g.join(TEN_KHO), crc32fast::hash(&fs::read(file_font()).unwrap_or_default()).to_le_bytes().to_vec())
    }
    fn mo_file(f: PathBuf, khoa: Vec<u8>) -> Self {
        let doc = fs::File::open(&f).ok(); let dai = fs::metadata(&f).map_or(0, |m| m.len()); let mut m = HashMap::new(); let mut lanh = 0u64;
        if dai <= KHO_DAY as u64 {
            if let Some(mut r) = doc.as_ref().and_then(|x| x.try_clone().ok()) {
                loop {
                    let mut hdr = [0u8; 12]; if r.read_exact(&mut hdr).is_err() { break; }
                    let (a, n, crc) = (u32_(&hdr, 0) as u32, u32_(&hdr, 4) as u32, u32_(&hdr, 8) as u32);
                    let du = r.stream_position().unwrap_or(0);
                    let Some(sau) = du.checked_add(a as u64).and_then(|x| x.checked_add(n as u64)) else { break };
                    if a == 0 || sau > dai { break; }
                    let mut key = vec![0u8; a as usize]; if r.read_exact(&mut key).is_err() { break; }
                    if r.seek(SeekFrom::Current(n as i64)).is_err() { break; }
                    let nen = du + a as u64;
                    m.insert(key, MucKho { nen, n, crc, anh: OnceCell::new() });
                    lanh = sau;
                    if r.stream_position().is_err() { break; }
                }
            }
        }
        Kho { f, ghi: None, doc, lanh, dai, m, khoa }
    }
    fn ten(&self, e: &[u8]) -> Vec<u8> { [&self.khoa[..], e].concat() }
    pub fn lay(&self, e: &[u8]) -> Option<&Anh> {
        let key = self.ten(e); let k = self.m.get(&key)?;
        k.anh.get_or_init(|| {
            use std::os::windows::fs::FileExt;
            let f = self.doc.as_ref()?; let mut comp = vec![0u8; k.n as usize]; let mut p = 0;
            while p < comp.len() { let r = f.seek_read(&mut comp[p..], k.nen + p as u64).ok()?; if r == 0 { return None; } p += r; }
            let mut h = crc32fast::Hasher::new(); h.update(&key); h.update(&comp); if h.finalize() != k.crc { return None; }
            mo_nen(&comp)
        }).as_ref()
    }
    /// Mo de ghi noi. Duoi hong chi cat o day (dang giu khoa MathType) va chi khi khong co tien trinh nao vua ghi them
    fn mo_ghi(&self) -> Option<fs::File> {
        if self.lanh < self.dai { if let Ok(f) = fs::OpenOptions::new().write(true).open(&self.f) { if f.metadata().is_ok_and(|x| x.len() == self.dai) { let _ = f.set_len(self.lanh); } } }
        fs::OpenOptions::new().create(true).append(true).open(&self.f).ok()
    }
    pub fn them(&mut self, e: &[u8], a: Anh) {
        let k = self.ten(e); let mut v = vec![];
        for x in a.dims { v.extend(x.to_le_bytes()); }
        v.extend((a.mtef.len() as u32).to_le_bytes()); v.extend(&a.mtef); v.extend(&a.wmf);
        let mut z = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::fast());
        let _ = z.write_all(&v); let z = z.finish().unwrap_or_default();
        let t = [&k[..], &z].concat();
        let mut o = (k.len() as u32).to_le_bytes().to_vec(); o.extend((z.len() as u32).to_le_bytes()); o.extend(crc32fast::hash(&t).to_le_bytes()); o.extend(t);
        if self.ghi.is_none() { self.ghi = self.mo_ghi() }
        if let Some(f) = &mut self.ghi { let _ = f.write_all(&o); }
        self.m.insert(k, MucKho { nen: 0, n: 0, crc: 0, anh: OnceCell::from(Some(a)) });
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Chuong trinh khac treo luc dang giu MathType: cho co han roi bao, khong treo theo
    #[test] fn cho_co_han() {
        let ten = format!("TamDucThu{}", std::process::id()); let (a, b) = (std::sync::mpsc::channel::<()>(), std::sync::mpsc::channel::<()>()); let t = ten.clone();
        let n = std::thread::spawn(move || { let _k = cho_khoa(&t, 0).unwrap(); a.0.send(()).unwrap(); let _ = b.1.recv(); }); a.1.recv().unwrap();
        let (x, y) = std::sync::mpsc::channel(); let t = ten.clone(); std::thread::spawn(move || x.send(cho_khoa(&t, 50).err()).unwrap()); let e = y.recv_timeout(std::time::Duration::from_secs(5)); b.0.send(()).unwrap(); n.join().unwrap();
        assert!(crate::loinoi::ca_file(&e.expect("cho mai khong ve").expect("khong bao loi")).starts_with("MathType đang bận")); assert!(cho_khoa(&ten, 50).is_ok());
    }
    /// MathType khoi dong cham van duoc cho; tu tat hoac cho mai khong len thi noi dung la vi sao
    #[test] fn cho_mathtype_len() {
        let giay = |x: f32| Duration::from_secs_f32(x); let (cham, _) = mo_rieng("ping -n 30 127.0.0.1").unwrap(); let t = Instant::now(); let sau = |x: f32| move || t.elapsed() >= giay(x);
        assert_eq!(cho_len(cham, giay(20.0), sau(1.0)), Len::Duoc); assert_eq!(cho_len(cham, giay(0.3), || false), Len::Lau); unsafe { windows_sys::Win32::System::Threading::TerminateProcess(cham as _, 9); CloseHandle(cham); }
        let (tat, _) = mo_rieng("cmd /c exit 7").unwrap(); assert_eq!(cho_len(tat, giay(20.0), || false), Len::Tat(7)); let t = Instant::now(); assert_eq!(cho_len(tat, giay(20.0), move || t.elapsed() >= giay(0.5)), Len::Duoc); unsafe { CloseHandle(tat); }
        assert!(matches!(mo_rieng("\"C:\\khong\\co.exe\" -mtrpc"), Err(2 | 3)));
    }
    /// Tim duoc cua so nhan lenh theo ten, ke ca khi no la cua so an
    #[test] fn tim_cua_so() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE}; let ten = format!("TamDucCuaSo{}", std::process::id()); assert!(!co_cua_so(&ten)); let n = std::ptr::null_mut();
        unsafe { let h = CreateWindowExW(0, w("STATIC").as_ptr(), w(&ten).as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, n, n, std::ptr::null()); assert!(!h.is_null() && co_cua_so(&ten)); DestroyWindow(h); } assert!(!co_cua_so(&ten));
    }
    fn anh(k: u8) -> Anh { Anh { mtef: vec![k; 30], wmf: vec![k; 90], dims: [k as i32, 2, 3] } }
    fn co(k: &Kho, e: u8) -> bool { k.lay(&[e]).is_some_and(|a| a.mtef == vec![e; 30] && a.wmf == vec![e; 90] && a.dims[0] == e as i32) }
    #[test] fn bo_nho() {
        let f = std::env::temp_dir().join(format!("mtn_thu_{}.kho", std::process::id())); let _ = fs::remove_file(&f); let mo = || Kho::mo_file(f.clone(), vec![1, 2, 3, 4]);
        let mut k = mo(); k.them(&[7], anh(7)); k.them(&[8], anh(8)); assert!(co(&k, 7)); drop(k);
        let k = mo(); assert!(co(&k, 7) && co(&k, 8) && k.lay(&[9]).is_none()); drop(k);
        // tat may giua chung: duoi cut
        let n = fs::metadata(&f).unwrap().len(); fs::OpenOptions::new().write(true).open(&f).unwrap().set_len(n - 5).unwrap();
        let mut k = mo(); assert!(co(&k, 7) && k.lay(&[8]).is_none()); k.them(&[9], anh(9)); drop(k);
        let k = mo(); assert!(co(&k, 7) && co(&k, 9)); drop(k); let _ = fs::remove_file(&f);
    }
    #[test] fn crc_kiem_luc_doc_muc() {
        let f = std::env::temp_dir().join(format!("mtn_crc_{}.kho", std::process::id())); let _ = fs::remove_file(&f);
        let mut k = Kho::mo_file(f.clone(), vec![1, 2, 3, 4]); k.them(&[7], anh(7)); k.them(&[8], anh(8)); drop(k);
        let mut b = fs::read(&f).unwrap(); let vi_tri = 12 + 5; assert!(vi_tri < b.len()); b[vi_tri] ^= 0xff; fs::write(&f, &b).unwrap();
        let k = Kho::mo_file(f.clone(), vec![1, 2, 3, 4]);
        assert!(k.lay(&[7]).is_none(), "CRC hỏng phải trả None"); assert!(co(&k, 8), "mục sau vẫn đọc được");
        let _ = fs::remove_file(&f);
    }
}
