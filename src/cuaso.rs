//! Cua so nho: them hoac keo file vao, bam Sua. Viec sua chay o tien trinh rieng (chinh file exe nay voi --sua).
use crate::{gom, taicho::w};
use std::{collections::HashSet, io::Read, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command, Stdio}, ptr::null, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW, UI::{Controls::{Dialogs::*, *}, HiDpi::GetDpiForSystem, Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled, SetFocus}, Shell::*, WindowsAndMessaging::*}};

#[derive(Clone, Copy, PartialEq)]
enum Tt { Cho, Dang, Xong, Luu, Loi }
/// ng: nguon se ghi vao file nay (rong: khong ghi); tich: o danh dau truoc ten file; da: nguon da ghi vao file o lan chay truoc
struct Muc { f: PathBuf, tt: Tt, chu: String, ct: String, sl: Option<PathBuf>, ng: String, tich: bool, da: Option<String> }
static DS: Mutex<Vec<Muc>> = Mutex::new(vec![]);
static CON: Mutex<Option<Child>> = Mutex::new(None);
static CHAY: AtomicBool = AtomicBool::new(false);
static DUNG: AtomicBool = AtomicBool::new(false);
static DONG: AtomicBool = AtomicBool::new(false);
static TU_WORD: AtomicBool = AtomicBool::new(false);       // Word goi: tu chay roi tu dong
/// Word se tu goi --ket-qua sau khi mo lai file, nen dung hien bang ket qua o day
static SAU: AtomicBool = AtomicBool::new(false);
pub const KET_QUA: &str = "ketqua.txt";
/// Co ban moi ma chua hoi duoc vi dang ban
static CHUA_HOI: AtomicBool = AtomicBool::new(false);
/// Nut thu hai trong Word: cong thuc theo mau, co chu
static THEO: AtomicBool = AtomicBool::new(false);
/// Xep ca file theo form (o danh dau trong cua so chinh, nut Format trong Word)
static FORM: AtomicBool = AtomicBool::new(false);
/// Dang tu ve lai bang: bo qua tin bao doi o tich do chinh minh gay ra
static DANG_VE: AtomicBool = AtomicBool::new(false);
/// Nut "Đánh dấu nguồn" trong Word: (ten nguon, nguon cu can doi), chi ghi nguon
static NGUON_WORD: Mutex<Option<(String, String)>> = Mutex::new(None);
const THEM: usize = 1; const XOA: usize = 2; const SL: usize = 3; const SUA: usize = 4; const BANG: usize = 5; const CT: usize = 6; const TT: usize = 7; const TG: usize = 8; const CN: usize = 9; const FM: usize = 10; const NG: usize = 11; const NL: usize = 12; const MO: usize = 13; const TH: usize = 14;
const M_VE: u32 = WM_APP + 1; const M_XONG: u32 = WM_APP + 2; const M_MOI: u32 = WM_APP + 3; const M_TAI: u32 = WM_APP + 4; const M_CAI: u32 = WM_APP + 5;
/// Ban moi tren GitHub; ket qua tai ve
static MOI: Mutex<Option<crate::capnhat::Moi>> = Mutex::new(None);
static TAI: Mutex<Option<Result<PathBuf, String>>> = Mutex::new(None);
static DANG_TAI: AtomicBool = AtomicBool::new(false);
/// Ban dang dung qua cu nhung cap nhat khong duoc: cho dung tam trong lan mo nay
static TAM: AtomicBool = AtomicBool::new(false);

/// Tac gia va cho bao loi, hien o cua so chinh, bo cai, muc go cai dat
pub const TAC_GIA: &str = "GillHoang (Hoàng Hải Anh)";
pub const BAO_LOI: &str = "https://www.facebook.com/gdtamduc.gillhoang";
fn mo_fb() { unsafe { ShellExecuteW(std::ptr::null_mut(), w("open").as_ptr(), w(BAO_LOI).as_ptr(), null(), null(), SW_SHOWNORMAL); } }

unsafe fn con(h: HWND, i: usize) -> HWND { GetDlgItem(h, i as i32) }
unsafe fn dat(h: HWND, i: usize, s: &str) { SetWindowTextW(con(h, i), w(s).as_ptr()); }
fn px(x: i32) -> i32 { x * unsafe { GetDpiForSystem() } as i32 / 96 }
unsafe fn hoi(h: HWND, s: &str, k: u32) -> i32 { MessageBoxW(h, w(s).as_ptr(), w("TDE Tools").as_ptr(), k) }

unsafe fn o_chu(b: HWND, dong: usize, cot: i32, s: &str, them: bool) {
    let mut t = w(s); let mut i: LVITEMW = std::mem::zeroed(); i.mask = LVIF_TEXT; i.iItem = dong as i32; i.iSubItem = cot; i.pszText = t.as_mut_ptr();
    SendMessageW(b, if them { LVM_INSERTITEMW } else { LVM_SETITEMTEXTW }, if them { 0 } else { dong }, &i as *const _ as isize);
}
unsafe fn chon(h: HWND) -> Option<usize> { let i = SendMessageW(con(h, BANG), LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize); usize::try_from(i).ok() }

/// File cua nut "Mở trong Word": dong dang chon, danh sach co mot file thi khoi phai chon. File dang sua thi khong
unsafe fn file_mo(h: HWND) -> Option<PathBuf> { let c = chon(h); let d = DS.lock().unwrap(); c.or((d.len() == 1).then_some(0)).and_then(|i| d.get(i)).filter(|m| m.tt != Tt::Dang).map(|m| m.f.clone()) }
unsafe fn mo_word(h: HWND) {
    let Some(f) = file_mo(h) else { return }; if !f.exists() { hoi(h, &format!("Không thấy file này nữa, có thể đã bị xoá hoặc đổi tên:\n{}", f.display()), MB_ICONWARNING); return; }
    let mo = w("open"); let p = f.to_string_lossy(); let ok = |x| x as isize > 32;
    // khong tim thay Word thi mo bang chuong trinh mac dinh
    if !ok(ShellExecuteW(h, mo.as_ptr(), w("winword.exe").as_ptr(), w(&format!("\"{p}\"")).as_ptr(), null(), SW_SHOWNORMAL)) && !ok(ShellExecuteW(h, mo.as_ptr(), w(&p).as_ptr(), null(), null(), SW_SHOWNORMAL)) { hoi(h, "Không mở được file. Máy này có thể chưa cài Word.", MB_ICONWARNING); }
}
unsafe fn doc_o(h: HWND, i: usize) -> String { let mut b = [0u16; 400]; let n = GetWindowTextW(con(h, i), b.as_mut_ptr(), 400); String::from_utf16_lossy(&b[..n.max(0) as usize]) }
/// (so file dang tich, nguon chung cua chung). Cac file tich ma nguon khac nhau thi None
fn nguon_tich(d: &[Muc]) -> (usize, Option<String>) { let v: Vec<&String> = d.iter().filter(|m| m.tich).map(|m| &m.ng).collect(); (v.len(), v.first().filter(|a| v.iter().all(|b| b == *a)).map(|a| a.to_string())) }
/// Nguoi dung go vao o nguon: ghi cho moi file dang tich. File da xong ma nguon khac di thi cho lam lai
unsafe fn go_nguon(h: HWND) {
    if DANG_VE.load(SeqCst) { return; }
    let t = doc_o(h, NG); { let mut d = DS.lock().unwrap(); let (n, g) = nguon_tich(&d); if n == 0 || g.unwrap_or_default() == t { return; }
        for m in d.iter_mut().filter(|m| m.tich && m.tt != Tt::Dang) { if matches!(m.tt, Tt::Xong | Tt::Luu) && crate::nguon::sach(&t) != m.da.as_deref().unwrap_or("") { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() } m.ng = t.clone() } }
    ve(h);
}
/// Nut "Chọn tất cả" / "Bỏ chọn"
unsafe fn tich_het(h: HWND) { { let mut d = DS.lock().unwrap(); let v = !d.iter().all(|m| m.tich); for m in d.iter_mut() { m.tich = v } } ve(h); if IsWindowEnabled(con(h, NG)) != 0 { SetFocus(con(h, NG)); } }

/// Ve lai bang, chi tiet va cac nut theo DS
unsafe fn ve(h: HWND) {
    let b = con(h, BANG); let c = chon(h); let chay = CHAY.load(SeqCst);
    // o go nguon: cho cac file dang tich
    let ((n, g), ca) = { let d = DS.lock().unwrap(); (nguon_tich(&d), d.len()) }; let nhan = if n == 0 { "Nguồn cho file đã tích:".to_string() } else { format!("Nguồn cho {n} file đã tích:") };
    let goi = if ca == 0 { "Thêm file trước, rồi tích vào các đề cùng nguồn" } else if n == 0 { "Tích vào các đề cùng nguồn trong danh sách bên dưới rồi gõ ở đây" } else if g.is_none() { "Các file đang tích có nguồn khác nhau, gõ vào đây để đổi hết" } else { "Ví dụ: GK2 25-26 THPT Duy Tân (để trống: không ghi nguồn)" };
    DANG_VE.store(true, SeqCst);
    let ng = g.unwrap_or_default(); if doc_o(h, NL) != nhan { dat(h, NL, &nhan) } if doc_o(h, NG) != ng { dat(h, NG, &ng) } SendMessageW(con(h, NG), EM_SETCUEBANNER, 1, w(goi).as_ptr() as isize); EnableWindow(con(h, NG), (!chay && n > 0) as i32);
    dat(h, TH, if ca > 0 && n == ca { "Bỏ chọn" } else { "Chọn tất cả" }); EnableWindow(con(h, TH), (!chay && ca > 0) as i32);
    let (dong, ct, sl, dem) = { let d = DS.lock().unwrap(); (
        d.iter().map(|m| (m.f.file_name().unwrap_or_default().to_string_lossy().to_string(), crate::nguon::sach(&m.ng), m.chu.clone(), m.tich)).collect::<Vec<_>>(),
        c.and_then(|i| d.get(i)).map(|m| format!("{}\r\n{}", m.f.display(), m.ct)), d.iter().any(|m| m.sl.is_some()),
        [Tt::Xong, Tt::Luu, Tt::Loi, Tt::Cho].map(|t| d.iter().filter(|m| m.tt == t).count())) };
    while SendMessageW(b, LVM_GETITEMCOUNT, 0, 0) as usize > dong.len() { SendMessageW(b, LVM_DELETEITEM, dong.len(), 0); }
    for (i, (a, g, t, tich)) in dong.iter().enumerate() { if i >= SendMessageW(b, LVM_GETITEMCOUNT, 0, 0) as usize { o_chu(b, i, 0, a, true) } o_chu(b, i, 0, a, false); o_chu(b, i, 1, if g.is_empty() { "" } else { g }, false); o_chu(b, i, 2, t, false);
        let (moi, cu) = ((*tich as u32 + 1) << 12, SendMessageW(b, LVM_GETITEMSTATE, i, LVIS_STATEIMAGEMASK as isize) as u32); if moi != cu { let mut k: LVITEMW = std::mem::zeroed(); k.stateMask = LVIS_STATEIMAGEMASK; k.state = moi; SendMessageW(b, LVM_SETITEMSTATE, i, &k as *const _ as isize); } }
    DANG_VE.store(false, SeqCst);
    InvalidateRect(b, null(), 0);
    let ct = ct.unwrap_or_else(|| "Bấm vào một file trong danh sách để xem chi tiết.".into()).replace("\r\n", "\n").replace('\n', "\r\n");
    let mut cu = vec![0u16; 1 << 16]; let n = GetWindowTextW(con(h, CT), cu.as_mut_ptr(), cu.len() as i32) as usize; if String::from_utf16_lossy(&cu[..n]) != ct { dat(h, CT, &ct) }
    let mut s: Vec<String> = vec![]; for (n, t) in dem.iter().zip(["xong", "cần xem lại", "bị lỗi", "đang chờ"]) { if *n > 0 { s.push(format!("{n} file {t}")) } }
    dat(h, TT, &if DUNG.load(SeqCst) && chay { "Sẽ dừng sau file đang sửa...".into() } else if dong.is_empty() { "Bản cũ luôn được cất lại trước khi sửa.".into() } else { s.join(", ") });
    dat(h, SUA, if chay { "Dừng" } else { "Sửa" });
    let mo = file_mo(h).is_some(); for (i, v) in [(MO, mo), (XOA, !chay && !dong.is_empty()), (SL, sl), (SUA, if chay { !DUNG.load(SeqCst) } else { dem[2] + dem[3] > 0 })] { EnableWindow(con(h, i), v as i32); }
}

fn them(h: HWND, v: Vec<PathBuf>) {
    let (mut ds, mut la) = (vec![], vec![]);
    for p in &v { let n = ds.len(); gom(p, &mut ds); if ds.len() == n { la.push(p.file_name().unwrap_or_default().to_string_lossy().to_string()) } }
    { let mut d = DS.lock().unwrap(); let khoa = |p: &Path| p.to_string_lossy().to_lowercase(); let mut co: HashSet<String> = d.iter().map(|m| khoa(&m.f)).collect();
      for f in ds {
        let f = std::path::absolute(&f).unwrap_or(f);
        if co.insert(khoa(&f)) { d.push(Muc { f, tt: Tt::Cho, chu: "Chờ sửa".into(), ct: String::new(), sl: None, ng: String::new(), tich: false, da: None }) }
        else if let Some(m) = d.iter_mut().find(|m| khoa(&m.f) == khoa(&f) && m.tt != Tt::Dang) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into(); m.ct.clear() }       // keo lai file da lam thi lam lai
      }
      if let [m] = &mut d[..] { m.tich = true } }       // chi mot file thi khoi phai tich
    unsafe { ve(h); if !la.is_empty() { hoi(h, &format!("Chỉ nhận file .docx. Không thêm được:\n{}\n\nFile .doc cũ: mở bằng Word rồi lưu lại thành .docx.", la.iter().take(10).cloned().collect::<Vec<_>>().join("\n")), MB_ICONWARNING); } }
}

/// nguon: go trong cua so chinh; da: nguon chinh app da ghi vao file lan truoc, go khac di thi doi dung nguon do
fn nguon_lenh(nguon: &str, da: Option<&str>) -> Vec<String> {
    let s = |x: &str| x.to_string(); if let Some((t, cu)) = &*NGUON_WORD.lock().unwrap() { let mut v = vec![s("--chi-nguon"), s("--nguon"), t.clone()]; if !cu.is_empty() { v.push(s("--doi-nguon")); v.push(cu.clone()) } return v; }
    match da { Some(x) if x != nguon => vec![s("--nguon"), s(nguon), s("--doi-nguon"), s(x)], _ if nguon.is_empty() => vec![], _ => vec![s("--nguon"), s(nguon)] }
}
/// Chay mot file, doc loi in ra tung dong. Tra ve ma ket thuc
fn chay_mot(h: isize, k: usize, f: &Path) -> Result<i32, String> {
    let (nguon, da) = { let d = DS.lock().unwrap(); (crate::nguon::sach(&d[k].ng), d[k].da.clone()) };
    let mut c = Command::new(std::env::current_exe().map_err(|e| e.to_string())?).arg("--sua").args(THEO.load(SeqCst).then_some("--theo")).args(FORM.load(SeqCst).then_some("--format")).args(nguon_lenh(&nguon, da.as_deref())).arg(f).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
    let mut o = c.stdout.take().unwrap(); *CON.lock().unwrap() = Some(c);
    let (mut dong, mut b) = (vec![], [0u8; 4096]);
    while let Ok(n) = o.read(&mut b) {
        if n == 0 { break; }
        for &x in &b[..n] { if x != b'\r' && x != b'\n' { dong.push(x); continue; }
            let s = String::from_utf8_lossy(&dong).trim().to_string(); dong.clear(); if s.is_empty() { continue; }
            let mut d = DS.lock().unwrap(); let m = &mut d[k];
            if s.starts_with("Đã ghi nguồn") || s.starts_with("Đã đổi nguồn") { m.da = Some(nguon.clone()) } else if s.starts_with("Đã xoá nguồn") { m.da = None }
            if let Some(p) = s.strip_prefix("Sao lưu: ") { m.sl.get_or_insert(p.into()); continue; }
            if s.starts_with("Đang ") { m.chu = s } else { if s.starts_with("LỖI: ") { m.chu = s.clone() } if s.starts_with("Đã sửa xong") || s.starts_with("Đã ghi nguồn") || s.starts_with("Đã đổi nguồn") || s.starts_with("Đã xoá nguồn") || s.starts_with("Không có gì") { m.chu = s.clone() } m.ct += &s; m.ct.push('\n') }
        }
        // con mot doan "Đang sửa ..." chua xuong dong: hien luon
        let s = String::from_utf8_lossy(&dong).trim().to_string(); if s.starts_with("Đang sửa") { DS.lock().unwrap()[k].chu = s }
        unsafe { PostMessageW(h as HWND, M_VE, 0, 0); }
    }
    let mut c = CON.lock().unwrap().take().ok_or("đã dừng")?; Ok(c.wait().map_err(|e| e.to_string())?.code().unwrap_or(-1))
}
fn bat_dau(h: HWND) {
    if CHAY.swap(true, SeqCst) { return; }
    DUNG.store(false, SeqCst); for m in DS.lock().unwrap().iter_mut().filter(|m| m.tt == Tt::Loi) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() }
    unsafe { ve(h) } let h = h as isize;
    std::thread::spawn(move || {
        while !DUNG.load(SeqCst) {
            let Some((k, f)) = ({ let mut d = DS.lock().unwrap(); d.iter_mut().enumerate().find(|(_, m)| m.tt == Tt::Cho).map(|(k, m)| { m.tt = Tt::Dang; m.chu = "Đang đọc file...".into(); m.ct.clear(); m.sl = None; (k, m.f.clone()) }) }) else { break };
            unsafe { PostMessageW(h as HWND, M_VE, 0, 0); }
            let r = chay_mot(h, k, &f);
            { let mut d = DS.lock().unwrap(); let m = &mut d[k]; match r {
                Ok(0) => { m.tt = Tt::Xong; if m.chu.starts_with("Không có gì") { m.chu = m.ct.lines().find(|l| l.starts_with("Đã ") && l.contains(" nguồn ")).unwrap_or("Xong, không có gì phải sửa").into() } else if !m.chu.starts_with("Đã ") { m.chu = "Xong".into() } }
                Ok(1) => { m.tt = Tt::Luu; m.chu = if m.ct.contains("chưa sửa được") || m.ct.contains("chưa đổi được font") { "Xong, còn công thức cần sửa tay (bấm để xem)" } else if m.ct.contains("không giống nguồn đề") || m.ct.contains("nguồn chưa ghi được") { "Xong, chưa ghi được nguồn (bấm để xem)" } else if m.ct.contains("chỗ format cần") { "Xong, có câu cần xem lại (bấm để xem)" } else { "Xong, có công thức bị tràn lề (bấm để xem)" }.into() }
                r => { m.tt = Tt::Loi; if !m.chu.starts_with("LỖI") { m.chu = if m.ct.contains("Đã ghi nguồn") { "LỖI: đã ghi nguồn, nhưng chưa sửa được công thức" } else { "LỖI: bị dừng giữa chừng, file của bạn chưa bị thay đổi" }.into(); m.ct += &format!("Hãy thử lại. Vẫn bị thì bấm \"Báo lỗi qua Facebook\" và gửi kèm file này. Mã lỗi: {}", match r { Ok(n) => n.to_string(), Err(e) => e }) } }
            } }
            unsafe { PostMessageW(h as HWND, M_VE, 0, 0); }
        }
        CHAY.store(false, SeqCst); unsafe { PostMessageW(h as HWND, M_XONG, 0, 0); }
    });
}

/// Tai ban moi o nhan rieng, xong thi bao cua so
fn tai_moi(h: HWND) {
    let Some(m) = MOI.lock().unwrap().clone() else { return }; if CHAY.load(SeqCst) || DANG_TAI.swap(true, SeqCst) { return; }
    unsafe { EnableWindow(con(h, CN), 0); dat(h, CN, "Đang tải...") } let h = h as isize;
    std::thread::spawn(move || { let r = crate::capnhat::lay(&m, |a, b| if b > 0 { unsafe { PostMessageW(h as HWND, M_TAI, a * 100 / b, 0); } }); *TAI.lock().unwrap() = Some(r); unsafe { PostMessageW(h as HWND, M_CAI, 0, 0); } });
}
unsafe fn ten_nut_moi(h: HWND) { if let Some(m) = &*MOI.lock().unwrap() { dat(h, CN, &format!("Cập nhật {}", m.ban)) } EnableWindow(con(h, CN), 1); ShowWindow(con(h, CN), SW_SHOW); }

fn co_gi(m: &crate::capnhat::Moi) -> String { if m.tt.is_empty() { String::new() } else { format!("Có gì mới:\n{}\n\n", m.tt.iter().map(|x| format!("•  {x}")).collect::<Vec<_>>().join("\n")) } }
/// (tieu de, noi dung, nut thu hai). tam: da thu cap nhat ma khong duoc, cho dung tam
fn loi_moi(m: &crate::capnhat::Moi, tam: bool) -> (String, String, &'static str) {
    let duoi = format!("{}Chương trình sẽ tự tải và tự cài. Hãy lưu và đóng hết Word trước khi cập nhật.", co_gi(m)); let ban = crate::caidat::BAN;
    if m.ep() { (format!("Cần cập nhật lên bản {} để dùng tiếp", m.ban), format!("Bạn đang dùng bản {ban}, đã cũ {} bản.\n\n{duoi}", m.cach), if tam { "Dùng tạm bản cũ" } else { "Thoát" }) }
    else { (format!("Đã có TDE Tools bản mới: {}", m.ban), format!("Bạn đang dùng bản {ban}.\n\n{duoi}"), "Để sau") }
}
/// Dang phai cap nhat moi cho dung tiep
fn phai_moi() -> bool { !TAM.load(SeqCst) && MOI.lock().unwrap().as_ref().is_some_and(|m| m.ep()) }
/// Cua so bao co ban moi. Dang sua file hay dang mo hop thoai khac thi de sau
unsafe fn hoi_moi(h: HWND) {
    let Some(m) = MOI.lock().unwrap().clone() else { return };
    if CHAY.load(SeqCst) || DANG_TAI.load(SeqCst) || IsWindowEnabled(h) == 0 { CHUA_HOI.store(true, SeqCst); return; }
    CHUA_HOI.store(false, SeqCst); let tam = crate::capnhat::da_thu(&m.ban); let (a, b, nut) = loi_moi(&m, tam);
    if hop(h, &a, &b, &["Cập nhật ngay", nut], if m.ep() { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, "") == 0 { if m.ep() { crate::capnhat::ghi_thu(&m.ban) } tai_moi(h) }
    else if m.ep() { if tam { TAM.store(true, SeqCst) } else { DestroyWindow(h); } }
}

unsafe fn mo_file(h: HWND) {
    let mut b = vec![0u16; 1 << 16]; let loc = w("File Word (*.docx)\0*.docx\0"); let mut o: OPENFILENAMEW = std::mem::zeroed(); o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32; o.hwndOwner = h; o.lpstrFilter = loc.as_ptr(); o.lpstrFile = b.as_mut_ptr(); o.nMaxFile = b.len() as u32;
    o.Flags = OFN_EXPLORER | OFN_ALLOWMULTISELECT | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut o) == 0 { if CommDlgExtendedError() == FNERR_BUFFERTOOSMALL { hoi(h, "Chọn quá nhiều file một lần. Hãy kéo cả thư mục vào.", MB_ICONWARNING); } return; }
    let v: Vec<String> = b.split(|&x| x == 0).take_while(|x| !x.is_empty()).map(String::from_utf16_lossy).collect();
    them(h, if v.len() == 1 { vec![v[0].clone().into()] } else { v[1..].iter().map(|x| Path::new(&v[0]).join(x)).collect() });
}

unsafe fn xep(h: HWND) {
    let mut r: RECT = std::mem::zeroed(); GetClientRect(h, &mut r); let (w, c, l) = (r.right, r.bottom, px(12)); let (n, ct) = (px(32), px(120));
    let d = |i: usize, x: i32, y: i32, w: i32, h2: i32| { MoveWindow(con(h, i), x, y, w, h2, 1); };
    d(THEM, l, l, px(96), n); d(MO, l + px(102), l, px(118), n); d(XOA, l + px(226), l, px(112), n); d(SL, l + px(344), l, px(120), n); d(CN, l + px(470), l, px(146), n); d(SUA, w - l - px(120), l, px(120), n);
    d(FM, l, l + n + px(8), w - 2 * l, px(22)); let y1 = l + n + px(36); d(NL, l, y1 + px(3), px(166), px(20)); d(NG, l + px(170), y1, w - 2 * l - px(280), px(24)); d(TH, w - l - px(102), y1 - px(1), px(102), px(26)); let y = y1 + px(32); let y2 = c - ct - px(44); d(BANG, l, y, w - 2 * l, y2 - y); d(CT, l, y2 + px(8), w - 2 * l, ct); let tg = px(330); d(TT, l, c - px(28), w - 2 * l - tg, px(20)); d(TG, w - l - tg, c - px(28), tg, px(20));
    let mut k: RECT = std::mem::zeroed(); GetClientRect(con(h, BANG), &mut k); let (a, g) = (k.right * 36 / 100, k.right * 26 / 100); for (i, x) in [a, g, k.right - a - g].into_iter().enumerate() { SendMessageW(con(h, BANG), LVM_SETCOLUMNWIDTH, i, x as isize); }
}

unsafe extern "system" fn xu_ly(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_CREATE => {
            let mut nc: NONCLIENTMETRICSW = std::mem::zeroed(); nc.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32; SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, nc.cbSize, &mut nc as *mut _ as _, 0); let font = CreateFontIndirectW(&nc.lfMessageFont);
            let nut = WS_TABSTOP | BS_PUSHBUTTON as u32;
            for (i, lop, chu, kieu, ex) in [(THEM, "BUTTON", "Thêm file...", nut, 0), (MO, "BUTTON", "Mở trong Word", nut, 0), (XOA, "BUTTON", "Xoá danh sách", nut, 0), (SL, "BUTTON", "Mở bản sao lưu", nut, 0), (CN, "BUTTON", "", nut, 0),
                (SUA, "BUTTON", "Sửa", WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 0), (BANG, "SysListView32", "", WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER, WS_EX_CLIENTEDGE),
                (FM, "BUTTON", "Format theo form Tâm Đức (đọc thẻ [TN], [DS], [TLN], [TL] sau chữ \"Câu 1:\")", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0),
                (NL, "STATIC", "", 0, 0), (NG, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL as u32, WS_EX_CLIENTEDGE), (TH, "BUTTON", "Chọn tất cả", nut, 0),
                (CT, "EDIT", "", WS_TABSTOP | WS_VSCROLL | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32, WS_EX_CLIENTEDGE), (TT, "STATIC", "", 0, 0),
                (TG, "SysLink", &format!("Tác giả: {TAC_GIA}. <a>Báo lỗi qua Facebook</a>"), WS_TABSTOP | LWS_RIGHT, 0)] {
                let c = CreateWindowExW(ex, w(lop).as_ptr(), w(chu).as_ptr(), WS_CHILD | WS_VISIBLE | kieu, 0, 0, 0, 0, h, i as _, GetModuleHandleW(null()), null()); SendMessageW(c, WM_SETFONT, font as usize, 1);
            }
            let l = con(h, BANG); SendMessageW(l, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | LVS_EX_CHECKBOXES) as isize);
            for (i, t) in ["File", "Nguồn sẽ ghi", "Trạng thái"].iter().enumerate() { let mut t = w(t); let mut c: LVCOLUMNW = std::mem::zeroed(); c.mask = LVCF_TEXT | LVCF_WIDTH; c.cx = 100; c.pszText = t.as_mut_ptr(); SendMessageW(l, LVM_INSERTCOLUMNW, i, &c as *const _ as isize); }
            SendMessageW(con(h, NG), EM_LIMITTEXT, 200, 0);
            ShowWindow(con(h, CN), SW_HIDE); SendMessageW(con(h, FM), BM_SETCHECK, FORM.load(SeqCst) as usize, 0); DragAcceptFiles(h, 1); xep(h); ve(h); 0
        }
        WM_SIZE => { xep(h); 0 }
        WM_GETMINMAXINFO => { let k = &mut *(b as *mut MINMAXINFO); k.ptMinTrackSize = POINT { x: px(790), y: px(430) }; 0 }
        WM_DROPFILES => {
            let d = a as HDROP; let mut v = vec![]; for i in 0..DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0) { let mut t = vec![0u16; DragQueryFileW(d, i, std::ptr::null_mut(), 0) as usize + 1]; let n = DragQueryFileW(d, i, t.as_mut_ptr(), t.len() as u32) as usize; use std::os::windows::ffi::OsStringExt; v.push(std::ffi::OsString::from_wide(&t[..n]).into()) }
            DragFinish(d); them(h, v); 0
        }
        WM_COMMAND => { match a & 0xffff {
            FM => FORM.store(SendMessageW(con(h, FM), BM_GETCHECK, 0, 0) == 1, SeqCst),
            NG if (a >> 16) as u32 == EN_CHANGE => go_nguon(h),
            THEM => mo_file(h), MO => mo_word(h), TH => tich_het(h), CN => tai_moi(h),
            XOA if !CHAY.load(SeqCst) => { DS.lock().unwrap().clear(); ve(h) }
            SL => { let c = chon(h); let p = { let d = DS.lock().unwrap(); c.and_then(|i| d.get(i)).and_then(|m| m.sl.clone()).or_else(|| d.iter().rev().find_map(|m| m.sl.clone())) }; if let Some(p) = p { let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn(); } }
            SUA if DANG_TAI.load(SeqCst) => {}
            SUA if !CHAY.load(SeqCst) && phai_moi() => hoi_moi(h),
            SUA => if CHAY.load(SeqCst) { DUNG.store(true, SeqCst); ve(h) } else { bat_dau(h) },
            _ => {}
        } 0 }
        WM_NOTIFY => { let n = &*(b as *const NMHDR); if n.idFrom == TG && matches!(n.code, NM_CLICK | NM_RETURN) { mo_fb(); return 0; } if n.idFrom != BANG { return 0; } match n.code {
            LVN_ITEMCHANGED => { let k = &*(b as *const NMLISTVIEW);
                if !DANG_VE.load(SeqCst) && k.uChanged & LVIF_STATE != 0 && (k.uNewState ^ k.uOldState) & LVIS_STATEIMAGEMASK != 0 { if let Some(m) = DS.lock().unwrap().get_mut(k.iItem as usize) { m.tich = (k.uNewState & LVIS_STATEIMAGEMASK) >> 12 == 2 } PostMessageW(h, M_VE, 0, 0); }
                if k.uChanged & LVIF_STATE != 0 && (k.uNewState ^ k.uOldState) & LVIS_SELECTED != 0 { PostMessageW(h, M_VE, 0, 0); } 0 }
            NM_DBLCLK => { let k = &*(b as *const NMITEMACTIVATE); let mut t: LVHITTESTINFO = std::mem::zeroed(); t.pt = k.ptAction; SendMessageW(n.hwndFrom, LVM_HITTEST, 0, &mut t as *mut _ as isize);       // bam nhanh hai lan vao o tich thi khong mo Word
                if k.iItem >= 0 && t.flags & LVHT_ONITEMSTATEICON == 0 { mo_word(h) } 0 }
            LVN_GETEMPTYMARKUP => { let k = &mut *(b as *mut NMLVEMPTYMARKUP); k.dwFlags = EMF_CENTERED; for (x, y) in k.szMarkup.iter_mut().zip(w("Kéo file Word (.docx) hoặc thư mục vào đây")) { *x = y } 1 }
            NM_CUSTOMDRAW => { let k = &mut *(b as *mut NMLVCUSTOMDRAW); match k.nmcd.dwDrawStage {
                CDDS_PREPAINT => CDRF_NOTIFYITEMDRAW as isize,
                CDDS_ITEMPREPAINT => { if let Ok(d) = DS.try_lock() { if let Some(m) = d.get(k.nmcd.dwItemSpec) { match m.tt { Tt::Loi => k.clrText = 0x2020c0, Tt::Luu => k.clrText = 0x0060b0, Tt::Xong => k.clrText = 0x207020, _ => {} } } } CDRF_DODEFAULT as isize }
                _ => CDRF_DODEFAULT as isize } }
            _ => 0 } }
        WM_CTLCOLORSTATIC if b as HWND == con(h, CT) => { SetBkColor(a as HDC, GetSysColor(COLOR_WINDOW)); GetSysColorBrush(COLOR_WINDOW) as isize }
        M_VE => { ve(h); 0 }
        M_MOI => { ten_nut_moi(h); hoi_moi(h); 0 }
        M_TAI => { dat(h, CN, &format!("Đang tải {a}%")); 0 }
        M_CAI => {
            let r = TAI.lock().unwrap().take();
            match r {
                Some(Ok(f)) => match Command::new(&f).arg("--cap-nhat").spawn() { Ok(_) => { DestroyWindow(h); } Err(_) => { DANG_TAI.store(false, SeqCst); TAM.store(true, SeqCst); ten_nut_moi(h); hoi(h, "Đã tải bản mới nhưng Windows không cho mở. Có thể phần mềm diệt virus đang chặn.", MB_ICONERROR); } },
                Some(Err(e)) => { DANG_TAI.store(false, SeqCst); TAM.store(true, SeqCst); ten_nut_moi(h); hoi(h, &e, MB_ICONWARNING); }
                None => {}
            } 0 }
        M_XONG => {
            let i = { let d = DS.lock().unwrap(); d.iter().position(|m| m.tt == Tt::Loi).or_else(|| d.iter().position(|m| m.tt == Tt::Luu)) };
            if let Some(i) = i { let mut s: LVITEMW = std::mem::zeroed(); s.stateMask = LVIS_SELECTED | LVIS_FOCUSED; s.state = s.stateMask; SendMessageW(con(h, BANG), LVM_SETITEMSTATE, i, &s as *const _ as isize); SendMessageW(con(h, BANG), LVM_ENSUREVISIBLE, i, 0); }
            ve(h); if DONG.load(SeqCst) { DestroyWindow(h); return 0; }
            if TU_WORD.load(SeqCst) {
                if SAU.load(SeqCst) && de_lai() { DestroyWindow(h); return 0; }
                let s = { let d = DS.lock().unwrap(); d.iter().find(|m| m.tt != Tt::Xong).map(|m| (m.tt == Tt::Loi, if m.tt == Tt::Loi { format!("Chưa sửa được file:\n{}", m.chu) } else { let v: Vec<&str> = m.ct.lines().filter(|l| ["- ", "* ", "Còn ", "Có "].iter().any(|k| l.starts_with(k))).collect(); format!("Đã sửa xong. Còn vài chỗ cần bạn xem lại:\n\n{}{}", v.iter().take(12).copied().collect::<Vec<_>>().join("\n"), if v.len() > 12 { "\n..." } else { "" }) })) };
                if let Some((loi, s)) = s { hoi(h, &s, if loi { MB_ICONERROR } else { MB_ICONWARNING }); }
                nhac_word(h);
                DestroyWindow(h); return 0;
            }
            let l = { let d = DS.lock().unwrap(); d.iter().filter(|m| m.tt == Tt::Loi).map(|m| format!("• {}\n   {}", m.f.file_name().unwrap_or_default().to_string_lossy(), m.chu)).collect::<Vec<_>>() };
            if !l.is_empty() { hoi(h, &format!("{} file CHƯA sửa được:\n\n{}", l.len(), l.iter().take(8).cloned().collect::<Vec<_>>().join("\n")), MB_ICONERROR); }
            if CHUA_HOI.load(SeqCst) { hoi_moi(h) } 0 }
        WM_CLOSE => {
            if CHAY.load(SeqCst) {
                if !DONG.swap(true, SeqCst) { DUNG.store(true, SeqCst); ve(h); return 0; }
                if hoi(h, "Đang sửa dở một file. Cửa sổ sẽ tự đóng khi xong file đó.\n\nVẫn muốn đóng ngay? (bản gốc không mất)", MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES { return 0; }
                if let Some(c) = CON.lock().unwrap().as_mut() { let _ = c.kill(); }
            }
            DestroyWindow(h); 0
        }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, a, b),
    }
}

unsafe extern "system" fn bam_link(_: HWND, m: u32, _: WPARAM, _: LPARAM, _: isize) -> i32 { if m == TDN_HYPERLINK_CLICKED as u32 { mo_fb() } 0 }
/// Hop thoai cai dat co o danh dau. None: khong cai
pub fn hoi_cai(tua: &str, s: &str, o: &str, tich: bool) -> Option<bool> {
    use windows_sys::Win32::UI::Controls::*;
    let (t, a, b, c) = (w("TDE Tools"), w(tua), w(s), w(o)); let cai = w("Cài đặt"); let chan = w(&format!("Tác giả: {TAC_GIA}. <a href=\"fb\">Báo lỗi qua Facebook</a>")); let nut = [TASKDIALOG_BUTTON { nButtonID: 100, pszButtonText: cai.as_ptr() }]; let (mut n, mut v) = (0, 0);
    let mut d: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32; d.pszFooter = chan.as_ptr(); d.pfCallback = Some(bam_link); d.dwFlags = TDF_ENABLE_HYPERLINKS | TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT | if tich { TDF_VERIFICATION_FLAG_CHECKED } else { 0 }; d.dwCommonButtons = TDCBF_CANCEL_BUTTON;
    d.pszWindowTitle = t.as_ptr(); d.pszMainInstruction = a.as_ptr(); d.pszContent = b.as_ptr(); d.pszVerificationText = c.as_ptr(); d.cButtons = 1; d.pButtons = nut.as_ptr(); d.nDefaultButton = 100;
    if unsafe { TaskDialogIndirect(&d, &mut n, std::ptr::null_mut(), &mut v) } < 0 { return (hoi_chung(&format!("{tua}\n\n{s}"), MB_YESNO | MB_ICONQUESTION) == IDYES).then_some(tich); }
    (n == 100).then_some(v != 0)
}
/// Hop thoai co nut tu dat ten. Tra ve so thu tu nut da bam; dong bang X hay Esc thi tra ve nut cuoi
fn hop(h: HWND, tua: &str, than: &str, nut: &[&str], hinh: windows_sys::core::PCWSTR, chan: &str) -> usize {
    unsafe extern "system" fn len_truoc(h: HWND, m: u32, _: WPARAM, _: LPARAM, _: isize) -> i32 { if m == TDN_CREATED as u32 { SetForegroundWindow(h); } 0 }
    let chu: Vec<_> = nut.iter().map(|x| w(x)).collect(); let ds: Vec<_> = chu.iter().enumerate().map(|(i, x)| TASKDIALOG_BUTTON { nButtonID: 100 + i as i32, pszButtonText: x.as_ptr() }).collect();
    let (t, a, b, c) = (w("TDE Tools"), w(tua), w(than), w(chan)); let mut n = 0; let mut d: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32; d.hwndParent = h; d.dwFlags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT | TDF_POSITION_RELATIVE_TO_WINDOW; d.pfCallback = Some(len_truoc);
    d.pszWindowTitle = t.as_ptr(); d.pszMainInstruction = a.as_ptr(); d.pszContent = b.as_ptr(); if !chan.is_empty() { d.pszFooter = c.as_ptr() } d.Anonymous1.pszMainIcon = hinh; d.cButtons = ds.len() as u32; d.pButtons = ds.as_ptr(); d.nDefaultButton = 100;
    if unsafe { TaskDialogIndirect(&d, &mut n, std::ptr::null_mut(), std::ptr::null_mut()) } < 0 { let k = if nut.len() > 1 { MB_OKCANCEL } else { MB_OK }; return if hoi_chung(&format!("{tua}\n\n{than}"), k) == IDOK { 0 } else { nut.len() - 1 }; }
    if n >= 100 { n as usize - 100 } else { nut.len() - 1 }
}
/// Dang o trong Word thi khong chan viec dang lam, chi nhac va mo giup cua so chinh
fn nhac_word(h: HWND) {
    let Some(m) = crate::capnhat::nhac() else { return }; let (a, b) = if m.ep() { (format!("TDE Tools đã cũ {} bản, cần cập nhật", m.cach), "Hãy cập nhật sớm: lần tới mở TDE Tools ở Desktop sẽ phải cập nhật mới dùng tiếp được.") } else { (format!("Đã có TDE Tools bản mới: {}", m.ban), "Khi nào rảnh hãy cập nhật.") };
    if hop(h, &a, &format!("{}{b} Nhớ lưu và đóng hết Word trước khi cập nhật.", co_gi(&m)), &["Mở TDE Tools", "Để sau"], if m.ep() { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, "") == 0 { if let Ok(x) = std::env::current_exe() { let _ = Command::new(x).spawn(); } }
}

/// Ghi ket qua cho lan goi --ket-qua. false: file bi loi hoac khong ghi duoc, phai bao ngay
fn de_lai() -> bool {
    let d = DS.lock().unwrap(); let Some(m) = d.first().filter(|m| matches!(m.tt, Tt::Xong | Tt::Luu)) else { return false }; let Some(g) = crate::capnhat::cho() else { return false };
    let _ = std::fs::create_dir_all(&g); std::fs::write(g.join(KET_QUA), format!("{}\n{}", m.f.display(), m.ct)).is_ok()
}
/// (tieu de, noi dung, con cho phai xem lai)
fn loi_ket_qua(t: &str, giay10: u64) -> (String, String, bool) {
    let so = |dau: &str| t.lines().find_map(|l| l.strip_prefix(dau)?.split(' ').find(|x| x.starts_with(|c: char| c.is_ascii_digit())).map(|x| x.trim_end_matches('.').to_string()));
    let sua = so("Đã sửa xong"); let co = so("Tìm thấy").or_else(|| so("Không có gì phải sửa: cả")).unwrap_or("0".into());
    let cau = t.lines().find_map(|l| l.strip_prefix("Đã format ")).map(|l| l.trim_end_matches('.').to_string());
    let ng: Vec<&str> = t.lines().filter(|l| ["Đã ghi nguồn", "Đã đổi nguồn", "Đã xoá nguồn", "Giữ nguyên "].iter().any(|k| l.starts_with(k))).map(|l| l.trim_end_matches('.')).collect(); let ten = Path::new(t.lines().next().unwrap_or("")).file_name().unwrap_or_default().to_string_lossy();
    // nut "Đánh dấu nguồn": khong dung den cong thuc
    if !t.contains("\nTìm thấy") && !ng.is_empty() { return (format!("{} {},{} giây", if ng[0].starts_with("Giữ") { "Câu nào cũng đã có nguồn. Đã kiểm tra trong" } else if ng[0].starts_with("Đã đổi") { "Đã đổi nguồn xong trong" } else if ng[0].starts_with("Đã xoá") { "Đã xoá nguồn xong trong" } else { "Đã đánh dấu nguồn xong trong" }, giay10 / 10, giay10 % 10), format!("{ten}\n\n{}", ng.iter().map(|x| format!("•  {x}")).collect::<Vec<_>>().join("\n")), false); }
    let tua = format!("{} {},{} giây", if cau.is_some() { "Đã format xong trong" } else if sua.is_some() { "Đã sửa xong trong" } else { "Không có gì phải sửa. Đã kiểm tra trong" }, giay10 / 10, giay10 % 10);
    let mut s = format!("{}\n\n{}•  Công thức vừa sửa: {}\n•  Công thức có trong file: {co}\n•  Số ký tự trong file: {} (không tính công thức)", Path::new(t.lines().next().unwrap_or("")).file_name().unwrap_or_default().to_string_lossy(), cau.map_or(String::new(), |c| format!("•  Đã xếp theo form: {c}\n")), sua.unwrap_or("0".into()), so("Số ký tự:").unwrap_or("0".into()));
    let v: Vec<&str> = t.lines().skip(1).filter(|l| ["- ", "* ", "Còn ", "Có "].iter().any(|k| l.starts_with(k))).collect();
    for x in ng { s += &format!("\n•  {x}") }
    if !v.is_empty() { s += &format!("\n\nCần bạn xem lại:\n{}{}", v.iter().take(12).copied().collect::<Vec<_>>().join("\n"), if v.len() > 12 { "\n..." } else { "" }) }
    (tua, s, !v.is_empty())
}
/// Word goi sau khi da mo lai file: bao mat bao lau, bao nhieu cong thuc, bao nhieu ky tu
pub fn ket_qua(giay10: u64) {
    let Some(f) = crate::capnhat::cho().map(|g| g.join(KET_QUA)) else { return }; let Ok(t) = std::fs::read_to_string(&f) else { return }; let _ = std::fs::remove_file(&f);
    let (a, b, xem) = loi_ket_qua(&t, giay10); let chan = if t.contains("\nBản cũ vẫn còn") { format!("Bản cũ nằm trong thư mục \"{}\" cạnh file này.", crate::taicho::THU_MUC) } else { String::new() };
    hop(std::ptr::null_mut(), &a, &b, &["Đóng"], if xem { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, &chan);
    nhac_word(std::ptr::null_mut())
}
pub fn hoi_chung(s: &str, k: u32) -> i32 { unsafe { hoi(std::ptr::null_mut(), s, k | MB_SETFOREGROUND) } }
pub fn bao(s: &str, loi: bool) { unsafe { hoi(std::ptr::null_mut(), s, MB_SETFOREGROUND | if loi { MB_ICONERROR } else { MB_ICONINFORMATION }); } }

// ---------------------------------------------------------------- hoi ten nguon
const TEP_NGUON: &str = "nguon.txt"; const O_TEN: usize = 20; const O_CHON: usize = 21; const O_XEM: usize = 22; const O_XOA: usize = 23;
static TRA: AtomicBool = AtomicBool::new(false);
/// Cac dong trong o chon: (nguon cu; rong: cau chua co nguon, "*": moi nguon dang co, chu hien ra)
static CHON: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);
/// Lua chon lan truoc: (ten nguon moi, nguon cu can doi)
fn doc_nguon() -> Option<(String, String)> { let t = std::fs::read_to_string(crate::capnhat::cho()?.join(TEP_NGUON)).ok()?; let (a, b) = t.split_once('\n')?; Some((b.trim().to_string(), a.trim().to_string())) }
unsafe fn chu_o(h: HWND) -> String { let mut b = [0u16; 400]; let n = GetWindowTextW(con(h, O_TEN), b.as_mut_ptr(), 400); crate::nguon::sach(&String::from_utf16_lossy(&b[..n.max(0) as usize])) }
unsafe fn dang_chon(h: HWND) -> String { let i = SendMessageW(con(h, O_CHON), CB_GETCURSEL, 0, 0).max(0) as usize; CHON.lock().unwrap().get(i).map_or(String::new(), |x| x.0.clone()) }
unsafe fn xem_truoc(h: HWND) { let t = chu_o(h); dat(h, O_XEM, &if t.is_empty() { "Gõ tên nguồn, ví dụ: GK2 25-26 THPT Duy Tân".to_string() } else { format!("Câu 1.  ({}) ...", t.replace('&', "&&")) }); }
/// Doi muc trong o chon: dien nguon do vao o ten de sua
unsafe fn doi_muc(h: HWND, dien: bool) { let c = dang_chon(h); if dien && !c.is_empty() && c != "*" { dat(h, O_TEN, &c); } dat(h, 1, if c.is_empty() { "Ghi nguồn" } else { "Đổi nguồn" }); EnableWindow(con(h, O_XOA), !c.is_empty() as i32); xem_truoc(h); }
unsafe extern "system" fn xu_nguon(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_COMMAND => { match a & 0xffff {
            O_TEN if (a >> 16) as u32 == EN_CHANGE => xem_truoc(h),
            O_CHON if (a >> 16) as u32 == CBN_SELCHANGE => { doi_muc(h, true); }
            k @ (1 | O_XOA) => { let cu = dang_chon(h); let t = if k == 1 { chu_o(h) } else { String::new() }; if k == O_XOA && cu.is_empty() { return 0; }
                if k == 1 && t.is_empty() { hoi(h, if cu.is_empty() { "Hãy gõ tên nguồn, ví dụ: GK2 25-26 THPT Duy Tân" } else { "Hãy gõ tên nguồn mới. Muốn bỏ nguồn này thì bấm Xoá nguồn." }, MB_ICONWARNING); SetFocus(con(h, O_TEN)); return 0; }
                let ghi = crate::capnhat::cho().map(|g| { let _ = std::fs::create_dir_all(&g); std::fs::write(g.join(TEP_NGUON), format!("{cu}\n{t}")).is_ok() }); if ghi == Some(true) { TRA.store(true, SeqCst) } else { hoi(h, "Không ghi được lựa chọn. Hãy thử lại.", MB_ICONERROR); } DestroyWindow(h); }
            2 => { DestroyWindow(h); } _ => {} } 0 }
        WM_CTLCOLORSTATIC if b as HWND == con(h, O_XEM) && !chu_o(h).is_empty() => { SetTextColor(a as HDC, 0x50b000); SetBkMode(a as HDC, TRANSPARENT as i32); GetSysColorBrush(COLOR_BTNFACE) as isize }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, a, b),
    }
}
/// Hoi truoc khi Word dong file: ghi moi, doi hay xoa nguon nao; ten dien san theo ten file. 0: da chon, 1: thoi
pub fn hoi_nguon(f: &Path) -> i32 {
    let s = crate::nguon::tu_ten(&f.file_stem().unwrap_or_default().to_string_lossy()); let s = if crate::nguon::ro(&s) { s } else { doc_nguon().filter(|x| x.1.is_empty()).map_or(String::new(), |x| x.0) };
    let b = std::fs::read(f).ok().and_then(|b| crate::nguon::xem(&b).ok()).unwrap_or_default(); let mut v = vec![];
    if b.chua > 0 || b.ke.is_empty() { v.push((String::new(), if b.ke.is_empty() { format!("Tất cả các câu ({} câu)", b.chua) } else { format!("Các câu chưa có nguồn ({} câu)", b.chua) })) }
    v.extend(b.ke.iter().map(|(t, n)| (t.clone(), format!("Đang ghi ({t}): {n} câu")))); if b.ke.len() > 1 { v.push(("*".into(), format!("Tất cả {} nguồn đang có ({} câu)", b.ke.len(), b.ke.iter().map(|x| x.1).sum::<usize>()))) }
    unsafe {
        let ten = w("TDENguon"); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_nguon); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); c.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH; c.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW); c.hIcon = LoadIconW(hi, 1 as _); RegisterClassW(&c);
        let kieu = WS_CAPTION | WS_SYSMENU; let mut r = RECT { left: 0, top: 0, right: px(520), bottom: px(222) }; AdjustWindowRect(&mut r, kieu, 0); let (rw, rh) = (r.right - r.left, r.bottom - r.top);
        let h = CreateWindowExW(WS_EX_TOPMOST, ten.as_ptr(), w("TDE Tools: đánh dấu nguồn").as_ptr(), kieu, (GetSystemMetrics(SM_CXSCREEN) - rw) / 2, (GetSystemMetrics(SM_CYSCREEN) - rh) / 2, rw, rh, std::ptr::null_mut(), std::ptr::null_mut(), hi, null()); if h.is_null() { return 1; }
        let mut nc: NONCLIENTMETRICSW = std::mem::zeroed(); nc.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32; SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, nc.cbSize, &mut nc as *mut _ as _, 0); let font = CreateFontIndirectW(&nc.lfMessageFont); nc.lfMessageFont.lfWeight = 700; let dam = CreateFontIndirectW(&nc.lfMessageFont);
        for (i, lop, chu, kieu, ex, x, y, rong, cao) in [(0usize, "STATIC", "Áp dụng cho:", 0u32, 0u32, 16, 14, 488, 20), (O_CHON, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32, 0, 16, 36, 488, 320), (0, "STATIC", "Nguồn ghi ở đầu mỗi câu:", 0, 0, 16, 76, 488, 20), (O_TEN, "EDIT", s.as_str(), WS_TABSTOP | ES_AUTOHSCROLL as u32, WS_EX_CLIENTEDGE, 16, 98, 488, 26), (O_XEM, "STATIC", "", 0, 0, 16, 134, 488, 20),
            (1, "BUTTON", "Ghi nguồn", WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 0, 164, 172, 110, 32), (O_XOA, "BUTTON", "Xoá nguồn", WS_TABSTOP | BS_PUSHBUTTON as u32, 0, 284, 172, 110, 32), (2, "BUTTON", "Thôi", WS_TABSTOP | BS_PUSHBUTTON as u32, 0, 404, 172, 100, 32)] {
            let c = CreateWindowExW(ex, w(lop).as_ptr(), w(chu).as_ptr(), WS_CHILD | WS_VISIBLE | kieu, px(x), px(y), px(rong), px(cao), h, i as _, hi, null()); SendMessageW(c, WM_SETFONT, if i == O_XEM { dam } else { font } as usize, 1);
        }
        for x in &v { let t = w(&x.1); SendMessageW(con(h, O_CHON), CB_ADDSTRING, 0, t.as_ptr() as isize); } *CHON.lock().unwrap() = v; SendMessageW(con(h, O_CHON), CB_SETCURSEL, 0, 0);
        doi_muc(h, true); ShowWindow(h, SW_SHOWNORMAL); SetForegroundWindow(h); SetFocus(con(h, O_TEN)); SendMessageW(con(h, O_TEN), EM_SETSEL, 0, -1);
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 { if IsDialogMessageW(h, &m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
    }
    if TRA.load(SeqCst) { 0 } else { 1 }
}

/// Word vua dong file va goi: hien cua so, tu sua, tu dong. 0 xong, 1 con cong thuc giu nguyen, 2 loi
pub fn tu_word(f: PathBuf, theo: bool, form: bool, nguon: bool, sau: bool) -> i32 {
    THEO.store(theo, SeqCst); FORM.store(form, SeqCst); if nguon { let Some(x) = doc_nguon() else { return 2 }; *NGUON_WORD.lock().unwrap() = Some(x) } SAU.store(sau, SeqCst);
    for _ in 0..50 { match crate::taicho::doc_rieng(&f) { Err(e) if e.contains("ĐANG MỞ") => std::thread::sleep(std::time::Duration::from_millis(100)), _ => break } }     // cho Word nha file
    TU_WORD.store(true, SeqCst); mo(vec![f]); 
    DS.lock().unwrap().first().map_or(2, |m| match m.tt { Tt::Xong => 0, Tt::Luu => 1, _ => 2 })
}

pub fn mo(v: Vec<PathBuf>) {
    unsafe {
        let k = INITCOMMONCONTROLSEX { dwSize: 8, dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES | ICC_LINK_CLASS }; InitCommonControlsEx(&k);
        let ten = w("MTNhanhCuaSo"); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_ly); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); c.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH; c.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW); c.hIcon = LoadIconW(hi, 1 as _); RegisterClassW(&c);
        let h = CreateWindowExW(0, ten.as_ptr(), w(&format!("TDE Tools v{}: mọi công thức về MathType Euclid 12", crate::caidat::BAN)).as_ptr(), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, px(810), px(520), std::ptr::null_mut(), std::ptr::null_mut(), hi, null());
        ShowWindow(h, SW_SHOWNORMAL); if !v.is_empty() { them(h, v) } if TU_WORD.load(SeqCst) { SetForegroundWindow(h); crate::capnhat::hoi_ngam(); bat_dau(h) }
        else { let h = h as isize; std::thread::spawn(move || { crate::capnhat::don(); if let Ok(Some(m)) = crate::capnhat::hoi() { *MOI.lock().unwrap() = Some(m); PostMessageW(h as HWND, M_MOI, 0, 0); } }); }
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 { if IsDialogMessageW(h, &m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
    }
}

#[cfg(test)]
mod thu {
    use super::{loi_ket_qua, loi_moi};
    #[test] fn bao_ban_moi() {
        let mut m = crate::capnhat::Moi { ban: "2099.1.2".into(), cach: 9, tt: vec!["Một".into(), "Hai".into()], ..Default::default() };
        let (a, b, n) = loi_moi(&m, false); assert!(a.contains("2099.1.2") && b.contains("Có gì mới:\n•  Một\n•  Hai\n") && n == "Để sau");
        m.cach = 10; let (a, b, n) = loi_moi(&m, false); assert!(a.starts_with("Cần cập nhật") && b.contains("đã cũ 10 bản") && n == "Thoát"); assert_eq!(loi_moi(&m, true).2, "Dùng tạm bản cũ");
        m.tt.clear(); assert!(!loi_moi(&m, false).1.contains("Có gì mới"));
    }
    #[test] fn bang_ket_qua() {
        let (a, b, x) = loi_ket_qua("C:\\a\\Bài 4.docx\nTìm thấy 60 công thức: 58 cần sửa, 2 đã đúng sẵn.\nĐã sửa xong 58 công thức (1 giây).\nBản cũ vẫn còn, nằm trong thư mục\nSố ký tự: 12.345 (không tính công thức).\n", 32);
        assert_eq!(a, "Đã sửa xong trong 3,2 giây"); assert!(b.starts_with("Bài 4.docx\n") && b.contains("vừa sửa: 58\n") && b.contains("trong file: 60\n") && b.contains("ký tự trong file: 12.345 (")); assert!(!x);
        let (a, b, _) = loi_ket_qua("C:\\a.docx\nKhông có gì phải sửa: cả 7 công thức đã đúng sẵn.\nSố ký tự: 9 (không tính công thức).\n", 5); assert!(a.contains("0,5 giây") && a.starts_with("Không có gì")); assert!(b.contains("vừa sửa: 0\n") && b.contains("trong file: 7\n"));
        let (_, b, x) = loi_ket_qua("a.docx\nCòn 1 công thức chưa sửa được, vẫn giữ nguyên như cũ:\n- $x$: sai\n", 5); assert!(x && b.contains("Cần bạn xem lại:\nCòn 1") && b.contains("- $x$"));
        assert_eq!([0, 999, 1000, 1234567].map(crate::loinoi::so), ["0", "999", "1.000", "1.234.567"]);
    }
}
