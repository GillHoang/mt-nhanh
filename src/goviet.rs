//! Go chu Viet thang vao cua so MathType (Insert Inline...). Cua so do chi nhan bang ma Tay Au: ô con qua duoc, ư thanh u, ế thanh ?.
//! Chay ngam cung Word (nut.bas goi --go-viet). Chi khi cua so MathType dang o truoc: chan chu Viet Unikey gui toi, dan vao MathType dung chu do bang font rieng
//! nhu khi doi $...$. Dan qua clipboard, nen cat clipboard cua nguoi dung truoc va tra lai khi roi MathType.
use crate::{mtef, taicho::w, viet};
use std::{ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst}, Mutex}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::{CopyEnhMetaFileW, DeleteEnhMetaFile}, System::{DataExchange::*, Diagnostics::ToolHelp::*, LibraryLoader::GetModuleHandleW, Memory::*, Threading::*}, UI::{Accessibility::SetWinEventHook, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

const LOP: &str = "TDEGoViet"; const LOP_MT: &str = "EQNWINCLASS";
const M_DAT: u32 = WM_APP + 1; const M_MOC: u32 = WM_APP + 2; const M_XONG: u32 = WM_APP + 3;
/// Dau rieng cua phim do chinh day gui ra
const DAU: usize = 0x5444_4556;
const CF_EMF: u32 = 14;

static CUA: AtomicIsize = AtomicIsize::new(0);              // cua so an giu clipboard
static LUONG: AtomicU32 = AtomicU32::new(0);                // luong moc phim
static DA_LAY: AtomicIsize = AtomicIsize::new(0);           // su kien: MathType da lay chu
static CHU: AtomicU32 = AtomicU32::new(0);
static KIEU: AtomicU32 = AtomicU32::new(0);                 // kieu chu MathType dang dung truoc khi dan, 0 la Math
static KIEU_LUI: AtomicU32 = AtomicU32::new(0);             // kieu chu ngay truoc phim lui dau tien cua mot chuoi phim lui
static LUC_LUI: AtomicU32 = AtomicU32::new(0);              // luc co phim lui gan nhat, 0 la phim truoc do khong phai phim lui
static DANG_MT: AtomicBool = AtomicBool::new(false);
static DANG_DAN: AtomicBool = AtomicBool::new(false);       // con lenh dan chua xong: tra clipboard luc nay thi MathType dan nham do cua nguoi dung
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
    if !DA_THAY.swap(false, SeqCst) || GetClipboardOwner() != h || !(0..5).any(|_| mo_kep(h)) { return; }
    EmptyClipboard();
    for (f, g) in LUU.lock().unwrap().iter() { match g { Giu::Khoi(b) => { let k = khoi(b); if !k.is_null() && SetClipboardData(*f, k).is_null() { GlobalFree(k); } } Giu::Emf(e) => { let k = CopyEnhMetaFileW(*e as _, null()); if !k.is_null() { SetClipboardData(*f, k as _); } } } }
    khong_nho(); CloseClipboard();
}
/// Khong de Win+V ghi lai nhung lan dan nay
unsafe fn khong_nho() { let k = khoi(&[0; 4]); if !k.is_null() && SetClipboardData(dd("ExcludeClipboardContentFromMonitorProcessing"), k).is_null() { GlobalFree(k); } }

/// Chu nay phai dan thay cho go
fn can_dan(c: u32) -> Option<char> { char::from_u32(c).filter(|&c| viet::co_viet(c.encode_utf8(&mut [0; 4]))) }
/// Kieu Math (0) va Variable (803) thi chu cai nghieng: chu Viet cung nghieng theo, khong thi "hương" co chu nghieng chu dung
fn nghieng(k: u32) -> bool { matches!(k, 0 | 803) }
/// Mot chu Viet bang font manh cung net voi Euclid: lay cong thuc cua mtef roi doi ten font, bat co nghieng
fn cong_thuc(c: char, ng: bool) -> Option<Vec<u8>> {
    let m = mtef::tu_tex(&format!("\\text{{{c}}}")).ok()?; let f = viet::o_chu(c)?.0; let cu = [viet::FONT[f].as_bytes(), &[0, 8]].concat();       // sau ten font la [8, so font, dam/nghieng]
    let i = m.windows(cu.len()).position(|x| x == cu)?; let j = i + cu.len(); if *m.get(j + 1)? != 0 { return None; }
    Some([&m[..i], viet::FONT[viet::MONG + f].as_bytes(), &[0, 8, m[j], if ng { 2 } else { 0 }], &m[j + 2..]].concat())
}

unsafe fn doi_cua_so(h: HWND) {
    let (cua, mt) = (CUA.load(SeqCst) as HWND, la_mt(h)); if DANG_MT.swap(mt, SeqCst) == mt { return; }
    PostThreadMessageW(LUONG.load(SeqCst), M_MOC, mt as usize, 0); if mt { cat(cua) } else { tra(cua) }
}
/// Mo Insert Inline: MathType ra truoc, Windows bao tiep "Word ra truoc" roi MathType lai o truoc ma khong bao nua. Nghe moi loi bao thi go mat moc phim,
/// chu Viet thanh ?. Nen con tu nhin cua so dang o truoc theo nhip. Khong co cua so nao (dang chuyen) thi giu nguyen
const NHIP: u32 = 100;
unsafe fn nhin() { let h = GetForegroundWindow(); if !h.is_null() && !DANG_DAN.load(SeqCst) { doi_cua_so(h) } }
unsafe extern "system" fn truoc_mat(_: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) { if !DANG_DAN.load(SeqCst) { doi_cua_so(h) } }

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
        // Luc nay no dung doi, chua dan: doc kieu chu o day moi dung. Doc som hon thi vuong phim lui, menu bao Math thoang qua
        WM_RENDERFORMAT => { if let Some(k) = kieu(GetMenu(GetForegroundWindow())) { KIEU.store(k, SeqCst); } if let Some(d) = can_dan(CHU.load(SeqCst)).and_then(|c| cong_thuc(c, nghieng(KIEU.load(SeqCst)))) { SetClipboardData(a as u32, khoi(&d)); } SetEvent(DA_LAY.load(SeqCst) as HANDLE); 0 }
        // nguoi dung chep thu khac trong MathType: do moi la thu can giu
        WM_CLIPBOARDUPDATE => { if GetClipboardOwner() != h { DA_THAY.store(false, SeqCst); if DANG_MT.load(SeqCst) { cat(h) } } 0 }
        M_XONG => { if !DANG_DAN.load(SeqCst) { doi_cua_so(GetForegroundWindow()) } 0 }
        WM_TIMER if a == 2 => { nhin(); 0 }
        WM_TIMER => { if !con_word() { SendMessageW(h, WM_CLOSE, 0, 0); } 0 }
        // Tra truoc khi huy: dang huy thi Windows khong cho cua so nay mo clipboard nua
        WM_CLOSE => { tra(h); DestroyWindow(h); 0 }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, a, b),
    }
}

unsafe fn phim(v: u16, len: bool) -> INPUT { let mut i: INPUT = std::mem::zeroed(); i.r#type = INPUT_KEYBOARD; i.Anonymous.ki = KEYBDINPUT { wVk: v, wScan: MapVirtualKeyW(v as u32, MAPVK_VK_TO_VSC) as u16, dwFlags: if len { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: DAU }; i }
/// Kieu chu dang chon trong menu Style cua MathType (801 Text ... 807 User 2). Math (800) thi thoi: dan xong MathType tu ve do
unsafe fn kieu(m: HMENU) -> Option<u32> { (801..=807).find(|&i| { let t = GetMenuState(m, i, MF_BYCOMMAND); t != u32::MAX && t & MF_CHECKED != 0 }) }
/// Hop "The Clipboard does not contain equation data." do lan dan cua minh lam hien ra; hop khac thi khong dung vao
unsafe fn hop_loi(mt: HWND) -> HWND {
    let (f, mut b) = (GetForegroundWindow(), [0u16; 200]); if f == mt || GetWindowThreadProcessId(f, null_mut()) != GetWindowThreadProcessId(mt, null_mut()) { return null_mut(); }
    let (n, mut c, mut r) = (GetClassNameW(f, b.as_mut_ptr(), 200), null_mut(), 0usize); if String::from_utf16_lossy(&b[..n.max(0) as usize]) != "#32770" { return null_mut(); }
    loop {
        c = FindWindowExW(f, c, w("Static").as_ptr(), null()); if c.is_null() { return c; }
        b = [0; 200]; SendMessageTimeoutW(c, WM_GETTEXT, 200, b.as_mut_ptr() as isize, SMTO_ABORTIFHUNG, 20, &mut r); if String::from_utf16_lossy(&b).contains("Clipboard does not contain") { return f; }
    }
}
/// Dan mot chu, cho MathType lay xong moi ve. Dang trong moc phim nen phim go tiep phai doi, thu tu khong the dao
unsafe fn dan(c: char, k0: u32) -> bool {
    let (h, e) = (CUA.load(SeqCst) as HWND, DA_LAY.load(SeqCst) as HANDLE); let mut r = 0usize; ResetEvent(e); let mt = GetForegroundWindow(); KIEU.store(k0, SeqCst);
    if SendMessageTimeoutW(h, M_DAT, c as usize, 0, SMTO_ABORTIFHUNG, 150, &mut r) == 0 || r == 0 { return false; }
    // dang giu Shift de go chu hoa: nha ra, khong thi thanh Ctrl+Shift+V
    let giu: Vec<u16> = [VK_LSHIFT, VK_RSHIFT].into_iter().filter(|&v| GetAsyncKeyState(v as i32) < 0).collect();
    let mut v: Vec<INPUT> = giu.iter().map(|&x| phim(x, true)).collect(); v.extend([phim(VK_CONTROL, false), phim(b'V' as u16, false), phim(b'V' as u16, true), phim(VK_CONTROL, true)]); v.extend(giu.iter().map(|&x| phim(x, false)));
    SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    // Chuong trinh khac (lich su clipboard cua Windows...) dang mo clipboard thi MathType dan hut: mat han chu, co khi con hien hop loi.
    // Khong lay trong 80 ms la hut: dong hop loi, dat lai chu (cho clipboard ranh) roi bao no dan lai (505 = Edit > Paste). Ca ham phai xong truoc 300 ms, qua thi Windows bo moc phim
    let (t, mut lay) = (std::time::Instant::now(), WaitForSingleObject(e, 80) == WAIT_OBJECT_0);
    while !lay && t.elapsed().as_millis() < 180 {
        let l = hop_loi(mt); if !l.is_null() { PostMessageW(l, WM_COMMAND, IDCANCEL as usize, 0); for _ in 0..30 { if IsWindowEnabled(mt) != 0 { break; } Sleep(1) } }
        if SendMessageTimeoutW(mt, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 30, &mut r) == 0 { break; }
        lay = WaitForSingleObject(e, 0) == WAIT_OBJECT_0;
        if !lay && SendMessageTimeoutW(h, M_DAT, c as usize, 0, SMTO_ABORTIFHUNG, 80, &mut r) != 0 && r != 0 { PostMessageW(mt, WM_COMMAND, 505, 0); lay = WaitForSingleObject(e, 40) == WAIT_OBJECT_0; }
    }
    if lay { for _ in 0..30 { if GetOpenClipboardWindow().is_null() { break; } Sleep(1) }
        // dan xong MathType nhay ve kieu Math, chu go tiep bi nghieng va mat dau cach. No lay chu truoc roi moi dan, nen phai thay no ve Math da moi dat lai,
        // va doi no nhan: khong thi chu Viet ke tiep doc nham la Math
        let k = KIEU.load(SeqCst); if k != 0 {
            let doi = |x: Option<u32>, n: u32| { for _ in 0..n { if kieu(GetMenu(mt)) == x { return; } Sleep(1) } };
            doi(None, 60); PostMessageW(mt, WM_COMMAND, k as usize, 0); doi(Some(k), 40);
        }
    }
    true
}
unsafe extern "system" fn moc(n: i32, a: WPARAM, b: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = &*(b as *const KBDLLHOOKSTRUCT);
        // Phim do minh gui thi khong chuyen tiep cho Unikey: thay Ctrl+V la no quen tu dang go, "lo6c5" ra "loc5" (chu o mu) vi khong bo dau nguoc lai duoc
        if k.dwExtraInfo == DAU { return 0; }
        let xuong = a as u32 == WM_KEYDOWN || a as u32 == WM_SYSKEYDOWN;
        if la_mt(GetForegroundWindow()) {
            // Unikey xoa chu cu bang phim lui roi moi gui chu moi. MathType dang xoa thi menu bao Math thoang qua, nen phai nho kieu tu truoc phim lui dau tien
            let (doc, luc) = (|| kieu(GetMenu(GetForegroundWindow())).unwrap_or(0), LUC_LUI.load(SeqCst)); let lui = luc != 0 && k.time.wrapping_sub(luc) < 300;
            if xuong && k.vkCode == VK_BACK as u32 { if !lui { KIEU_LUI.store(doc(), SeqCst); } LUC_LUI.store(k.time.max(1), SeqCst); }
            else if xuong { LUC_LUI.store(0, SeqCst); }
            if k.vkCode == VK_PACKET as u32 { if let Some(c) = can_dan(k.scanCode) {
                if !xuong { return 1; }
                DANG_DAN.store(true, SeqCst); let x = dan(c, if lui { KIEU_LUI.load(SeqCst) } else { doc() }); DANG_DAN.store(false, SeqCst); PostMessageW(CUA.load(SeqCst) as HWND, M_XONG, 0, 0); if x { return 1; }
            } }
        }
    }
    CallNextHookEx(null_mut(), n, a, b)
}
unsafe fn luong_moc() {
    let mut m: MSG = std::mem::zeroed(); PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE); LUONG.store(GetCurrentThreadId(), SeqCst); let mut k: HHOOK = null_mut();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { if m.message == M_MOC { if !k.is_null() { UnhookWindowsHookEx(k); k = null_mut() } if m.wParam != 0 { k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(moc), GetModuleHandleW(null()), 0) } } }
}

pub fn chay() -> i32 {
    unsafe {
        if !viet::co_font() || !viet::co_mong() { return 1; }
        CreateMutexW(null(), 0, w("TDEGoVietMot").as_ptr()); if GetLastError() == ERROR_ALREADY_EXISTS { return 0; }
        let _ = cong_thuc('ư', true);       // nap san, lan go dau khoi cham
        DA_LAY.store(CreateEventW(null(), 0, 0, null()) as isize, SeqCst);
        let ten = w(LOP); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_ly); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); RegisterClassW(&c);
        let h = CreateWindowExW(0, ten.as_ptr(), ten.as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), hi, null()); if h.is_null() { return 2; } CUA.store(h as isize, SeqCst);
        std::thread::spawn(|| luong_moc()); while LUONG.load(SeqCst) == 0 { Sleep(1) }
        AddClipboardFormatListener(h); SetTimer(h, 1, 20_000, None); SetTimer(h, 2, NHIP, None);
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
    #[test] fn doc_kieu() {
        unsafe {
            let (m, s) = (CreateMenu(), CreatePopupMenu()); for i in 800..=808 { AppendMenuW(s, MF_STRING, i, w("x").as_ptr()); } AppendMenuW(m, MF_POPUP, s as usize, w("Style").as_ptr());
            assert_eq!(kieu(m), None); CheckMenuItem(m, 800, MF_CHECKED); assert_eq!(kieu(m), None);
            CheckMenuItem(m, 800, MF_UNCHECKED); CheckMenuItem(m, 801, MF_CHECKED); assert_eq!(kieu(m), Some(801)); DestroyMenu(m); assert_eq!(kieu(null_mut()), None);
        }
    }
    #[test] fn chon_chu() {
        for c in "ưươếộữđĐƯỚôà".chars() { assert_eq!(can_dan(c as u32), Some(c)); let (f, o) = viet::o_chu(c).unwrap();
            for ng in [false, true] { let m = cong_thuc(c, ng).unwrap(); let t = [viet::FONT[viet::MONG + f].as_bytes(), &[0, 8]].concat(); let i = m.windows(t.len()).position(|x| x == t).unwrap() + t.len(); assert_eq!(m[i + 1], 2 * ng as u8, "{c}"); assert!(m.contains(&o)); assert!(crate::font::sua(&m).0.is_none()); } }
        assert!(nghieng(0) && nghieng(803) && !nghieng(801) && !nghieng(802));
        for c in "ag1+ ?".chars() { assert_eq!(can_dan(c as u32), None) }
        assert!(bo_qua(2, "") && bo_qua(0xc009, "DataObject") && !bo_qua(13, "") && !bo_qua(0xc100, "PNG"));
    }
}
