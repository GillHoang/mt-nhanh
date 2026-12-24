//! Go chu Viet thang vao cua so MathType (Insert Inline...). Cua so do chi nhan bang ma Tay Au: ô con qua duoc, ư thanh u, ế thanh ?.
//! Chay ngam cung Word (nut.bas goi --go-viet). Chi khi cua so MathType dang o truoc: chan chu Viet Unikey gui toi, dan vao MathType dung chu do bang font rieng
//! nhu khi doi $...$. Dan qua clipboard, nen cat clipboard cua nguoi dung truoc va tra lai khi roi MathType.
use crate::{mtef, taicho::w, viet};
use std::{ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst}, Mutex}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::{CopyEnhMetaFileW, DeleteEnhMetaFile}, System::{DataExchange::*, Diagnostics::ToolHelp::*, LibraryLoader::GetModuleHandleW, Memory::*, Threading::*}, UI::{Accessibility::SetWinEventHook, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

const LOP: &str = "TDEGoViet"; const LOP_MT: &str = "EQNWINCLASS";
const M_DAT: u32 = WM_APP + 1; const M_MOC: u32 = WM_APP + 2;
/// Dau rieng cua phim do chinh day gui ra
const DAU: usize = 0x5444_4556;
const CF_EMF: u32 = 14;

static CUA: AtomicIsize = AtomicIsize::new(0);              // cua so an giu clipboard
static LUONG: AtomicU32 = AtomicU32::new(0);                // luong moc phim
static DA_LAY: AtomicIsize = AtomicIsize::new(0);           // su kien: MathType da lay chu
static CHU: AtomicU32 = AtomicU32::new(0);
static DANG_MT: AtomicBool = AtomicBool::new(false);
static DA_THAY: AtomicBool = AtomicBool::new(false);        // clipboard dang la cua minh
/// Clipboard cua nguoi dung: (dinh dang, du lieu)
static LUU: Mutex<Vec<(u32, Giu)>> = Mutex::new(vec![]);
enum Giu { Khoi(Vec<u8>), Emf(isize) }
impl Drop for Giu { fn drop(&mut self) { if let Giu::Emf(h) = self { unsafe { DeleteEnhMetaFile(*h as _); } } } }

unsafe fn dd(t: &str) -> u32 { RegisterClipboardFormatW(w(t).as_ptr()) }
unsafe fn la_mt(h: HWND) -> bool { let mut b = [0u16; 40]; let n = GetClassNameW(h, b.as_mut_ptr(), 40); String::from_utf16_lossy(&b[..n.max(0) as usize]) == LOP_MT }
unsafe fn mo_kep(h: HWND) -> bool { for _ in 0..10 { if OpenClipboard(h) != 0 { return true; } Sleep(5) } false }
unsafe fn khoi(b: &[u8]) -> HANDLE { let g = GlobalAlloc(GMEM_MOVEABLE, b.len().max(1)); if g.is_null() { return g; } let p = GlobalLock(g) as *mut u8; if p.is_null() { return null_mut(); } std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len()); GlobalUnlock(g); g }

/// Dinh dang chi song cung chuong trinh da chep, hoac khong phai mot khoi nho: khong cat lai duoc
fn bo_qua(f: u32, ten: &str) -> bool { matches!(f, 2 | 3 | 9 | 0x80..=0x8e | 0x200..=0x3ff) || ["DataObject", "Ole Private Data", "Embed Source", "Embedded Object", "Link Source", "Link Source Descriptor", "Object Descriptor", "ObjectLink", "OwnerLink", "Hyperlink"].contains(&ten) }
unsafe fn cat(h: HWND) {
    if !mo_kep(h) { return; }
    let (mut o, mut tong, mut f) = (vec![], 0, EnumClipboardFormats(0));
    while f != 0 {
        let mut b = [0u16; 100]; let n = GetClipboardFormatNameW(f, b.as_mut_ptr(), 100); let ten = String::from_utf16_lossy(&b[..n.max(0) as usize]);
        if !bo_qua(f, &ten) {
            let g = GetClipboardData(f);
            if f == CF_EMF { let e = if g.is_null() { null_mut() } else { CopyEnhMetaFileW(g as _, null()) }; if !e.is_null() { o.push((f, Giu::Emf(e as isize))) } }
            else if !g.is_null() { let n = GlobalSize(g); tong += n; if tong > 200 << 20 { break; } let p = GlobalLock(g) as *const u8; if !p.is_null() { o.push((f, Giu::Khoi(std::slice::from_raw_parts(p, n).to_vec()))); GlobalUnlock(g); } }
        }
        f = EnumClipboardFormats(f);
    }
    CloseClipboard(); *LUU.lock().unwrap() = o;
}
unsafe fn tra(h: HWND) {
    if !DA_THAY.swap(false, SeqCst) || GetClipboardOwner() != h || !mo_kep(h) { return; }
    EmptyClipboard();
    for (f, g) in LUU.lock().unwrap().iter() { match g { Giu::Khoi(b) => { let k = khoi(b); if !k.is_null() && SetClipboardData(*f, k).is_null() { GlobalFree(k); } } Giu::Emf(e) => { let k = CopyEnhMetaFileW(*e as _, null()); if !k.is_null() { SetClipboardData(*f, k as _); } } } }
    khong_nho(); CloseClipboard();
}
/// Khong de Win+V ghi lai nhung lan dan nay
unsafe fn khong_nho() { let k = khoi(&[0; 4]); if !k.is_null() && SetClipboardData(dd("ExcludeClipboardContentFromMonitorProcessing"), k).is_null() { GlobalFree(k); } }

/// Chu nay phai dan thay cho go
fn can_dan(c: u32) -> Option<char> { char::from_u32(c).filter(|&c| viet::co_viet(c.encode_utf8(&mut [0; 4]))) }
fn cong_thuc(c: char) -> Option<Vec<u8>> { mtef::tu_tex(&format!("\\text{{{c}}}")).ok() }

unsafe fn doi_cua_so(h: HWND) {
    let (cua, mt) = (CUA.load(SeqCst) as HWND, la_mt(h)); if DANG_MT.swap(mt, SeqCst) == mt { return; }
    PostThreadMessageW(LUONG.load(SeqCst), M_MOC, mt as usize, 0); if mt { cat(cua) } else { tra(cua) }
}
unsafe extern "system" fn truoc_mat(_: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) { doi_cua_so(h) }

fn con_word() -> bool {
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if s == INVALID_HANDLE_VALUE { return true; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed(); e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32; let (mut co, mut thay) = (Process32FirstW(s, &mut e), false);
        while co != 0 && !thay { thay = String::from_utf16_lossy(&e.szExeFile).split('\0').next().unwrap_or("").eq_ignore_ascii_case("winword.exe"); co = Process32NextW(s, &mut e); }
        CloseHandle(s); thay
    }
}

unsafe extern "system" fn xu_ly(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        M_DAT => {
            if GetClipboardOwner() != h && !DA_THAY.load(SeqCst) && LUU.lock().unwrap().is_empty() { cat(h) }
            CHU.store(a as u32, SeqCst); if !mo_kep(h) { return 0; }
            EmptyClipboard(); SetClipboardData(dd("MathType EF"), null_mut()); khong_nho(); CloseClipboard(); DA_THAY.store(true, SeqCst); 1
        }
        // MathType doc toi day moi dua chu: biet chac no da xu ly het phim lui dung truoc
        WM_RENDERFORMAT => { if let Some(d) = can_dan(CHU.load(SeqCst)).and_then(cong_thuc) { SetClipboardData(a as u32, khoi(&d)); } SetEvent(DA_LAY.load(SeqCst) as HANDLE); 0 }
        // nguoi dung chep thu khac trong MathType: do moi la thu can giu
        WM_CLIPBOARDUPDATE => { if GetClipboardOwner() != h { DA_THAY.store(false, SeqCst); if DANG_MT.load(SeqCst) { cat(h) } } 0 }
        WM_TIMER => { if !con_word() { DestroyWindow(h); } 0 }
        WM_DESTROY => { tra(h); PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, a, b),
    }
}

unsafe fn phim(v: u16, len: bool) -> INPUT { let mut i: INPUT = std::mem::zeroed(); i.r#type = INPUT_KEYBOARD; i.Anonymous.ki = KEYBDINPUT { wVk: v, wScan: MapVirtualKeyW(v as u32, MAPVK_VK_TO_VSC) as u16, dwFlags: if len { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: DAU }; i }
/// Dan mot chu, cho MathType lay xong moi ve. Dang trong moc phim nen phim go tiep phai doi, thu tu khong the dao
unsafe fn dan(c: char) -> bool {
    let (h, e) = (CUA.load(SeqCst) as HWND, DA_LAY.load(SeqCst) as HANDLE); let mut r = 0usize; ResetEvent(e);
    if SendMessageTimeoutW(h, M_DAT, c as usize, 0, SMTO_ABORTIFHUNG, 150, &mut r) == 0 || r == 0 { return false; }
    // dang giu Shift de go chu hoa: nha ra, khong thi thanh Ctrl+Shift+V
    let giu: Vec<u16> = [VK_LSHIFT, VK_RSHIFT].into_iter().filter(|&v| GetAsyncKeyState(v as i32) < 0).collect();
    let mut v: Vec<INPUT> = giu.iter().map(|&x| phim(x, true)).collect(); v.extend([phim(VK_CONTROL, false), phim(b'V' as u16, false), phim(b'V' as u16, true), phim(VK_CONTROL, true)]); v.extend(giu.iter().map(|&x| phim(x, false)));
    SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    if WaitForSingleObject(e, 200) == WAIT_OBJECT_0 { for _ in 0..30 { if GetOpenClipboardWindow().is_null() { break; } Sleep(1) } }
    true
}
unsafe extern "system" fn moc(n: i32, a: WPARAM, b: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = &*(b as *const KBDLLHOOKSTRUCT);
        if k.vkCode == VK_PACKET as u32 && k.dwExtraInfo != DAU && la_mt(GetForegroundWindow()) { if let Some(c) = can_dan(k.scanCode) {
            let xuong = a as u32 == WM_KEYDOWN || a as u32 == WM_SYSKEYDOWN; if !xuong || dan(c) { return 1; }
        } }
    }
    CallNextHookEx(null_mut(), n, a, b)
}
unsafe fn luong_moc() {
    let mut m: MSG = std::mem::zeroed(); PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE); LUONG.store(GetCurrentThreadId(), SeqCst); let mut k: HHOOK = null_mut();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { if m.message == M_MOC { if !k.is_null() { UnhookWindowsHookEx(k); k = null_mut() } if m.wParam != 0 { k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(moc), GetModuleHandleW(null()), 0) } } }
}

pub fn chay() -> i32 {
    unsafe {
        if !viet::co_font() { return 1; }
        CreateMutexW(null(), 0, w("TDEGoVietMot").as_ptr()); if GetLastError() == ERROR_ALREADY_EXISTS { return 0; }
        let _ = cong_thuc('ư');       // nap san, lan go dau khoi cham
        DA_LAY.store(CreateEventW(null(), 0, 0, null()) as isize, SeqCst);
        let ten = w(LOP); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_ly); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); RegisterClassW(&c);
        let h = CreateWindowExW(0, ten.as_ptr(), ten.as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), hi, null()); if h.is_null() { return 2; } CUA.store(h as isize, SeqCst);
        std::thread::spawn(|| luong_moc()); while LUONG.load(SeqCst) == 0 { Sleep(1) }
        AddClipboardFormatListener(h); SetTimer(h, 1, 20_000, None);
        if SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, null_mut(), Some(truoc_mat), 0, 0, WINEVENT_OUTOFCONTEXT).is_null() { return 2; } doi_cua_so(GetForegroundWindow());
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
    }
    0
}
/// Tat ban dang chay ngam de thay hoac go file exe
pub fn tat() {
    unsafe {
        let h = FindWindowExW(HWND_MESSAGE, null_mut(), w(LOP).as_ptr(), null()); if h.is_null() { return; }
        let mut p = 0; GetWindowThreadProcessId(h, &mut p); let t = OpenProcess(PROCESS_SYNCHRONIZE, 0, p); PostMessageW(h, WM_CLOSE, 0, 0); if !t.is_null() { WaitForSingleObject(t, 3000); CloseHandle(t); }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn chon_chu() {
        for c in "ưươếộữđĐƯỚôà".chars() { assert_eq!(can_dan(c as u32), Some(c)); let m = cong_thuc(c).unwrap(); let (f, o) = viet::o_chu(c).unwrap(); assert!(m.windows(viet::FONT[f].len()).any(|x| x == viet::FONT[f].as_bytes()), "{c}"); assert!(m.contains(&o)); }
        for c in "ag1+ ?".chars() { assert_eq!(can_dan(c as u32), None) }
        assert!(bo_qua(2, "") && bo_qua(0xc009, "DataObject") && !bo_qua(13, "") && !bo_qua(0xc100, "PNG"));
    }
}
