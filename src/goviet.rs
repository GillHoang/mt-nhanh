//! Go chu Viet thang vao cua so MathType (Insert Inline...). Cua so do chi nhan bang ma Tay Au: ô con qua duoc, ư thanh u, ế thanh ?.
//! Chay ngam cung Word (nut.vba goi --go-viet). Chi khi cua so MathType dang o truoc: chan chu Viet Unikey gui toi, dan vao MathType dung chu do bang font rieng
//! nhu khi doi $...$. Dan qua clipboard, nen cat clipboard cua nguoi dung truoc va tra lai khi roi MathType.
use crate::{giu, mtef, taicho::w, viet};
use std::{ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst}, Mutex}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::{CopyEnhMetaFileW, DeleteEnhMetaFile}, System::{DataExchange::*, Diagnostics::ToolHelp::*, LibraryLoader::GetModuleHandleW, Memory::*, SystemInformation::GetTickCount, Threading::*}, UI::{Accessibility::SetWinEventHook, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

const LOP: &str = "TDEGoViet"; const LOP_MT: &str = "EQNWINCLASS";
const M_DAT: u32 = WM_APP + 1; const M_MOC: u32 = WM_APP + 2; const M_XONG: u32 = WM_APP + 3; const M_KIEU: u32 = WM_APP + 4;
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
static CHO_KIEU: AtomicU32 = AtomicU32::new(0);             // kieu chu con phai dat lai: MathType dan cham, het gio cho trong moc phim
static CUA_MT: AtomicIsize = AtomicIsize::new(0); static LUC_CHO: AtomicU32 = AtomicU32::new(0);        // cua so MathType va luc bat dau cho cua CHO_KIEU
/// Clipboard cua nguoi dung: (dinh dang, du lieu)
static LUU: Mutex<Vec<(u32, Giu)>> = Mutex::new(vec![]);
/// Trang thai chan doan (khong ghi noi dung chu): de doctor doc khi may khong go duoc
static MOC_DANG_BAT: AtomicBool = AtomicBool::new(false);
static MOC_DA_BAT: AtomicBool = AtomicBool::new(false);
static MOC_LOI: AtomicU32 = AtomicU32::new(0);
static DEM_PHIM: AtomicU32 = AtomicU32::new(0);
static DEM_PACKET: AtomicU32 = AtomicU32::new(0);
static DEM_VIET: AtomicU32 = AtomicU32::new(0);
static DEM_DAN_OK: AtomicU32 = AtomicU32::new(0);
static DEM_DAN_LOI: AtomicU32 = AtomicU32::new(0);
static LUC_GHI: AtomicU32 = AtomicU32::new(0);
fn ghi_trang_thai(ngay: bool) {
    if cfg!(test) { return; }
    let bay_gio = unsafe { GetTickCount() };
    if !ngay && bay_gio.wrapping_sub(LUC_GHI.load(SeqCst)) < 500 { return; }
    LUC_GHI.store(bay_gio, SeqCst);
    let Some(g) = crate::paths::du_lieu() else { return };
    let _ = std::fs::create_dir_all(&g);
    let s = format!("pid={}\nmoc_bat={}\nmoc_da_bat={}\nmoc_loi={}\nmath_type={}\nphim_trong_mt={}\nvk_packet={}\nky_tu_viet={}\ndan_ok={}\ndan_loi={}\n",
        std::process::id(), MOC_DANG_BAT.load(SeqCst) as u8, MOC_DA_BAT.load(SeqCst) as u8, MOC_LOI.load(SeqCst), DANG_MT.load(SeqCst) as u8,
        DEM_PHIM.load(SeqCst), DEM_PACKET.load(SeqCst), DEM_VIET.load(SeqCst), DEM_DAN_OK.load(SeqCst), DEM_DAN_LOI.load(SeqCst));
    let _ = std::fs::write(g.join("go-viet.txt"), s);
}
enum Giu { Khoi(Vec<u8>), Emf(isize) }
impl Drop for Giu {
    fn drop(&mut self) {
        match self {
            Giu::Khoi(b) => { for x in b.iter_mut() { unsafe { std::ptr::write_volatile(x, 0); } } }
            Giu::Emf(h) => { unsafe { DeleteEnhMetaFile(*h as _); } }
        }
    }
}

unsafe fn dd(t: &str) -> u32 { RegisterClipboardFormatW(w(t).as_ptr()) }
unsafe fn la_mt(h: HWND) -> bool { let mut b = [0u16; 40]; let n = GetClassNameW(h, b.as_mut_ptr(), 40); String::from_utf16_lossy(&b[..n.max(0) as usize]) == LOP_MT }
unsafe fn mo_kep(h: HWND) -> bool { for _ in 0..10 { if OpenClipboard(h) != 0 { return true; } Sleep(5) } false }
unsafe fn khoi(b: &[u8]) -> HANDLE { let g = GlobalAlloc(GMEM_MOVEABLE, b.len().max(1)); if g.is_null() { return g; } let p = GlobalLock(g) as *mut u8; if p.is_null() { GlobalFree(g); return null_mut(); } std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len()); GlobalUnlock(g); g }

/// Dinh dang chi song cung chuong trinh da chep, hoac khong phai mot khoi nho: khong cat lai duoc
fn bo_qua(f: u32, ten: &str) -> bool { matches!(f, 2 | 3 | 9 | 0x80..=0x8e | 0x200..=0x3ff) || ["DataObject", "Ole Private Data", "Embed Source", "Embedded Object", "Link Source", "Link Source Descriptor", "Object Descriptor", "ObjectLink", "OwnerLink", "Hyperlink"].contains(&ten) }
/// Dinh dang anh (khong phai chu): anh lon khong cat vao RAM moi lan doi cua so
fn anh(f: u32, ten: &str) -> bool { matches!(f, 8 | 14 | 17) || ["PNG", "JFIF", "JPEG", "GIF", "image/"].iter().any(|k| ten.eq_ignore_ascii_case(k) || ten.starts_with(k)) }
/// Tong clipboard giu lai toi da (anh + chu): qua co nay thi bo dinh dang lon, khong giu ban sao trong RAM
const TOI_DA: usize = if cfg!(test) { 1 << 20 } else { 64 << 20 };
/// Mot dinh dang anh lon hon muc nay thi bo (anh 4K DIB ~32 MB van giu)
const ANH_LON: usize = if cfg!(test) { 1 << 20 } else { 32 << 20 };
/// Co giu dinh dang (f, ten, kich thuoc n) khi da giu tong byte khong
fn duoc_giu(f: u32, ten: &str, n: usize, tong: usize) -> bool { !(anh(f, ten) && n > ANH_LON) && tong + n <= TOI_DA }
/// Cat clipboard cua nguoi dung. false: chuong trinh khac dang mo, chua cat duoc
unsafe fn cat(h: HWND) -> bool {
    if DA_THAY.load(SeqCst) && GetClipboardOwner() == h { return true; }        // lan truoc chua tra duoc: LUU van la do cua nguoi dung
    giu(&LUU).clear(); if !mo_kep(h) { return false; }
    let (mut o, mut tong, mut f) = (vec![], 0, EnumClipboardFormats(0));
    while f != 0 {
        let mut b = [0u16; 100]; let n = GetClipboardFormatNameW(f, b.as_mut_ptr(), 100); let ten = String::from_utf16_lossy(&b[..n.max(0) as usize]);
        if !bo_qua(f, &ten) {
            let g = GetClipboardData(f);
            if f == CF_EMF { let e = if g.is_null() { null_mut() } else { CopyEnhMetaFileW(g as _, null()) }; if !e.is_null() { o.push((f, Giu::Emf(e as isize))) } }
            else if !g.is_null() { let n = GlobalSize(g); let p = if !duoc_giu(f, &ten, n, tong) { null_mut() } else { GlobalLock(g) as *const u8 as *mut u8 }; if !p.is_null() { tong += n; o.push((f, Giu::Khoi(std::slice::from_raw_parts(p, n).to_vec()))); GlobalUnlock(g); } }
        }
        f = EnumClipboardFormats(f);
    }
    CloseClipboard(); *giu(&LUU) = o; true
}
/// Tra lai va buong ban sao: giu mai thi ton bo nho, lan sau cat hut lai tra nham do cu
unsafe fn tra(h: HWND) {
    let v = std::mem::take(&mut *giu(&LUU)); if !DA_THAY.load(SeqCst) || GetClipboardOwner() != h { DA_THAY.store(false, SeqCst); return; }
    if !(0..5).any(|_| mo_kep(h)) { *giu(&LUU) = v; return; }       // chuong trinh khac dang mo: con DA_THAY nen nhip sau tra tiep
    DA_THAY.store(false, SeqCst); EmptyClipboard();
    for (f, g) in v.iter() { match g { Giu::Khoi(b) => { let k = khoi(b); if !k.is_null() && SetClipboardData(*f, k).is_null() { GlobalFree(k); } } Giu::Emf(e) => { let k = CopyEnhMetaFileW(*e as _, null()); if !k.is_null() { SetClipboardData(*f, k as _); } } } }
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
    PostThreadMessageW(LUONG.load(SeqCst), M_MOC, mt as usize, 0); if mt { cat(cua); } else { tra(cua) }
    ghi_trang_thai(true);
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

/// Tra clipboard truoc khi huy cua so, thu lai vai lan neu chuong trinh khac dang mo clipboard
unsafe fn dong_cua_so(h: HWND) {
    for _ in 0..10 { tra(h); if !DA_THAY.load(SeqCst) { break; } Sleep(10); }
    DestroyWindow(h);
}
unsafe fn don_bo_nho() { giu(&LUU).clear(); giu(&LUU).shrink_to_fit(); PostQuitMessage(0); }
unsafe extern "system" fn xu_ly(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        M_DAT => {
            let chua = !DA_THAY.load(SeqCst) && giu(&LUU).is_empty(); if chua && !cat(h) { return 0; }
            CHU.store(a as u32, SeqCst); if !mo_kep(h) { return 0; }
            EmptyClipboard(); SetClipboardData(dd("MathType EF"), null_mut()); khong_nho(); CloseClipboard(); DA_THAY.store(true, SeqCst); 1
        }
        // MathType doc toi day moi dua chu: biet chac no da xu ly het phim lui dung truoc
        // Luc nay no dung doi, chua dan: doc kieu chu o day moi dung. Doc som hon thi vuong phim lui, menu bao Math thoang qua
        WM_RENDERFORMAT => {
            if let Some(k) = kieu(GetMenu(GetForegroundWindow())) { KIEU.store(k, SeqCst); }
            if let Some(d) = can_dan(CHU.load(SeqCst)).and_then(|c| cong_thuc(c, nghieng(KIEU.load(SeqCst)))) { SetClipboardData(a as u32, khoi(&d)); }
            SetEvent(DA_LAY.load(SeqCst) as HANDLE); 0
        }
        // nguoi dung chep thu khac trong MathType: do moi la thu can giu
        WM_CLIPBOARDUPDATE => { if GetClipboardOwner() != h { DA_THAY.store(false, SeqCst); if DANG_MT.load(SeqCst) { cat(h); } } 0 }
        M_XONG => { if !DANG_DAN.load(SeqCst) { doi_cua_so(GetForegroundWindow()) } 0 }
        M_KIEU => { SetTimer(h, 3, 10, None); static DA_GHI: AtomicBool = AtomicBool::new(false); if !DA_GHI.swap(true, SeqCst) { crate::nhatky::ghi("gõ Việt: MathType dán chậm, đặt lại kiểu chữ ngoài móc phím") } 0 }
        WM_TIMER if a == 3 => { if dat_lai_kieu() { KillTimer(h, 3); } 0 }
        WM_TIMER if a == 2 => { nhin(); if DA_THAY.load(SeqCst) && !DANG_MT.load(SeqCst) && !DANG_DAN.load(SeqCst) { tra(h) } 0 }
        WM_TIMER => { if !con_word() { SendMessageW(h, WM_CLOSE, 0, 0); } 0 }
        WM_CLOSE => { dong_cua_so(h); 0 }
        WM_DESTROY => { don_bo_nho(); 0 }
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
/// MathType da ve Math thi dat lai kieu chu dang cho. true: xong, hoac cho qua lau nen thoi
unsafe fn dat_lai_kieu() -> bool {
    if CHO_KIEU.load(SeqCst) == 0 { return true; } let mt = CUA_MT.load(SeqCst) as HWND;
    if IsWindow(mt) == 0 || GetTickCount().wrapping_sub(LUC_CHO.load(SeqCst)) > 2000 { CHO_KIEU.store(0, SeqCst); return true; }
    if kieu(GetMenu(mt)).is_some() { return false; } let k = CHO_KIEU.swap(0, SeqCst); if k != 0 { PostMessageW(mt, WM_COMMAND, k as usize, 0); } true
}
/// Han chung cho moi lan cho trong moc phim: Windows bo moc phim nao giu qua 300 ms, bo roi thi chu Viet lai ra "?"
struct Han { dau: std::time::Instant, ms: u32 }
impl Han {
    fn moi(ms: u32) -> Self { Han { dau: std::time::Instant::now(), ms } }
    /// Duoc cho toi da n ms, nhung khong qua han chung
    fn con(&self, n: u32) -> u32 { n.min(self.ms.saturating_sub(self.dau.elapsed().as_millis() as u32)) }
    /// Cho toi khi f dung. Dem theo dong ho: Sleep(1) co may ngu toi 16 ms
    fn doi(&self, n: u32, f: impl Fn() -> bool) -> bool {
        let t = Han::moi(self.con(n));
        loop {
            if f() { return true; }
            if t.con(1) == 0 { return false; }
            unsafe { Sleep(1) }
        }
    }
}
/// Dan mot chu, cho MathType lay xong moi ve. Dang trong moc phim nen phim go tiep phai doi, thu tu khong the dao
unsafe fn dan(mt: HWND, c: char, k0: u32) -> bool {
    let (h, e) = (CUA.load(SeqCst) as HWND, DA_LAY.load(SeqCst) as HANDLE); let mut r = 0usize; let han = Han::moi(240); CHO_KIEU.store(0, SeqCst); ResetEvent(e); KIEU.store(k0, SeqCst);
    if SendMessageTimeoutW(h, M_DAT, c as usize, 0, SMTO_ABORTIFHUNG, han.con(120).max(1), &mut r) == 0 || r == 0 { return false; }
    // dang giu Shift de go chu hoa: nha ra, khong thi thanh Ctrl+Shift+V
    let giu: Vec<u16> = [VK_LSHIFT, VK_RSHIFT].into_iter().filter(|&v| GetAsyncKeyState(v as i32) < 0).collect();
    let mut v: Vec<INPUT> = giu.iter().map(|&x| phim(x, true)).collect(); v.extend([phim(VK_CONTROL, false), phim(b'V' as u16, false), phim(b'V' as u16, true), phim(VK_CONTROL, true)]); v.extend(giu.iter().map(|&x| phim(x, false)));
    SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32);
    // Chuong trinh khac (lich su clipboard cua Windows...) dang mo clipboard thi MathType dan hut: mat han chu, co khi con hien hop loi.
    // Khong lay trong 80 ms la hut: dong hop loi, dat lai chu (cho clipboard ranh) roi bao no dan lai (505 = Edit > Paste). Moi lan cho deu tinh vao han chung
    let mut lay = WaitForSingleObject(e, han.con(80)) == WAIT_OBJECT_0;
    while !lay && han.con(1) > 0 {
        let l = hop_loi(mt); if !l.is_null() { PostMessageW(l, WM_COMMAND, IDCANCEL as usize, 0); han.doi(30, || IsWindowEnabled(mt) != 0); }
        if SendMessageTimeoutW(mt, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, han.con(30).max(1), &mut r) == 0 { break; }
        lay = WaitForSingleObject(e, 0) == WAIT_OBJECT_0;
        if !lay && SendMessageTimeoutW(h, M_DAT, c as usize, 0, SMTO_ABORTIFHUNG, han.con(80).max(1), &mut r) != 0 && r != 0 { PostMessageW(mt, WM_COMMAND, 505, 0); lay = WaitForSingleObject(e, han.con(40)) == WAIT_OBJECT_0; }
    }
    if lay { han.doi(30, || GetOpenClipboardWindow().is_null()); }
    // dan xong MathType nhay ve kieu Math, chu go tiep bi nghieng va mat dau cach. No lay chu truoc roi moi dan, nen phai thay no ve Math da moi dat lai,
    // va doi no nhan: khong thi chu Viet ke tiep doc nham la Math
    let k = KIEU.load(SeqCst); if k == 0 { return true; }
    if lay && han.doi(u32::MAX, || kieu(GetMenu(mt)).is_none()) { PostMessageW(mt, WM_COMMAND, k as usize, 0); han.doi(60, || kieu(GetMenu(mt)) == Some(k)); }
    else { CUA_MT.store(mt as isize, SeqCst); LUC_CHO.store(GetTickCount(), SeqCst); CHO_KIEU.store(k, SeqCst); PostMessageW(h, M_KIEU, 0, 0); }       // het gio, hay MathType dang ban va se dan sau: cua so an cho tiep, ngoai moc phim
    true
}
unsafe fn xu_ly_phim(k: &KBDLLHOOKSTRUCT, a: WPARAM) -> LRESULT {
    // Phim do minh gui thi khong chuyen tiep cho Unikey: thay Ctrl+V la no quen tu dang go, "lo6c5" ra "loc5" (chu o mu) vi khong bo dau nguoc lai duoc
    if k.dwExtraInfo == DAU { return 0; }
    let xuong = a as u32 == WM_KEYDOWN || a as u32 == WM_SYSKEYDOWN;
    if !la_mt(GetForegroundWindow()) { return -1; }
    DEM_PHIM.fetch_add(1, SeqCst);
    // Unikey xoa chu cu bang phim lui roi moi gui chu moi. MathType dang xoa thi menu bao Math thoang qua, nen phai nho kieu tu truoc phim lui dau tien
    let (doc, luc) = (|| match CHO_KIEU.load(SeqCst) { 0 => kieu(GetMenu(GetForegroundWindow())).unwrap_or(0), k => k }, LUC_LUI.load(SeqCst)); let lui = luc != 0 && k.time.wrapping_sub(luc) < 300;
    if xuong && k.vkCode == VK_BACK as u32 { if !lui { KIEU_LUI.store(doc(), SeqCst); } LUC_LUI.store(k.time.max(1), SeqCst); }
    else if xuong { LUC_LUI.store(0, SeqCst); }
    if k.vkCode != VK_PACKET as u32 { ghi_trang_thai(false); return -1; }
    DEM_PACKET.fetch_add(1, SeqCst);
    let Some(c) = can_dan(k.scanCode) else { ghi_trang_thai(false); return -1 };
    if !xuong { ghi_trang_thai(false); return 1; }
    DEM_VIET.fetch_add(1, SeqCst);
    DANG_DAN.store(true, SeqCst); let x = dan(GetForegroundWindow(), c, if lui { KIEU_LUI.load(SeqCst) } else { doc() }); DANG_DAN.store(false, SeqCst); if x { DEM_DAN_OK.fetch_add(1, SeqCst); } else { DEM_DAN_LOI.fetch_add(1, SeqCst); } ghi_trang_thai(true); PostMessageW(CUA.load(SeqCst) as HWND, M_XONG, 0, 0); if x { 1 } else { -1 }
}
unsafe extern "system" fn moc(n: i32, a: WPARAM, b: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = &*(b as *const KBDLLHOOKSTRUCT);
        let r = xu_ly_phim(k, a);
        if r != -1 { return r; }
    }
    CallNextHookEx(null_mut(), n, a, b)
}
unsafe fn luong_moc() {
    let mut m: MSG = std::mem::zeroed(); PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE); LUONG.store(GetCurrentThreadId(), SeqCst); let mut k: HHOOK = null_mut();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        if m.message != M_MOC { continue; }
        if !k.is_null() { UnhookWindowsHookEx(k); k = null_mut() }
        if m.wParam != 0 {
            k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(moc), GetModuleHandleW(null()), 0);
            MOC_DANG_BAT.store(!k.is_null(), SeqCst); if !k.is_null() { MOC_DA_BAT.store(true, SeqCst); }
            if k.is_null() { let ma = GetLastError(); MOC_LOI.store(ma, SeqCst); crate::nhatky::ghi(&format!("gõ Việt: không đặt được móc phím, mã {ma}")); }
        } else { MOC_DANG_BAT.store(false, SeqCst); }
        ghi_trang_thai(true);
    }
}

pub fn chay() -> i32 {
    unsafe {
        if !viet::co_font() || !viet::co_mong() { crate::nhatky::ghi("gõ Việt: chưa có font tiếng Việt nên không chạy"); return 1; }
        CreateMutexW(null(), 0, w("TDEGoVietMot").as_ptr()); if GetLastError() == ERROR_ALREADY_EXISTS { return 0; }
        let _ = cong_thuc('ư', true);       // nap san, lan go dau khoi cham
        DA_LAY.store(CreateEventW(null(), 0, 0, null()) as isize, SeqCst);
        let ten = w(LOP); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_ly); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); RegisterClassW(&c);
        let h = CreateWindowExW(0, ten.as_ptr(), ten.as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), hi, null()); if h.is_null() { return 2; } CUA.store(h as isize, SeqCst);
        std::thread::spawn(|| luong_moc()); while LUONG.load(SeqCst) == 0 { Sleep(1) }
        AddClipboardFormatListener(h); SetTimer(h, 1, 20_000, None); SetTimer(h, 2, NHIP, None);
        if SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, null_mut(), Some(truoc_mat), 0, 0, WINEVENT_OUTOFCONTEXT).is_null() { return 2; } doi_cua_so(GetForegroundWindow()); ghi_trang_thai(true);
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
    }
    0
}
/// Cửa sổ ẩn giữ clipboard/móc phím đang chạy chưa; trả PID tiến trình giữ nó
pub fn dang_chay_pid() -> Option<u32> {
    unsafe {
        let h = FindWindowExW(HWND_MESSAGE, null_mut(), w(LOP).as_ptr(), null_mut());
        if h.is_null() { return None; }
        let mut p = 0; GetWindowThreadProcessId(h, &mut p);
        (p != 0).then_some(p)
    }
}
/// Thử đặt rồi gỡ ngay một móc bàn phím toàn cục (cùng loại móc mà gõ Việt dùng) để kiểm tra quyền/AV có chặn không
pub fn kiem_hook() -> Result<(), u32> {
    unsafe extern "system" fn mo(_: i32, _: WPARAM, _: LPARAM) -> LRESULT { 0 }
    unsafe {
        let h = SetWindowsHookExW(WH_KEYBOARD_LL, Some(mo), GetModuleHandleW(null()), 0);
        if h.is_null() { return Err(GetLastError()); }
        UnhookWindowsHookEx(h); Ok(())
    }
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
        assert!(anh(8, "") && anh(0xc100, "PNG") && anh(0xc101, "JFIF") && !anh(13, ""));
        // N1: anh > ANH_LON bi bo, anh vua duoc giu; tong qua TOI_DA bi bo; chu nho van giu
        assert!(duoc_giu(8, "", ANH_LON, 0) && !duoc_giu(8, "", ANH_LON + 1, 0));
        assert!(duoc_giu(0xc100, "PNG", ANH_LON, 0) && !duoc_giu(0xc100, "PNG", ANH_LON + 1, 0));
        assert!(duoc_giu(13, "", 1, TOI_DA - 1) && !duoc_giu(13, "", 1, TOI_DA));
    }
    /// Moi phien cua so co clipboard rieng: chay trong phien rieng thi khong dung toi clipboard, cua so cua nguoi dang ngoi may
    /// Hai phien tao cung luc la mot (Windows dat ten theo lan dang nhap) nen phai chay lan luot
    fn o_phien_rieng(ten: &str) { static MOT: Mutex<()> = Mutex::new(()); let _g = MOT.lock().unwrap_or_else(|e| e.into_inner()); let r = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", &format!("goviet::thu::{ten}"), "--nocapture"]).output().unwrap(); let t = String::from_utf8_lossy(&r.stdout); assert!(r.status.success() && t.contains("1 passed"), "{t}{}", String::from_utf8_lossy(&r.stderr)); }
    #[link(name = "user32")] extern "system" { fn CreateWindowStationW(n: *const u16, f: u32, q: u32, s: *const u8) -> HANDLE; fn SetProcessWindowStation(h: HANDLE) -> i32; fn CreateDesktopW(n: *const u16, a: *const u8, b: *const u8, f: u32, q: u32, s: *const u8) -> HANDLE; fn SetThreadDesktop(h: HANDLE) -> i32; }
    unsafe fn phien() -> isize { let s = CreateWindowStationW(null(), 0, 0x37f, null()); assert!(!s.is_null() && SetProcessWindowStation(s) != 0); let d = CreateDesktopW(w("d").as_ptr(), null(), null(), 0, 0x1ff, null()); assert!(!d.is_null()); d as isize }
    unsafe fn vao(d: isize) { assert!(SetThreadDesktop(d as HANDLE) != 0) }
    /// Clipboard cua phien rieng song qua ca luc test thoat: xoa truoc va sau
    unsafe fn xoa_clipboard() { assert!(OpenClipboard(null_mut()) != 0); EmptyClipboard(); CloseClipboard(); }
    #[test] fn clipboard() { o_phien_rieng("clipboard_rieng") }
    #[test] fn khong_giu_phim_qua_lau() { o_phien_rieng("dan_rieng") }
    static MENU_GIA: AtomicIsize = AtomicIsize::new(0); static DAT_LAI: AtomicU32 = AtomicU32::new(0); static CHAM: AtomicU32 = AtomicU32::new(0);
    /// MathType gia: nhan lenh Paste thi lay chu ngay, CHAM ms sau moi nhay ve kieu Math; nho lenh dat lai kieu chu
    unsafe extern "system" fn mt_gia(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
        match m {
            WM_COMMAND if a == 505 => { if OpenClipboard(h) != 0 { GetClipboardData(dd("MathType EF")); CloseClipboard(); } SetTimer(h, 1, CHAM.load(SeqCst), None); 0 }
            WM_APP => { Sleep(400); 0 }
            WM_COMMAND => { DAT_LAI.store(a as u32, SeqCst); CheckMenuItem(MENU_GIA.load(SeqCst) as HMENU, a as u32, MF_CHECKED); 0 }
            WM_TIMER => { KillTimer(h, 1); CheckMenuItem(MENU_GIA.load(SeqCst) as HMENU, 801, MF_UNCHECKED); 0 }
            _ => DefWindowProcW(h, m, a, b),
        }
    }
    unsafe fn cua_so(d: isize, lop: &'static str, f: WNDPROC, cha: isize, menu: bool) -> isize {
        let (g, n) = std::sync::mpsc::channel(); std::thread::spawn(move || {
            vao(d); let ten = w(lop); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = f; c.lpszClassName = ten.as_ptr(); RegisterClassW(&c);
            let m = if menu { let (m, s) = (CreateMenu(), CreatePopupMenu()); for i in 800..=808 { AppendMenuW(s, MF_STRING, i, w("x").as_ptr()); } AppendMenuW(m, MF_POPUP, s as usize, w("Style").as_ptr()); CheckMenuItem(m, 801, MF_CHECKED); MENU_GIA.store(m as isize, SeqCst); m } else { null_mut() };
            g.send(CreateWindowExW(0, ten.as_ptr(), null(), 0, 0, 0, 0, 0, cha as HWND, m, null_mut(), null()) as isize).unwrap(); let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { DispatchMessageW(&m); }
        }); let h = n.recv().unwrap(); assert!(h != 0); h
    }
    #[test] #[ignore] fn dan_rieng() {
        unsafe {
            let d = phien(); vao(d); xoa_clipboard(); DA_LAY.store(CreateEventW(null(), 0, 0, null()) as isize, SeqCst); CUA.store(cua_so(d, LOP, Some(xu_ly), HWND_MESSAGE as isize, false), SeqCst); let mt = cua_so(d, LOP_MT, Some(mt_gia), 0, true) as HWND;
            // MathType cham: ham phai ve truoc 300 ms (qua thi Windows bo moc phim), kieu chu van duoc dat lai sau do
            CHAM.store(450, SeqCst); let t = std::time::Instant::now(); assert!(dan(mt, 'ế', 801)); let lau = t.elapsed().as_millis(); assert!(lau < 300, "giu phim {lau} ms");
            for _ in 0..150 { if DAT_LAI.load(SeqCst) != 0 { break; } Sleep(10) } assert_eq!(DAT_LAI.load(SeqCst), 801, "khong dat lai kieu chu");
            // MathType nhanh: dat lai kieu ngay trong ham, khong nho cua so an
            DAT_LAI.store(0, SeqCst); CHAM.store(10, SeqCst); let t = std::time::Instant::now(); assert!(dan(mt, 'ế', 801)); let lau = t.elapsed().as_millis(); assert!(lau < 300 && CHO_KIEU.load(SeqCst) == 0, "giu phim {lau} ms"); assert_eq!(DAT_LAI.load(SeqCst), 801);
            // MathType dang ban, qua han moi lam toi lenh dan (505 dung cho Ctrl+V): van phai dat lai kieu
            DAT_LAI.store(0, SeqCst); PostMessageW(mt, WM_APP, 0, 0); PostMessageW(mt, WM_COMMAND, 505, 0); let t = std::time::Instant::now(); assert!(dan(mt, 'ế', 801)); let lau = t.elapsed().as_millis(); assert!(lau < 300, "giu phim {lau} ms");
            for _ in 0..150 { if DAT_LAI.load(SeqCst) != 0 { break; } Sleep(10) } assert_eq!(DAT_LAI.load(SeqCst), 801, "MathType ban: khong dat lai kieu chu");
            xoa_clipboard();
        }
    }
    #[test] #[ignore] fn clipboard_rieng() {
        unsafe {
            vao(phien()); xoa_clipboard();
            let cua = || { let h = CreateWindowExW(0, w("STATIC").as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null()); assert!(!h.is_null()); h }; let (h, nguoi) = (cua(), cua());
            let chep = |v: &[(u32, &[u8])]| { assert!(OpenClipboard(nguoi) != 0); EmptyClipboard(); for (f, b) in v { assert!(!SetClipboardData(*f, khoi(b)).is_null()); } CloseClipboard(); };
            let doc = || { assert!(OpenClipboard(nguoi) != 0); let g = GetClipboardData(1); let r = if g.is_null() { None } else { let p = GlobalLock(g) as *const u8; let v = std::slice::from_raw_parts(p, 2).to_vec(); GlobalUnlock(g); Some(v) }; CloseClipboard(); r };
            let cua_minh = || { assert!(OpenClipboard(h) != 0); EmptyClipboard(); khong_nho(); CloseClipboard(); DA_THAY.store(true, SeqCst); }; let con = || giu(&LUU).iter().map(|x| x.0).collect::<Vec<_>>();
            // cat, thay, tra: ra dung do cu, va khong giu lai ban sao nao
            chep(&[(1, b"A\0")]); cat(h); assert!(con().contains(&1)); cua_minh(); assert_eq!(doc(), None); tra(h); assert_eq!(doc().as_deref(), Some(&b"A\0"[..])); assert_eq!(con(), Vec::<u32>::new(), "con giu ban sao sau khi tra");
            // chuong trinh khac dang mo clipboard: khong cat duoc thi khong duoc giu do cua lan truoc
            chep(&[(1, b"B\0")]); cat(h); chep(&[(1, b"C\0")]); assert!(OpenClipboard(nguoi) != 0); cat(h); CloseClipboard(); assert_eq!(con(), Vec::<u32>::new(), "con giu do cu");
            // khong tra duoc vi chuong trinh khac dang mo: giu lai, lan sau tra
            chep(&[(1, b"D\0")]); cat(h); cua_minh(); assert!(OpenClipboard(nguoi) != 0); tra(h); CloseClipboard(); cat(h); tra(h); assert_eq!(doc().as_deref(), Some(&b"D\0"[..]), "mat clipboard khi tra hut");
            // mot dinh dang qua to thi chi bo no
            let to = vec![0u8; TOI_DA + 1]; chep(&[(dd("TDEThu"), &to), (1, b"E\0")]); cat(h); assert!(con().contains(&1) && !con().contains(&dd("TDEThu")), "{:?}", con()); xoa_clipboard();
        }
    }
}
