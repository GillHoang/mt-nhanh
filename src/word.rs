//! Xuat PDF bang mot Word rieng, chay an: khong dung toi cua so Word nguoi dung dang mo. Goi Word qua IDispatch, thang bang ham ao.
use crate::{loi::{Loi, Ma}, nhatky, taicho::{self, w}};
use std::{ffi::c_void, fs, path::{Path, PathBuf}, ptr::{null, null_mut}, time::Duration};
use windows_sys::{core::GUID, Win32::{Foundation::{SysAllocString, SysFreeString, SysStringLen}, System::Com::*}};

/// VARIANT ban 64 bit
#[repr(C)] struct Bien { vt: u16, trong: [u16; 3], v: u64, v2: u64 }
#[repr(C)] struct ThamSo { v: *mut Bien, ten: *mut i32, n: u32, n_ten: u32 }
#[repr(C)] struct NgoaiLe { ma: u16, trong: u16, nguon: *const u16, chu: *const u16, giup: *const u16, giup_so: u32, a: *mut c_void, b: *mut c_void, scode: i32 }
#[link(name = "oleaut32")] extern "system" { fn VariantClear(v: *mut Bien) -> i32; }
const TRONG: Bien = Bien { vt: 0, trong: [0; 3], v: 0, v2: 0 };
impl Drop for Bien { fn drop(&mut self) { unsafe { VariantClear(self); } } }
fn so(n: i32) -> Bien { Bien { vt: 3, v: n as u32 as u64, ..TRONG } }
fn dung(b: bool) -> Bien { Bien { vt: 11, v: if b { 0xffff } else { 0 }, ..TRONG } }
fn chu(s: &str) -> Bien { Bien { vt: 8, v: unsafe { SysAllocString(w(s).as_ptr()) } as u64, ..TRONG } }

/// Mot doi tuong cua Word; tu nha khi bo
struct Dt(*mut c_void);
impl Drop for Dt { fn drop(&mut self) { unsafe { std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void) -> u32>(self.ham(2))(self.0); } } }
impl Dt {
    unsafe fn ham(&self, i: usize) -> *mut c_void { *(*(self.0 as *mut *mut *mut c_void)).add(i) }
    /// kieu: 1 goi ham, 2 doc, 4 dat. Word dang ban thi cho roi goi lai
    fn goi(&self, ten: &str, kieu: u16, mut v: Vec<Bien>) -> Result<Bien, String> {
        type Ten = unsafe extern "system" fn(*mut c_void, *const GUID, *const *const u16, u32, u32, *mut i32) -> i32; type Goi = unsafe extern "system" fn(*mut c_void, i32, *const GUID, u32, u16, *mut ThamSo, *mut Bien, *mut NgoaiLe, *mut u32) -> i32;
        const KHONG: GUID = GUID::from_u128(0); let (t, mut id, mut dat) = (w(ten), 0, -3i32); v.reverse(); let mut lan = 0;
        loop {
            let mut ra = TRONG; let mut e: NgoaiLe = unsafe { std::mem::zeroed() };
            let r = unsafe {
                let r = std::mem::transmute::<*mut c_void, Ten>(self.ham(5))(self.0, &KHONG, &t.as_ptr(), 1, 0x409, &mut id);
                if r < 0 { r } else { let mut p = ThamSo { v: v.as_mut_ptr(), ten: if kieu == 4 { &mut dat } else { null_mut() }, n: v.len() as u32, n_ten: (kieu == 4) as u32 }; std::mem::transmute::<*mut c_void, Goi>(self.ham(6))(self.0, id, &KHONG, 0x409, kieu, &mut p, if kieu == 4 { null_mut() } else { &mut ra }, &mut e, null_mut()) }
            };
            let s = if e.chu.is_null() { String::new() } else { unsafe { String::from_utf16_lossy(std::slice::from_raw_parts(e.chu, SysStringLen(e.chu) as usize)) } }; for x in [e.nguon, e.chu, e.giup] { unsafe { SysFreeString(x) } }
            if r >= 0 { return Ok(ra); }
            if matches!(r as u32, 0x8001_0001 | 0x8001_010a) && lan < 50 { lan += 1; std::thread::sleep(Duration::from_millis(200)); continue; }
            return Err(if s.is_empty() { format!("{ten}: mã {r:#x}") } else { format!("{ten}: {}", s.trim()) });
        }
    }
    fn lay(&self, ten: &str, kieu: u16, v: Vec<Bien>) -> Result<Dt, String> { let mut b = self.goi(ten, kieu, v)?; if b.vt != 9 || b.v == 0 { return Err(format!("{ten}: Word không trả lời đúng")); } b.vt = 0; Ok(Dt(b.v as *mut c_void)) }
}
/// Word rieng; bo di thi Word tat theo
struct Word(Dt);
impl Drop for Word { fn drop(&mut self) { let _ = self.0.goi("Quit", 1, vec![so(0)]); } }
impl Word {
    fn mo() -> Result<Word, Loi> {
        const IDISPATCH: GUID = GUID::from_u128(0x00020400_0000_0000_c000_000000000046);
        unsafe {
            CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32); let mut id = GUID::from_u128(0); if CLSIDFromProgID(w("Word.Application").as_ptr(), &mut id) < 0 { return Err("máy này chưa cài Word nên không xuất được PDF".into()); }
            let mut p = null_mut(); let r = CoCreateInstance(&id, null_mut(), CLSCTX_LOCAL_SERVER, &IDISPATCH, &mut p); if r < 0 || p.is_null() { return Err(format!("không mở được Word để xuất PDF (mã {r:#x})").into()); }
            let a = Word(Dt(p)); for (t, v) in [("Visible", dung(false)), ("DisplayAlerts", so(0)), ("AutomationSecurity", so(3))] { a.0.goi(t, 4, vec![v])?; } Ok(a)
        }
    }
    /// So trang cua ban PDF
    fn xuat(&self, f: &Path, pdf: &Path) -> Result<usize, String> {
        let d = self.0.lay("Documents", 2, vec![])?.lay("Open", 1, vec![chu(&f.to_string_lossy()), dung(false), dung(true), dung(false)])?;
        // khong tinh lai trang truoc thi Word in sai so cau: cau dau trang moi quay ve "Câu 1."
        let r = (|| { d.goi("Repaginate", 1, vec![])?; let n = d.goi("ComputeStatistics", 1, vec![so(2)])?; d.goi("ExportAsFixedFormat", 1, vec![chu(&pdf.to_string_lossy()), so(17)])?; Ok(n.v as u32 as usize) })(); let _ = d.goi("Close", 1, vec![so(0)]); r
    }
}

/// Doi ten ban PDF cu cung ten thanh "<ten> (cũ).pdf" (them so neu trung): khong bao gio ghi de hay xoa mat ban cu
fn cat_ban_cu(pdf: &Path) -> Result<(), Loi> {
    let stem = pdf.file_stem().unwrap_or_default().to_string_lossy(); let dir = pdf.parent().unwrap_or(Path::new("."));
    let mut i = 0; let mut dich = dir.join(format!("{stem} (cũ).pdf"));
    while dich.exists() { i += 1; dich = dir.join(format!("{stem} (cũ {i}).pdf")); }
    fs::rename(pdf, &dich).map_err(|e| format!("không cất được bản PDF cũ {}: {e}", pdf.display()).into())
}
/// Dat ban PDF moi vao cho. Ban cu cung ten co the la file goc nguoi dung tai ve: doi ten giu lai chu khong ghi de
fn dat(tam: &Path, pdf: &Path, bo: impl Fn(&Path) -> Result<(), Loi>) -> Result<(), Loi> {
    let b = fs::read(tam).map_err(|e| format!("Word không ghi ra PDF: {e}"))?; if pdf.exists() { taicho::doc_rieng(pdf)?; bo(pdf)?; }
    taicho::ghi_chac(pdf, &b).map_err(|e| format!("không ghi được {}: {e}", pdf.display()).into())
}
/// Xuat tung file .docx ra file .pdf di kem, chung mot Word. Ket qua xep theo thu tu cua ds
pub fn xuat(ds: &[(PathBuf, PathBuf)]) -> Vec<Result<usize, Loi>> {
    let word = match Word::mo() { Ok(x) => x, Err(e) => return ds.iter().map(|_| Err(e.clone())).collect() };
    ds.iter().enumerate().map(|(i, (f, pdf))| {
        // chep sang cho tam: file dang mo trong Word khac, duong dan dai hay file tai tu mang ve deu xuat duoc
        let tam = std::env::temp_dir().join(format!("tde_pdf_{}_{i}.docx", std::process::id())); let ra = tam.with_extension("pdf"); let _don = (crate::Don(Some(tam.clone())), crate::Don(Some(ra.clone())));
        fs::read(f).and_then(|b| fs::write(&tam, b)).map_err(|e| Loi::moi(Ma::KhongMo, format!("không đọc được file: {e}")))?;
        let n = word.xuat(&tam, &ra).map_err(|e| { nhatky::ghi(&format!("xuất PDF: {e}")); Loi::from(format!("Word không xuất được PDF ({e})")) })?; dat(&ra, pdf, cat_ban_cu)?; Ok(n)
    }).collect()
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn ban_pdf_cu_khong_mat() {
        let g = std::env::temp_dir().join(format!("mtn_pdf_{}", std::process::id())); let _ = fs::remove_dir_all(&g); fs::create_dir_all(&g).unwrap(); let (t, p, cu) = (g.join("t.pdf"), g.join("Đề.pdf"), g.join("Đề (cũ).pdf")); fs::write(&t, b"moi").unwrap();
        dat(&t, &p, |_| panic!("chua co ban cu")).unwrap(); fs::write(&p, b"cua nguoi dung").unwrap(); dat(&t, &p, cat_ban_cu).unwrap(); assert_eq!((fs::read(&p).unwrap(), fs::read(&cu).unwrap()), (b"moi".to_vec(), b"cua nguoi dung".to_vec()));
        // lan nua khong de len ban cu truoc
        fs::write(&p, b"cua nguoi dung 2").unwrap(); dat(&t, &p, cat_ban_cu).unwrap(); assert_eq!(fs::read(g.join("Đề (cũ 1).pdf")).unwrap(), b"cua nguoi dung 2");
        // PDF dang mo: bao dung ma, khong dong toi ban cu
        { use std::os::windows::fs::OpenOptionsExt; let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap(); assert_eq!(dat(&t, &p, cat_ban_cu).unwrap_err().ma, Ma::DangMo); }
        assert!(dat(&g.join("khong-co"), &p, cat_ban_cu).is_err()); fs::remove_dir_all(&g).unwrap();
    }
}
