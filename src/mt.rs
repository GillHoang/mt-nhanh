//! Goi MT6.dll cua MathType de ap font Euclid 12 va ve anh. MathType giu kich thuoc trong vung nho chung ca may nen phai ve tuan tu.
use std::{cell::OnceCell, collections::HashMap, ffi::{c_char, c_void, CString}, fs, io::{Read, Write}, path::{Path, PathBuf}};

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
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub const PHAN_DAU: &[u8] = include_bytes!("../khuon/phandau.bin");
const DUOI: usize = 28;
/// Vi tri byte kieu (trong dong / rieng dong), ngay sau ten "DSMT7\0": byte duy nhat trong phan dau duoc phep khac
pub const KIEU: usize = 11;
const QUA_PHIEN: &str = "MathType báo quá nhiều phiên đang mở. Hãy lưu bài, đóng hết Word và MathType rồi chạy lại.";

#[derive(Clone)]
pub struct Anh { pub mtef: Vec<u8>, pub wmf: Vec<u8>, pub dims: [i32; 3] }

type FEqn = unsafe extern "system" fn(i16, i16, *const u8, i32, i16, i16, *mut u8, i32, *const c_char, *mut Dims) -> i32;
pub struct May { h: *mut c_void, khoa: *mut c_void, eqn: FEqn, dim: unsafe extern "system" fn(i16) -> i32, tam: PathBuf, noi: bool }

fn u16_(b: &[u8], i: usize) -> usize { b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize) }
fn u32_(b: &[u8], i: usize) -> usize { b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize) }
fn i16_(b: &[u8], i: usize) -> i32 { u16_(b, i) as u16 as i16 as i32 }

pub fn thu_muc() -> PathBuf { std::env::var_os("MATHTYPE_DIR").map_or(PathBuf::from(r"C:\Program Files (x86)\MathType"), PathBuf::from) }
pub fn file_font() -> PathBuf { thu_muc().join("Preferences").join("Euclid 12.eqp") }

/// Ten ngan 8.3, neu o dia co
fn ten_ngan(p: &Path) -> Option<PathBuf> { let mut b = [0u16; 600]; let n = unsafe { GetShortPathNameW(w(&p.to_string_lossy()).as_ptr(), b.as_mut_ptr(), 600) } as usize; (n > 0 && n < 600).then(|| PathBuf::from(String::from_utf16_lossy(&b[..n]))) }
/// MT6.dll chi hieu duong dan khong dau. Ten nguoi dung Windows co dau (C:\Users\Hải Anh) thi tim cho khac de ghi anh tam
fn cho_tam() -> Result<PathBuf, String> {
    let bien = |k: &str| std::env::var_os(k).map(PathBuf::from); let t = std::env::temp_dir();
    let ds = [Some(t.clone()), ten_ngan(&t), bien("PUBLIC"), bien("ProgramData")];
    ds.into_iter().flatten().filter(|p| p.to_string_lossy().is_ascii()).map(|p| p.join(format!("mtnhanh_{}.wmf", std::process::id()))).find(|f| fs::write(f, b"").is_ok()).ok_or("không có chỗ ghi ảnh tạm cho MathType".into())
}

/// Cong thuc da dung Euclid 12 san
pub fn chuan(m: &[u8]) -> bool { m.len() > PHAN_DAU.len() && m[..KIEU] == PHAN_DAU[..KIEU] && m[KIEU + 1..PHAN_DAU.len()] == PHAN_DAU[KIEU + 1..] }

/// MathType chay ngam ma chuong trinh mo ra no da tat (vi du TDE Tools bi tat ngang luc dang ve)
fn bo_roi() -> Vec<u32> {
    use windows_sys::Win32::{Foundation::{CloseHandle as Dong, FILETIME, HWND, INVALID_HANDLE_VALUE, LPARAM}, System::{Diagnostics::ToolHelp::*, Threading::*}, UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible}};
    unsafe extern "system" fn hien(h: HWND, v: LPARAM) -> i32 { if IsWindowVisible(h) != 0 { let mut p = 0; GetWindowThreadProcessId(h, &mut p); (*(v as *mut Vec<u32>)).push(p) } 1 }
    unsafe fn sinh(p: u32) -> Option<u64> { let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p); if h.is_null() { return None; } let mut t: [FILETIME; 4] = std::mem::zeroed(); let [a, b, c, d] = &mut t; let ok = GetProcessTimes(h, a, b, c, d) != 0; let song = WaitForSingleObject(h, 0) != 0; Dong(h); (ok && song).then(|| (t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64) }
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if s == INVALID_HANDLE_VALUE { return vec![]; } let mut e: PROCESSENTRY32W = std::mem::zeroed(); e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32; let (mut ds, mut song) = (vec![], std::collections::HashSet::new()); let mut co = Process32FirstW(s, &mut e);
        while co != 0 { song.insert(e.th32ProcessID); let t = String::from_utf16_lossy(&e.szExeFile); if t.split('\0').next().unwrap_or("").eq_ignore_ascii_case("MathType.exe") { ds.push((e.th32ProcessID, e.th32ParentProcessID)) } co = Process32NextW(s, &mut e); } Dong(s);
        if ds.is_empty() { return vec![]; } let mut thay: Vec<u32> = vec![]; EnumWindows(Some(hien), &mut thay as *mut _ as LPARAM);
        // so cua chuong trinh me co the da cap cho chuong trinh khac mo sau
        ds.into_iter().filter(|&(p, me)| !thay.contains(&p) && sinh(p).is_some_and(|t| !song.contains(&me) || sinh(me).is_some_and(|m| m > t))).map(|x| x.0).collect()
    }
}
/// MathType bo roi ma ket thi moi lan ve deu treo 10 giay roi sap trong MT6.dll: cho tien trinh con noi thu, hong moi tat no
fn go_ket() {
    let v = bo_roi(); if v.is_empty() { return; } let Ok(exe) = std::env::current_exe() else { return };
    use std::os::windows::process::CommandExt; let Ok(mut c) = std::process::Command::new(exe).arg("--thu-mt").creation_flags(0x0800_0000).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() else { return };
    let t = std::time::Instant::now(); while t.elapsed().as_secs() < 4 { match c.try_wait() { Ok(Some(m)) if m.success() => return, Ok(None) => std::thread::sleep(std::time::Duration::from_millis(30)), _ => break } } let _ = c.kill(); let _ = c.wait();
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE};
    for p in bo_roi().into_iter().filter(|p| v.contains(p)) { unsafe { let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, p) as *mut c_void; if !h.is_null() { TerminateProcess(h as _, 1); WaitForSingleObject(h, 3000); CloseHandle(h); } } }
}

impl May {
    pub fn mo() -> Result<Self, String> { Self::mo_(false) }
    /// Tien trinh con: chi noi thu, me dang giu khoa nen khong cho khoa
    pub fn thu() -> bool { Self::mo_(true).is_ok() }
    fn mo_(thu: bool) -> Result<Self, String> {
        unsafe {
            let khoa = CreateMutexW(std::ptr::null_mut(), 0, w(if thu { "TamDucMathTypeThu" } else { "TamDucMathType" }).as_ptr());
            if WaitForSingleObject(khoa, 1500) == 0x102 { println!("  Đang chờ lệnh khác dùng MathType xong..."); WaitForSingleObject(khoa, u32::MAX); }
            let mut m = May { h: std::ptr::null_mut(), khoa, eqn: std::mem::transmute::<usize, FEqn>(1), dim: std::mem::transmute::<usize, _>(1), tam: PathBuf::new(), noi: false };
            let dll = thu_muc().join("System").join("64").join("MT6.dll");
            if !dll.exists() || !file_font().exists() { return Err(format!("Không thấy MathType 7 ở {}. Nếu cài chỗ khác, đặt biến MATHTYPE_DIR.", thu_muc().display())); }
            m.tam = cho_tam()?;
            AddDllDirectory(w(&thu_muc().join("System").to_string_lossy()).as_ptr());
            m.h = LoadLibraryExW(w(&dll.to_string_lossy()).as_ptr(), std::ptr::null_mut(), 0x1100);
            if m.h.is_null() { return Err("Không nạp được MT6.dll".into()); }
            m.eqn = std::mem::transmute::<*mut c_void, FEqn>(m.ham("MTXFormEqn")?);
            m.dim = std::mem::transmute::<*mut c_void, _>(m.ham("MTGetLastDimension")?);
            let noi: unsafe extern "system" fn(i16, i16) -> i32 = std::mem::transmute(m.ham("MTAPIConnect")?);
            if !thu { go_ket() }
            let r = noi(0, 30);
            if r != 0 { return Err(format!("Không kết nối được MathType (mã {r})")); }
            m.noi = true;
            let doc: unsafe extern "system" fn(*const c_char, *mut u8, i16) -> i32 = std::mem::transmute(m.ham("MTGetPrefsFromFile")?);
            let f = file_font(); let f = if f.to_string_lossy().is_ascii() { f } else { ten_ngan(&f).unwrap_or(f) }; let f = CString::new(f.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
            let n = doc(f.as_ptr(), std::ptr::null_mut(), 0);
            if n == -12 { return Err(QUA_PHIEN.into()); }
            if n < 0 { return Err(format!("MathType không đọc được bộ font Euclid 12 (mã {n})")); }
            let mut b = vec![0u8; n as usize + 10];
            doc(f.as_ptr(), b.as_mut_ptr(), n as i16 + 10);
            let xoa: unsafe extern "system" fn() -> i32 = std::mem::transmute(m.ham("MTXFormReset")?);
            let dat: unsafe extern "system" fn(i16, *const u8) -> i32 = std::mem::transmute(m.ham("MTXFormSetPrefs")?);
            if xoa() != 0 || dat(3, b.as_ptr()) != 0 { return Err("MathType không nhận bộ font Euclid 12".into()); }
            Ok(m)
        }
    }
    unsafe fn ham(&self, t: &str) -> Result<*mut c_void, String> {
        let p = GetProcAddress(self.h, CString::new(t).unwrap().as_ptr());
        if p.is_null() { Err(format!("MT6.dll thiếu hàm {t}")) } else { Ok(p) }
    }
    pub fn ve(&self, e: &[u8]) -> Result<Anh, String> {
        let f = CString::new(self.tam.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        for _ in 0..6 {
            let _ = fs::remove_file(&self.tam);
            let mut d = Dims::default();
            let r = unsafe { (self.eqn)(-3, 4, e.as_ptr(), e.len() as i32, -4, 6, std::ptr::null_mut(), 0, f.as_ptr(), &mut d) };
            if r == -12 { return Err(QUA_PHIEN.into()); }
            if r < 0 { return Err(format!("MathType từ chối công thức (mã {r})")); }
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
            ReleaseMutex(self.khoa); CloseHandle(self.khoa);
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

/// Mot muc trong bo nho: chi giai nen khi co nguoi hoi toi
struct MucKho { nen: std::ops::Range<usize>, anh: OnceCell<Option<Anh>> }
fn mo_nen(b: &[u8]) -> Option<Anh> {
    let mut v = vec![]; flate2::read::DeflateDecoder::new(b).read_to_end(&mut v).ok()?; if v.len() <= 16 { return None; }
    let j = u32_(&v, 12); let mtef = v.get(16..16 + j)?.to_vec();
    Some(Anh { dims: [u32_(&v, 0) as i32, u32_(&v, 4) as i32, u32_(&v, 8) as i32], mtef, wmf: v[16 + j..].to_vec() })
}
const TEN_KHO: &str = "congthuc-5.kho";
/// Bo nho lon hon chung nay thi lam lai tu dau
const KHO_DAY: usize = 80 << 20;
/// Bo nho cong thuc tren dia: ghi noi duoi, moi muc co ma kiem tra nen tat may giua chung khong hong
pub struct Kho { f: PathBuf, ghi: Option<fs::File>, b: Vec<u8>, lanh: usize, m: HashMap<Vec<u8>, MucKho>, khoa: Vec<u8> }
impl Kho {
    pub fn mo() -> Self {
        let g = std::env::var_os("LOCALAPPDATA").map_or(std::env::temp_dir(), PathBuf::from).join("MTNhanh");
        let _ = fs::create_dir_all(&g);
        // bo nho cua ban cu khong con ai doc
        for f in fs::read_dir(&g).into_iter().flatten().flatten() { let t = f.file_name(); let t = t.to_string_lossy(); if t.starts_with("congthuc-") && t.ends_with(".kho") && t != TEN_KHO { let _ = fs::remove_file(f.path()); } }
        Self::mo_file(g.join(TEN_KHO), crc32fast::hash(&fs::read(file_font()).unwrap_or_default()).to_le_bytes().to_vec())
    }
    fn mo_file(f: PathBuf, khoa: Vec<u8>) -> Self {
        let b = fs::read(&f).unwrap_or_default(); let mut m = HashMap::new(); let mut p = 0;
        if b.len() <= KHO_DAY {
            while p + 12 <= b.len() {
                let (a, n) = (u32_(&b, p), u32_(&b, p + 4)); let d = p + 12;
                if d + a + n > b.len() || crc32fast::hash(&b[d..d + a + n]) as usize != u32_(&b, p + 8) { break; }
                m.insert(b[d..d + a].to_vec(), MucKho { nen: d + a..d + a + n, anh: OnceCell::new() });
                p = d + a + n;
            }
        }
        Kho { f, ghi: None, b, lanh: p, m, khoa }
    }
    fn ten(&self, e: &[u8]) -> Vec<u8> { [&self.khoa[..], e].concat() }
    pub fn lay(&self, e: &[u8]) -> Option<&Anh> { let k = self.m.get(&self.ten(e))?; k.anh.get_or_init(|| mo_nen(&self.b[k.nen.clone()])).as_ref() }
    /// Mo de ghi noi. Duoi hong chi cat o day (dang giu khoa MathType) va chi khi khong co tien trinh nao vua ghi them
    fn mo_ghi(&self) -> Option<fs::File> {
        if self.lanh < self.b.len() { if let Ok(f) = fs::OpenOptions::new().write(true).open(&self.f) { if f.metadata().is_ok_and(|x| x.len() == self.b.len() as u64) { let _ = f.set_len(self.lanh as u64); } } }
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
        self.m.insert(k, MucKho { nen: 0..0, anh: OnceCell::from(Some(a)) });
    }
}

#[cfg(test)]
mod thu {
    use super::*;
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
}
