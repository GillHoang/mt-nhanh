//! Cua so nho: them hoac keo file vao, bam Sua. Viec sua chay o tien trinh rieng (chinh file exe nay voi --sua).
use crate::{form::Mau, giu, gom, hodo::{hoi_chung, mo_fb}, ketqua::{KetQua, Tin, Viec}, taicho::w, ve::{self, px, bo_cuc, chu, mau, BoCuc, But, Co, F, M, V}};
pub use crate::paths::{TEN, TAC_GIA, KET_QUA, TEP_NGUON};
use std::{collections::HashSet, io::{BufRead, BufReader, Read}, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Child, Command, Stdio}, ptr::null, sync::{atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicUsize, Ordering::SeqCst}, Condvar, Mutex}, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::*, Graphics::{Dwm::{DwmSetWindowAttribute, DWMWA_CAPTION_COLOR}, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{Controls::{Dialogs::*, *}, Input::KeyboardAndMouse::{EnableWindow, GetFocus, IsWindowEnabled, SetFocus, VK_SPACE}, Shell::*, WindowsAndMessaging::*}};

#[derive(Clone, Copy, PartialEq)]
enum Tt { Cho, Dang, Xong, Luu, Loi }
/// ng: nguon se ghi vao file nay (rong: khong ghi); tich: o danh dau truoc ten file; da: nguon da ghi vao file o lan chay truoc
struct Muc { f: PathBuf, tt: Tt, chu: String, kq: KetQua, sl: Option<PathBuf>, ng: String, tich: bool, da: Option<String> }
static DS: Mutex<Vec<Muc>> = Mutex::new(vec![]);
static CON: Mutex<Option<Child>> = Mutex::new(None);
static CHAY: AtomicBool = AtomicBool::new(false);
static DUNG: AtomicBool = AtomicBool::new(false);
static DONG: AtomicBool = AtomicBool::new(false);
static TAM_DUNG: AtomicBool = AtomicBool::new(false);
static WAKE_KHOA: Mutex<()> = Mutex::new(());
static WAKE: Condvar = Condvar::new();
static ME_TEP: Mutex<Vec<String>> = Mutex::new(Vec::new());
#[derive(Default)]
struct DongHo { bat: Option<Instant>, nghi_tong: Duration, nghi_bat: Option<Instant> }
impl DongHo {
    fn bat_dau(&mut self) { self.bat = Some(Instant::now()); self.nghi_tong = Duration::ZERO; self.nghi_bat = None; }
    fn bat_dau_nghi(&mut self) { if self.nghi_bat.is_none() { self.nghi_bat = Some(Instant::now()); } }
    fn ket_thuc_nghi(&mut self) { if let Some(t) = self.nghi_bat.take() { self.nghi_tong += t.elapsed(); } }
    fn thoi_gian(&self) -> Duration { self.thoi_gian_den(Instant::now()) }
    fn thoi_gian_den(&self, bay_gio: Instant) -> Duration {
        let bat = self.bat.map_or(Duration::ZERO, |t| bay_gio.saturating_duration_since(t));
        let nghi = self.nghi_tong + self.nghi_bat.map_or(Duration::ZERO, |t| bay_gio.saturating_duration_since(t));
        bat.saturating_sub(nghi)
    }
}
static DONG_HO: Mutex<DongHo> = Mutex::new(DongHo { bat: None, nghi_tong: Duration::ZERO, nghi_bat: None });
static TU_WORD: AtomicBool = AtomicBool::new(false);       // Word goi: tu chay roi tu dong
/// Word se tu goi --ket-qua sau khi mo lai file, nen dung hien bang ket qua o day
static SAU: AtomicBool = AtomicBool::new(false);
/// Co ban moi ma chua hoi duoc vi dang ban
static CHUA_HOI: AtomicBool = AtomicBool::new(false);
/// Nut thu hai trong Word: cong thuc theo mau, co chu
static THEO: AtomicBool = AtomicBool::new(false);
/// Xep ca file theo form (o danh dau trong cua so chinh, nut Format trong Word)
static FORM: AtomicBool = AtomicBool::new(false);
/// Loai format dang chon (vi tri trong Mau::HET)
static MAU: AtomicUsize = AtomicUsize::new(0);
fn mau_chon() -> Mau { Mau::HET[MAU.load(SeqCst)] }
/// Dang tu ve lai bang: bo qua tin bao doi o tich do chinh minh gay ra
static DANG_VE: AtomicBool = AtomicBool::new(false);
/// Nut "Đánh dấu nguồn" trong Word: (ten nguon, nguon cu can doi), chi ghi nguon
static NGUON_WORD: Mutex<Option<(String, String)>> = Mutex::new(None);
/// Cong tac "Ghi nguồn đề": tat thi khong dung toi nguon nao trong file
static NGUON_BAT: AtomicBool = AtomicBool::new(false);
/// Dang hien the bao ban moi
static CO_MOI: AtomicBool = AtomicBool::new(false);
/// Dong dang mo chi tiet, dong co chuot tren nut "Mở trong Word". -1: khong co
static CT_DONG: AtomicIsize = AtomicIsize::new(-1); static NONG: AtomicIsize = AtomicIsize::new(-1);
/// Cho cua tung phan va dieu kien da dung de xep
static CHO: Mutex<Option<((i32, i32), Co, BoCuc)>> = Mutex::new(None);
// so 1 va 2 de danh cho phim Enter, Esc (IsDialogMessageW)
const THEM: usize = 31; const XOA: usize = 32; const SL: usize = 3; const SUA: usize = 4; const BANG: usize = 5; const CT: usize = 6; const TT: usize = 7; const CN: usize = 9; const FM: usize = 10; const NG: usize = 11; const NL: usize = 12; const MO: usize = 13; const TH: usize = 14;
const BA: usize = 15; const NC: usize = 16; const TUA: usize = 17; const CHAN: usize = 18; const KEO: usize = 19; const MC: usize = 24; const BL: usize = 25; const XCT: usize = 26; /// ba nut chon loai format: 40, 41, 42
const M1: usize = 40; const M3: usize = 42;
/// Mục menu không trùng mã điều khiển nào: hoàn tác, mở thư mục sao lưu, xuất chẩn đoán, xem trước
const HOAN_TAC: usize = 50; const MO_TM: usize = 51; const XUAT_CD: usize = 52; const XT_NHANH: usize = 53; const XT_FULL: usize = 54; const XT_DUNG: usize = 55;
/// Mục menu cho hàng đợi đang chạy: tạm dừng/tiếp tục và dừng hẳn
const TAM_DUNG_M: usize = 56; const DUNG_HAN_M: usize = 57;
const M_VE: u32 = WM_APP + 1; const M_XONG: u32 = WM_APP + 2; const M_MOI: u32 = WM_APP + 3; const M_TAI: u32 = WM_APP + 4; const M_CAI: u32 = WM_APP + 5; const M_THEO: u32 = WM_APP + 6; const M_XT: u32 = WM_APP + 7; const M_TIEN: u32 = WM_APP + 8;
/// Gộp nhiều yêu cầu vẽ lại liên tiếp thành một lần: tiến độ công thức có thể bắn rất nhanh
static VE_PENDING: AtomicBool = AtomicBool::new(false);
static TIEN_CHO: AtomicIsize = AtomicIsize::new(-1);
fn xin_ve(h: isize) { if !VE_PENDING.swap(true, SeqCst) { unsafe { PostMessageW(h as HWND, M_VE, 0, 0); } } }
/// Cập nhật riêng dòng đang chạy khi có tiến độ công thức, không dựng lại cả danh sách
fn xin_tien(h: isize, k: usize) { if TIEN_CHO.swap(k as isize, SeqCst) < 0 { unsafe { PostMessageW(h as HWND, M_TIEN, k, 0); } } }
/// Xem truoc trong tien trinh con: ket qua gan nhat va tien trinh dang chay
struct XtKq { f: PathBuf, chu: String }
static XT_KQ: Mutex<Option<XtKq>> = Mutex::new(None);
static XT_CHO: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None);
static XT_YEU: AtomicU64 = AtomicU64::new(0);
static XT_KHOA: Mutex<()> = Mutex::new(());
static XT_CON: Mutex<Option<(u64, Child)>> = Mutex::new(None);
static XT_DANG: AtomicBool = AtomicBool::new(false);
static XT_DAY_DU: AtomicBool = AtomicBool::new(false);
/// Ban moi tren GitHub; ket qua tai ve
static MOI: Mutex<Option<crate::capnhat::Moi>> = Mutex::new(None);
static TAI: Mutex<Option<Result<PathBuf, String>>> = Mutex::new(None);
static DANG_TAI: AtomicBool = AtomicBool::new(false);
/// Ban dang dung qua cu nhung cap nhat khong duoc: cho dung tam trong lan mo nay
static TAM: AtomicBool = AtomicBool::new(false);

// TEN/TAC_GIA/BAO_LOI/KET_QUA/TEP_NGUON duoc re-export tu paths o tren

unsafe fn con(h: HWND, i: usize) -> HWND { GetDlgItem(h, i as i32) }
unsafe fn dat(h: HWND, i: usize, s: &str) { SetWindowTextW(con(h, i), w(s).as_ptr()); }
/// Nhu dat, chu khong doi thi thoi de khoi nhay
unsafe fn dat_moi(h: HWND, i: usize, s: &str) { if doc_o(h, i) != s { dat(h, i, s) } }
unsafe fn hoi(h: HWND, s: &str, k: u32) -> i32 { MessageBoxW(h, w(s).as_ptr(), w(TEN).as_ptr(), k) }

unsafe fn o_chu(b: HWND, dong: usize, cot: i32, s: &str, them: bool) {
    let mut t = w(s); let mut i: LVITEMW = std::mem::zeroed(); i.mask = LVIF_TEXT; i.iItem = dong as i32; i.iSubItem = cot; i.pszText = t.as_mut_ptr();
    SendMessageW(b, if them { LVM_INSERTITEMW } else { LVM_SETITEMTEXTW }, if them { 0 } else { dong }, &i as *const _ as isize);
}
unsafe fn chon(h: HWND) -> Option<usize> { let i = SendMessageW(con(h, BANG), LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize); usize::try_from(i).ok() }

/// File cua nut "Mở trong Word": dong dang chon, danh sach co mot file thi khoi phai chon. File dang sua thi khong
unsafe fn file_mo(h: HWND, i: Option<usize>) -> Option<PathBuf> { let c = i.or(chon(h)); let d = giu(&DS); c.or((d.len() == 1).then_some(0)).and_then(|i| d.get(i)).filter(|m| m.tt != Tt::Dang).map(|m| m.f.clone()) }
unsafe fn mo_word(h: HWND, i: Option<usize>) {
    if XT_DANG.load(SeqCst) { hoi(h, "Đang xem trước file. Hãy đợi xong hoặc chọn Dừng xem trước rồi mở file.", MB_ICONINFORMATION); return; }
    let Some(f) = file_mo(h, i) else { return }; if !f.exists() { hoi(h, &format!("Không thấy file này nữa, có thể đã bị xoá hoặc đổi tên:\n{}", f.display()), MB_ICONWARNING); return; }
    let mo = w("open"); let p = f.to_string_lossy(); let ok = |x| x as isize > 32;
    // khong tim thay Word thi mo bang chuong trinh mac dinh
    if !ok(ShellExecuteW(h, mo.as_ptr(), w("winword.exe").as_ptr(), w(&format!("\"{p}\"")).as_ptr(), null(), SW_SHOWNORMAL)) && !ok(ShellExecuteW(h, mo.as_ptr(), w(&p).as_ptr(), null(), null(), SW_SHOWNORMAL)) { hoi(h, "Không mở được file. Máy này có thể chưa cài Word.", MB_ICONWARNING); }
}
unsafe fn doc_o(h: HWND, i: usize) -> String { let mut b = [0u16; 400]; let n = GetWindowTextW(con(h, i), b.as_mut_ptr(), 400); String::from_utf16_lossy(&b[..n.max(0) as usize]) }
/// (so file dang tich, nguon chung cua chung). Cac file tich ma nguon khac nhau thi None
fn nguon_tich(d: &[Muc]) -> (usize, Option<String>) { let v: Vec<&String> = d.iter().filter(|m| m.tich).map(|m| &m.ng).collect(); (v.len(), v.first().filter(|a| v.iter().all(|b| b == *a)).map(ToString::to_string)) }
/// Nguoi dung go vao o nguon: ghi cho moi file dang tich. File da xong ma nguon khac di thi cho lam lai
unsafe fn go_nguon(h: HWND) {
    if DANG_VE.load(SeqCst) { return; }
    let t = doc_o(h, NG); { let mut d = giu(&DS); let (n, g) = nguon_tich(&d); if n == 0 || g.unwrap_or_default() == t { return; }
        for m in d.iter_mut().filter(|m| m.tich && m.tt != Tt::Dang) { if matches!(m.tt, Tt::Xong | Tt::Luu) && crate::nguon::sach(&t) != m.da.as_deref().unwrap_or("") { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() } m.ng = t.clone() } }
    huy_xem_truoc(); ve(h);
}
/// Nut "Chọn tất cả" / "Bỏ chọn"
unsafe fn tich_het(h: HWND) { { let mut d = giu(&DS); let v = !d.iter().all(|m| m.tich); for m in d.iter_mut() { m.tich = v } } ve(h); if IsWindowEnabled(con(h, NG)) != 0 { SetFocus(con(h, NG)); } }

/// Chu tren nut chinh. n: so file se lam; tam_dung: dang chay ma nguoi dung bat tam dung
fn ten_nut_sua(chay: bool, n: usize, tam_dung: bool) -> String {
    if chay { if tam_dung { "Tiếp tục".into() } else { "Dừng".into() } } else if n > 0 { format!("Sửa {n} file") } else { "Sửa".into() }
}
/// Dong duoi ten chuong trinh. dem: xong, can xem lai, bi loi, dang cho; dang: so file dang chay (0 hoac 1)
fn tom_tat(dem: &[usize; 4], dang: usize, ca: usize, chay: bool, dung: bool, tam_dung: bool) -> String {
    if ca == 0 { return "Chuẩn hoá công thức về MathType Euclid 12".into() }
    let done = dem[0] + dem[1] + dem[2];
    if chay && dung { return "Sẽ dừng sau file đang sửa...".into() }
    if chay && tam_dung {
        if dang > 0 { return "Sẽ tạm dừng sau file đang sửa...".into(); }
        let mut s = format!("Đã tạm dừng — đã xử lý {done}/{ca} file, còn {} file chờ sửa", dem[3]);
        if dem[1] + dem[2] > 0 { s += &format!(" ({} cần xem lại, {} lỗi)", dem[1], dem[2]); }
        return s;
    }
    if !chay && dung && dem[3] > 0 { return format!("Đã dừng — còn {} file chờ sửa", dem[3]) }
    let mut s: Vec<String> = vec![];
    if chay { s.push(format!("Đang sửa file {}/{}", (done + usize::from(dang > 0)).min(ca), ca)) }
    for (n, t) in dem.iter().zip(["xong", "cần xem lại", "bị lỗi", "đang chờ sửa"]) { if *n > 0 { s.push(format!("{n} file {t}")) } }
    s.join(", ")
}
fn danh_thuc() { let _g = giu(&WAKE_KHOA); WAKE.notify_all(); }
fn bat_dau_do() { giu(&DONG_HO).bat_dau(); }
fn bat_dau_nghi() { giu(&DONG_HO).bat_dau_nghi(); }
fn ket_thuc_nghi() { giu(&DONG_HO).ket_thuc_nghi(); }
fn thoi_gian_chay() -> Duration { giu(&DONG_HO).thoi_gian() }
/// true: duoc phep lay file tiep theo; false: dung hoac khong con file cho
fn cho_phep_chay() -> bool {
    loop {
        if DUNG.load(SeqCst) { return false; }
        let con = { let d = giu(&DS); d.iter().any(|m| m.tt == Tt::Cho) };
        if !con { return false; }
        let mut g = giu(&WAKE_KHOA);
        if !TAM_DUNG.load(SeqCst) { return true; }
        bat_dau_nghi();       // chi tinh thoi gian nghi khi worker thuc su vao wait
        while TAM_DUNG.load(SeqCst) && !DUNG.load(SeqCst) { g = WAKE.wait(g).unwrap_or_else(std::sync::PoisonError::into_inner); }
        drop(g);
    }
}
/// Bat lai cong tac nguon: file da lam xong ma nguon go vao chua duoc ghi thi cho lam lai
fn cho_ghi_nguon(d: &mut [Muc]) { for m in d.iter_mut().filter(|m| matches!(m.tt, Tt::Xong | Tt::Luu) && !m.ng.is_empty() && crate::nguon::sach(&m.ng) != m.da.as_deref().unwrap_or("")) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() } }

/// Bam trung cho nao tren mot dong. x, rong: don vi 96 dpi
#[derive(PartialEq, Debug)]
enum Vung { Tich, Nut, Dong }
const NUT_MO: i32 = 124;
fn vung(x: i32, rong: i32, nguon: bool) -> Vung { if nguon && x < 44 { Vung::Tich } else if x >= rong - 10 - NUT_MO && x < rong - 10 { Vung::Nut } else { Vung::Dong } }
unsafe fn o_dong(b: HWND, i: usize) -> RECT { let mut r: RECT = std::mem::zeroed(); r.left = LVIR_BOUNDS as i32; SendMessageW(b, LVM_GETITEMRECT, i, &mut r as *mut _ as isize); r }
/// Mo hoac dong chi tiet cua mot file
unsafe fn doi_chi_tiet(h: HWND, i: isize) {
    let mo = CT_DONG.load(SeqCst) != i; CT_DONG.store(if mo { i } else { -1 }, SeqCst); ve(h);
    if i >= 0 { SendMessageW(con(h, BANG), LVM_ENSUREVISIBLE, i as usize, 0); if mo { tu_dong_xem_truoc(h, i as usize); } }
}
/// Bam chuot vao danh sach
unsafe fn bam_dong(h: HWND, i: isize, p: POINT) {
    let Ok(k) = usize::try_from(i) else { return }; let b = con(h, BANG); let r = o_dong(b, k);
    match vung(ve::dv(p.x - r.left), ve::dv(r.right - r.left), NGUON_BAT.load(SeqCst)) {
        // cho Windows tu nhan la o tich thi no da doi roi
        Vung::Tich => { let mut t: LVHITTESTINFO = std::mem::zeroed(); t.pt = p; SendMessageW(b, LVM_HITTEST, 0, &mut t as *mut _ as isize); if t.flags & LVHT_ONITEMSTATEICON != LVHT_ONITEMSTATEICON { if let Some(m) = giu(&DS).get_mut(k) { m.tich = !m.tich } ve(h) } }
        Vung::Nut => mo_word(h, Some(k)), Vung::Dong => doi_chi_tiet(h, i) }
}
struct DongVe { ten: String, tt: Tt, cau: String, ng: String, tich: bool, cuoi: bool }
unsafe fn lay_dong(i: usize) -> Option<DongVe> {
    // nhan chay ngam chi giu DS trong choc lat
    let d = (0..20).find_map(|_| DS.try_lock().ok().or_else(|| { std::thread::sleep(std::time::Duration::from_millis(1)); None }))?;
    let m = d.get(i)?;
    Some(DongVe { ten: m.f.file_name().unwrap_or_default().to_string_lossy().to_string(), tt: m.tt, cau: m.chu.clone(), ng: crate::nguon::sach(&m.ng), tich: m.tich, cuoi: i + 1 == d.len() })
}
unsafe fn ve_nut_mo(g: &But, nut: &RECT, duoc: bool, nong: bool, nen: COLORREF, hdc: HDC) {
    g.the(nut, px(17), if duoc && nong { ve::tron_mau(nen, mau(M::Chinh), 14) } else { nen });
    chu(hdc, F::Nho, "Mở trong Word", nut, mau(if duoc { M::Chu } else { M::Tat }), DT_CENTER);
}
fn trang_thai(tt: Tt) -> (M, Option<u8>) { match tt { Tt::Cho => (M::Phu, None), Tt::Dang => (M::Chinh, None), Tt::Xong => (M::Xong, Some(0)), Tt::Luu => (M::Xem, Some(1)), Tt::Loi => (M::Loi, Some(2)) } }
/// Ve mot dong cua danh sach: o tich, ten file, trang thai, nut "Mở trong Word"
unsafe fn ve_dong(h: HWND, k: &NMCUSTOMDRAW) {
    let i = k.dwItemSpec; let b = k.hdr.hwndFrom; let r = o_dong(b, i); FillRect(k.hdc, &r, ve::choi(M::The));
    let Some(m) = lay_dong(i) else { xin_ve(h as isize); return };
    let DongVe { ten, tt, cau, ng, tich, cuoi } = m;
    let bat = NGUON_BAT.load(SeqCst); let v = V { x: ve::dv(r.left), y: ve::dv(r.top), r: ve::dv(r.right - r.left), c: ve::DONG }; let (y, day) = (r.top, r.bottom); let g = But::moi(k.hdc); let mo = CT_DONG.load(SeqCst) == i as isize;
    let co_chu = GetFocus() == b && SendMessageW(b, WM_QUERYUISTATE, 0, 0) as u32 & UISF_HIDEFOCUS == 0 && SendMessageW(b, LVM_GETITEMSTATE, i, LVIS_FOCUSED as isize) != 0; let khung = RECT { left: r.left + px(2), top: y + px(3), right: r.right - px(2), bottom: day - px(3) };
    if mo { g.the(&khung, px(14), mau(M::Nen)) }
    if co_chu { g.vien(&khung, px(14), mau(M::Chinh), px(2)) }
    let mut x = px(v.x + 14); if bat { let c = px(22); let o = RECT { left: x, top: (y + day - c) / 2, right: x + c, bottom: (y + day - c) / 2 + c }; g.tich(&o, tich); x += px(34) }
    let phai = r.right - px(10 + NUT_MO); let nut = RECT { left: phai, top: (y + day - px(34)) / 2, right: r.right - px(10), bottom: (y + day - px(34)) / 2 + px(34) }; let duoc = tt != Tt::Dang; let nen = mau(if mo { M::The } else { M::Nen });
    ve_nut_mo(&g, &nut, duoc, NONG.load(SeqCst) == i as isize, nen, k.hdc);
    chu(k.hdc, F::Ten, &ten, &RECT { left: x, top: y + px(10), right: phai - px(12), bottom: y + px(32) }, mau(M::Chu), DT_LEFT);
    let (c, dau) = trang_thai(tt); if let Some(l) = dau { g.dau(x, y + px(36), px(14), l, mau(c)); x += px(20) }
    let cau = if bat && !ng.is_empty() { format!("{cau}  ·  Nguồn: {ng}") } else { cau }; chu(k.hdc, F::Nho, &cau, &RECT { left: x, top: y + px(33), right: phai - px(12), bottom: y + px(53) }, mau(c), DT_LEFT);
    if !cuoi && !mo && CT_DONG.load(SeqCst) != i as isize + 1 { let q = RECT { left: r.left + px(14), top: day - 1, right: r.right - px(14), bottom: day }; let s = CreateSolidBrush(mau(M::Ke)); FillRect(k.hdc, &q, s); DeleteObject(s); }
}
struct NutVe<'a> { i: usize, o: HWND, r: RECT, rong: i32, cao: i32, t: String, tat: bool, nong: bool, an: bool, khung: bool, trong: bool, g: &'a But, dc: HDC }
impl NutVe<'_> {
    fn dam(&self, c: COLORREF) -> COLORREF { if self.tat { c } else { ve::tron_mau(c, mau(M::Chu), if self.an { 16 } else if self.nong { 7 } else { 0 }) } }
    fn the(&self) -> bool { matches!(self.i, CN | TH | FM | NC | M1..=M3) || self.i == THEM && self.trong }
    unsafe fn ve_chon(&self) {
        let (i, o, r, rong, cao, g, dc, t) = (self.i, self.o, &self.r, self.rong, self.cao, self.g, self.dc, self.t.as_str());
        let bat = SendMessageW(o, BM_GETCHECK, 0, 0) == 1; if self.khung { g.vien(r, px(14), mau(M::Chinh), px(2)) }
        let (sw, sh) = (px(46), px(26)); let s = RECT { left: rong - px(12) - sw, top: (cao - sh) / 2, right: rong - px(12), bottom: (cao - sh) / 2 + sh }; g.cong_tac(&s, bat, !self.tat);
        let hai = cao >= px(50); let q = |a: i32, b: i32| RECT { left: px(12), top: a, right: s.left - px(12), bottom: b };
        chu(dc, F::Ten, t, &if hai { q(px(8), px(30)) } else { q(0, cao) }, mau(if self.tat { M::Phu } else { M::Chu }), DT_LEFT);
        if hai { chu(dc, F::Nho, if i == FM { "Đọc thẻ [TN], [DS], [TLN], [TL] sau chữ \"Câu 1:\"" } else { "Ghi tên đề vào đầu mỗi câu của các file bạn tích" }, &q(px(30), px(50)), mau(M::Phu), DT_LEFT) }
        if i == FM { let q = RECT { left: px(12), top: cao - 1, right: rong - px(12), bottom: cao }; let s = CreateSolidBrush(mau(M::Ke)); FillRect(dc, &q, s); DeleteObject(s); }
    }
    unsafe fn ve_thuong(&self) {
        let (i, o, r, rong, cao, g, dc, t) = (self.i, self.o, &self.r, self.rong, self.cao, self.g, self.dc, self.t.as_str());
        let chinh = i == SUA && !CHAY.load(SeqCst) || i == THEM && self.trong || matches!(i, M1..=M3) && SendMessageW(o, BM_GETCHECK, 0, 0) == 1;
        let (nen, c) = if self.tat { (mau(M::Ke), mau(M::Phu)) } else if chinh { (mau(M::Chinh), mau(M::TrenChinh)) } else { (mau(if self.the() { M::Nen } else { M::The }), mau(match i { SUA => M::Loi, CN => M::Chinh, _ => M::Chu })) };
        g.the(r, cao / 2, self.dam(nen)); if self.khung { let l = px(3); g.vien(&if chinh { RECT { left: l, top: l, right: rong - l, bottom: cao - l } } else { *r }, cao / 2, mau(if chinh { M::TrenChinh } else { M::Chinh }), px(2)) }
        if i == BA { for d in [-6, 0, 6] { let k = px(4); let (x, y) = ((rong - k) / 2, cao / 2 + px(d) - k / 2); g.the(&RECT { left: x, top: y, right: x + k, bottom: y + k }, k, c) } } else { chu(dc, if i == SUA { F::Lon } else { F::Nut }, t, r, c, DT_CENTER) }
    }
}
/// Ve nut va cong tac. Ve vao anh tam roi chep mot lan cho khoi nhay
unsafe fn ve_nut(h: HWND, k: &NMCUSTOMDRAW) {
    let i = k.hdr.idFrom; let o = k.hdr.hwndFrom; let mut r: RECT = std::mem::zeroed(); GetClientRect(o, &mut r); let (rong, cao) = (r.right, r.bottom); if rong <= 0 || cao <= 0 { return; }
    let dc = CreateCompatibleDC(k.hdc); let anh = CreateCompatibleBitmap(k.hdc, rong, cao); let cu = SelectObject(dc, anh);
    let co = |x: u32| k.uItemState & x != 0; let (tat, nong, an) = (IsWindowEnabled(o) == 0, co(CDIS_HOT), co(CDIS_SELECTED)); let khung = co(CDIS_FOCUS) && SendMessageW(o, WM_QUERYUISTATE, 0, 0) as u32 & UISF_HIDEFOCUS == 0; let trong = giu(&DS).is_empty(); let t = doc_o(h, i);
    let g = But::moi(dc); let n = NutVe { i, o, r, rong, cao, t, tat, nong, an, khung, trong, g: &g, dc };
    FillRect(dc, &r, ve::choi(if n.the() { M::The } else { M::Nen }));
    if matches!(i, FM | NC) { n.ve_chon(); } else { n.ve_thuong(); }
    drop(n); drop(g);
    BitBlt(k.hdc, 0, 0, rong, cao, dc, 0, 0, SRCCOPY); SelectObject(dc, cu); DeleteObject(anh); DeleteDC(dc);
}
/// Nen cua so: cac the trang bo goc va o go nguon
unsafe fn ve_nen(h: HWND) {
    let mut p: PAINTSTRUCT = std::mem::zeroed(); let man = BeginPaint(h, &mut p); let mut r: RECT = std::mem::zeroed(); GetClientRect(h, &mut r); let dc = CreateCompatibleDC(man); let anh = CreateCompatibleBitmap(man, r.right.max(1), r.bottom.max(1)); let cu = SelectObject(dc, anh); FillRect(dc, &r, ve::choi(M::Nen));
    if let Some((_, _, b)) = &*giu(&CHO) {
        let g = But::moi(dc);
        for x in [b.moi, b.ds, b.ct, b.tuy] { if x.co() { g.the(&x.px(), px(20), mau(M::The)) } }
        g.logo(&b.logo.px(), false);
        if b.logo_to.co() { g.logo(&b.logo_to.px(), true) }
        if b.ng.co() {
            g.the(&b.ng.px(), px(12), mau(M::Nen));
            if GetFocus() == con(h, NG) { g.vien(&b.ng.px(), px(12), mau(M::Chinh), px(2)) }
        }
    }
    BitBlt(man, 0, 0, r.right, r.bottom, dc, 0, 0, SRCCOPY); SelectObject(dc, cu); DeleteObject(anh); DeleteDC(dc); EndPaint(h, &p);
}
/// Menu ba cham (dong: None) va menu chuot phai tren mot file
unsafe fn menu(h: HWND, dong: Option<usize>, x: i32, y: i32, k: u32) {
    let m = CreatePopupMenu(); let them = |i: usize, s: &str, duoc: bool| { AppendMenuW(m, MF_STRING | if duoc { 0 } else { MF_GRAYED }, i, w(s).as_ptr()); }; let ke = || { AppendMenuW(m, MF_SEPARATOR, 0, null()); };
    let mo_duoc = file_mo(h, None).is_some() && !XT_DANG.load(SeqCst) && !XT_DAY_DU.load(SeqCst); let xt_duoc = !CHAY.load(SeqCst) && !XT_DANG.load(SeqCst); let form_bat = FORM.load(SeqCst);
    let (sl, co, ht, tm, xt_row) = { let d = giu(&DS); let muc = dong.and_then(|i| d.get(i));
        let ht = muc.is_some_and(|m| !CHAY.load(SeqCst) && !XT_DANG.load(SeqCst) && m.tt != Tt::Dang && !crate::taicho::ds_sao_luu(&m.f).is_empty());
        let tm = muc.is_some_and(|m| crate::taicho::thu_muc(&m.f).is_dir());
        let xt = xt_duoc && muc.is_some_and(|m| m.tt != Tt::Dang);
        (d.iter().any(|m| m.sl.is_some()), !d.is_empty(), ht, tm, xt) };
    them(MO, "Mở trong Word", mo_duoc);
    if XT_DANG.load(SeqCst) { them(XT_DUNG, "Dừng xem trước", true); }
    if CHAY.load(SeqCst) && !TU_WORD.load(SeqCst) {
        let tam = TAM_DUNG.load(SeqCst); let cho = !DUNG.load(SeqCst);
        them(TAM_DUNG_M, if tam { "Tiếp tục" } else { "Tạm dừng sau file này" }, cho);
        them(DUNG_HAN_M, "Dừng hẳn", cho); ke();
    }
    if let Some(i) = dong {
        them(XCT, if CT_DONG.load(SeqCst) == i as isize { "Ẩn chi tiết" } else { "Xem chi tiết" }, true);
        them(SL, "Mở bản sao lưu", sl);
        them(HOAN_TAC, "Hoàn tác bản gần nhất", ht);
        them(MO_TM, "Mở thư mục sao lưu", tm);
        ke(); them(XT_NHANH, "Xem trước nhanh", xt_row); them(XT_FULL, "Xem trước đầy đủ (format)", xt_row && form_bat);
        ke(); them(XUAT_CD, "Xuất file chẩn đoán", true); them(BL, "Báo lỗi qua Facebook", true);
    } else {
        let xt_file = xt_duoc && mo_duoc;
        them(XOA, "Xoá danh sách", co && !CHAY.load(SeqCst) && !XT_DANG.load(SeqCst)); ke();
        them(XT_NHANH, "Xem trước nhanh", xt_file); them(XT_FULL, "Xem trước đầy đủ (format)", xt_file && form_bat);
        ke(); them(XUAT_CD, "Xuất file chẩn đoán", true); them(BL, "Báo lỗi qua Facebook", true); ke();
        them(0, &format!("{TEN} v{}", crate::caidat::BAN), false); them(0, &format!("Tác giả: {TAC_GIA}"), false)
    }
    TrackPopupMenu(m, k | TPM_RIGHTBUTTON, x, y, 0, h, null()); DestroyMenu(m);
}

fn chu_chi_tiet(m: &Muc) -> String {
    let mut s = format!("{}\r\n{}", m.f.display(), m.kq.chu());
    if let Some(x) = xt_hien(&m.f) { s.push_str("\r\n\r\n"); s.push_str(&x); }
    s
}
/// Cap nhat rieng mot dong khi tien do cong thuc thay doi (khong dung lai ca danh sach)
unsafe fn ve_tien(h: HWND, k: usize) {
    let b = con(h, BANG); let chu = { let d = giu(&DS); d.get(k).map(|m| m.chu.clone()) };
    if let Some(chu) = chu { o_chu(b, k, 2, &chu, false); let mut r = o_dong(b, k); InvalidateRect(b, &mut r, 0); }
}
/// Ve lai bang, chi tiet va cac nut theo DS
unsafe fn ve(h: HWND) {
    let b = con(h, BANG); let chay = CHAY.load(SeqCst); let c = usize::try_from(CT_DONG.load(SeqCst)).ok().filter(|&i| i < giu(&DS).len()); if c.is_none() { CT_DONG.store(-1, SeqCst) }
    // o go nguon: cho cac file dang tich
    let ((n, g), ca) = { let d = giu(&DS); (nguon_tich(&d), d.len()) }; let nhan = if ca == 0 { "Thêm file trước, rồi tích vào các đề cùng nguồn".to_string() } else if n == 0 { "Tích vào các đề cùng nguồn ở danh sách trên rồi gõ ở đây".to_string() } else { format!("Nguồn cho {n} file đã tích:") };
    let goi = if n == 0 { "" } else if g.is_none() { "Các file đang tích có nguồn khác nhau, gõ vào đây để đổi hết" } else { "Ví dụ: GK2 25-26 THPT Duy Tân (để trống: không ghi nguồn)" };
    DANG_VE.store(true, SeqCst);
    let ng = g.unwrap_or_default();
    if doc_o(h, NL) != nhan { dat(h, NL, &nhan) }
    if doc_o(h, NG) != ng { dat(h, NG, &ng) }
    SendMessageW(con(h, NG), EM_SETCUEBANNER, 1, w(goi).as_ptr() as isize); EnableWindow(con(h, NG), (!chay && n > 0) as i32);
    dat_moi(h, TH, if ca > 0 && n == ca { "Bỏ chọn" } else { "Chọn tất cả" }); EnableWindow(con(h, NC), !chay as i32); EnableWindow(con(h, TH), (!chay && ca > 0) as i32);
    let (dong, ct, dem, dang) = { let d = giu(&DS); (
        d.iter().map(|m| (m.f.file_name().unwrap_or_default().to_string_lossy().to_string(), crate::nguon::sach(&m.ng), m.chu.clone(), m.tich)).collect::<Vec<_>>(),
        c.and_then(|i| d.get(i)).map(chu_chi_tiet),
        [Tt::Xong, Tt::Luu, Tt::Loi, Tt::Cho].map(|t| d.iter().filter(|m| m.tt == t).count()),
        d.iter().filter(|m| m.tt == Tt::Dang).count()) };
    while SendMessageW(b, LVM_GETITEMCOUNT, 0, 0) as usize > dong.len() { SendMessageW(b, LVM_DELETEITEM, dong.len(), 0); }
    for (i, (a, g, t, tich)) in dong.iter().enumerate() { if i >= SendMessageW(b, LVM_GETITEMCOUNT, 0, 0) as usize { o_chu(b, i, 0, a, true) } o_chu(b, i, 0, a, false); o_chu(b, i, 1, if g.is_empty() { "" } else { g }, false); o_chu(b, i, 2, t, false);
        let (moi, cu) = ((*tich as u32 + 1) << 12, SendMessageW(b, LVM_GETITEMSTATE, i, LVIS_STATEIMAGEMASK as isize) as u32); if moi != cu { let mut k: LVITEMW = std::mem::zeroed(); k.stateMask = LVIS_STATEIMAGEMASK; k.state = moi; SendMessageW(b, LVM_SETITEMSTATE, i, &k as *const _ as isize); } }
    DANG_VE.store(false, SeqCst);
    InvalidateRect(b, null(), 0);
    let ct = ct.unwrap_or_default().replace("\r\n", "\n").replace('\n', "\r\n");
    let mut cu = vec![0u16; 1 << 16]; let n = GetWindowTextW(con(h, CT), cu.as_mut_ptr(), cu.len() as i32) as usize; if String::from_utf16_lossy(&cu[..n]) != ct { dat(h, CT, &ct); cuon_ct(h) }
    let tam = TAM_DUNG.load(SeqCst);
    dat_moi(h, TT, &tom_tat(&dem, dang, dong.len(), chay, DUNG.load(SeqCst), tam)); dat_moi(h, SUA, &ten_nut_sua(chay, dem[2] + dem[3], tam)); dat_moi(h, KEO, if dong.is_empty() { "Kéo file Word (.docx) hoặc thư mục vào đây" } else { "Kéo thêm file Word hoặc cả thư mục vào đây" });
    EnableWindow(con(h, FM), !chay as i32); for i in M1..=M3 { EnableWindow(con(h, i), !chay as i32); }
    EnableWindow(con(h, SUA), if chay { !DUNG.load(SeqCst) } else { dem[2] + dem[3] > 0 && !XT_DAY_DU.load(SeqCst) } as i32); xep(h, false);
}

fn khoa_tep(p: &Path) -> String { p.to_string_lossy().to_lowercase() }
fn them(h: HWND, v: Vec<PathBuf>) {
    let (mut ds, mut la) = (vec![], vec![]);
    for p in &v { let n = ds.len(); gom(p, &mut ds); if ds.len() == n { la.push(p.file_name().unwrap_or_default().to_string_lossy().to_string()) } }
    let mut them_vao: Vec<String> = vec![];
    { let mut d = giu(&DS); let mut co: HashSet<String> = d.iter().map(|m| khoa_tep(&m.f)).collect();
      for f in ds {
        let f = std::path::absolute(&f).unwrap_or(f); let k = khoa_tep(&f);
        if co.insert(k.clone()) { d.push(Muc { f, tt: Tt::Cho, chu: "Chờ sửa".into(), kq: KetQua::default(), sl: None, ng: String::new(), tich: false, da: None }); them_vao.push(k) }
        else if let Some(m) = d.iter_mut().find(|m| khoa_tep(&m.f) == k && m.tt != Tt::Dang) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into(); m.kq = KetQua::default(); them_vao.push(k) }       // keo lai file da lam thi lam lai
      }
      if let [m] = &mut d[..] { m.tich = true } }       // chi mot file thi khoi phai tich
    if CHAY.load(SeqCst) { let mut tep = giu(&ME_TEP); for k in them_vao { if !tep.contains(&k) { tep.push(k) } } }
    unsafe { huy_xem_truoc(); ve(h); if !la.is_empty() { hoi(h, &format!("Chỉ nhận file .docx. Không thêm được:\n{}\n\nFile .doc cũ: mở bằng Word rồi lưu lại thành .docx.", la.iter().take(10).cloned().collect::<Vec<_>>().join("\n")), MB_ICONWARNING); } }
}

/// bat: cong tac "Ghi nguồn đề", tat thi khong dung toi nguon trong file; nguon: go trong cua so chinh; da: nguon chinh app da ghi vao file lan truoc, go khac di thi doi dung nguon do
fn nguon_lenh_voi(bat: bool, nguon: &str, da: Option<&str>, chi: bool) -> Vec<String> {
    let s = |x: &str| x.to_string(); if let Some((t, cu)) = &*giu(&NGUON_WORD) {
        let mut v = vec![]; if chi { v.push(s("--chi-nguon")); } v.push(s("--nguon")); v.push(t.clone());
        if !cu.is_empty() { v.push(s("--doi-nguon")); v.push(cu.clone()) } return v;
    }
    if !bat { return vec![]; }
    match da { Some(x) if x != nguon => vec![s("--nguon"), s(nguon), s("--doi-nguon"), s(x)], _ if nguon.is_empty() => vec![], _ => vec![s("--nguon"), s(nguon)] }
}
fn nguon_lenh(bat: bool, nguon: &str, da: Option<&str>) -> Vec<String> { nguon_lenh_voi(bat, nguon, da, true) }
fn nguon_xem_lenh(bat: bool, nguon: &str, da: Option<&str>) -> Vec<String> { nguon_lenh_voi(bat, nguon, da, false) }
/// Dong dang chon, hoac dong duy nhat
unsafe fn dong_chon(h: HWND) -> Option<usize> { chon(h).or_else(|| (giu(&DS).len() == 1).then_some(0)) }
fn tham_xem_truoc(day_du: bool, mau: Option<Mau>, nguon: &str, da: Option<&str>) -> Vec<String> {
    let mut v = vec!["--xem-truoc".to_string(), "--json".to_string()];
    if day_du { if let Some(m) = mau { v.push("--format".into()); v.push(m.ma().into()); } }
    else if THEO.load(SeqCst) { v.push("--theo".into()); }
    v.extend(nguon_xem_lenh(NGUON_BAT.load(SeqCst), nguon, da)); v
}
/// Xoa file tam cua tien trinh xem truoc bi dung (ten theo pid, khong dong den tien trinh khac)
fn don_tam_xem_truoc(pid: u32) {
    let t = std::env::temp_dir();
    let _ = std::fs::remove_file(t.join(format!("mtn_form_{pid}.docx")));
    let _ = std::fs::remove_file(t.join(format!("mtn_dot_{pid}.txt")));
}
/// Huy tien trinh xem truoc dang chay va bo ket qua cu
unsafe fn huy_xem_truoc() {
    let _k = giu(&XT_KHOA);
    XT_YEU.fetch_add(1, SeqCst); XT_DANG.store(false, SeqCst); XT_DAY_DU.store(false, SeqCst);
    *giu(&XT_CHO) = None; *giu(&XT_KQ) = None;
    if let Some((_, mut c)) = giu(&XT_CON).take() { let pid = c.id(); let _ = c.kill(); let _ = c.wait(); don_tam_xem_truoc(pid); }
}
/// Chu xem truoc gan voi file dang hien trong o chi tiet (ket qua hoac dang chay)
fn xt_hien(f: &Path) -> Option<String> {
    if let Some(x) = giu(&XT_KQ).as_ref().filter(|x| x.f == f) { return Some(x.chu.clone()); }
    giu(&XT_CHO).as_ref().filter(|x| x.0 == f).map(|x| if x.1 { "Đang xem trước đầy đủ (format)...".into() } else { "Đang xem trước nhanh...".into() })
}
fn xt_ket(f: PathBuf, day_du: bool, chu: String) {
    XT_DANG.store(false, SeqCst); if day_du { XT_DAY_DU.store(false, SeqCst); }
    *giu(&XT_CHO) = None; *giu(&XT_KQ) = Some(XtKq { f, chu });
}
/// Doc stdout cua tien trinh --xem-truoc --json; tach rieng de test khong can tien trinh
fn chu_ket_qua_xem(s: &str, ma: i32) -> String {
    match serde_json::from_str::<serde_json::Value>(s) { Ok(v) => crate::xemtruoc::chu_json(&v), Err(_) => format!("Không đọc được kết quả xem trước (mã thoát {ma}).") }
}
/// Chay tien trinh con --xem-truoc --json; tre: debounce khi chon dong
fn xem_truoc_chay(h: isize, f: PathBuf, tham: Vec<String>, yeu: u64, day_du: bool, tre: bool) {
    if tre { std::thread::sleep(std::time::Duration::from_millis(120)); }
    let mut out = {
        let _k = giu(&XT_KHOA);
        if yeu != XT_YEU.load(SeqCst) { return; }
        let mo = |tham: &[String], f: &Path| -> Result<(Child, std::process::ChildStdout), String> {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let mut c = Command::new(exe).args(tham).arg(f).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| format!("không chạy được xem trước: {e}"))?;
            let o = c.stdout.take().ok_or_else(|| "không đọc được kết quả xem trước".to_string())?; Ok((c, o))
        };
        match mo(&tham, &f) {
            Ok((c, o)) => { *giu(&XT_CON) = Some((yeu, c)); o }
            Err(e) => { xt_ket(f, day_du, e); drop(_k); unsafe { PostMessageW(h as HWND, M_XT, 0, 0); } return; }
        }
    };
    let mut s = String::new(); let doc = out.read_to_string(&mut s);
    let _k = giu(&XT_KHOA);
    if yeu != XT_YEU.load(SeqCst) { return; }
    let Some(mut c) = ({ let mut g = giu(&XT_CON); if g.as_ref().is_some_and(|x| x.0 == yeu) { g.take().map(|x| x.1) } else { None } }) else { return };
    let pid = c.id(); let ma = c.wait().ok().and_then(|x| x.code()).unwrap_or(-1); don_tam_xem_truoc(pid);
    let chu = match doc {
        Err(e) => format!("Không đọc được kết quả xem trước: {e}"),
        Ok(_) => chu_ket_qua_xem(&s, ma),
    };
    xt_ket(f, day_du, chu); drop(_k);
    unsafe { PostMessageW(h as HWND, M_XT, 0, 0); }
}
/// Bat dau xem truoc file o dong i. tre: tu dong khi mo chi tiet (co debounce)
unsafe fn bat_xem_truoc(h: HWND, i: usize, day_du: bool, tre: bool) {
    if CHAY.load(SeqCst) || XT_DAY_DU.load(SeqCst) || (day_du && !FORM.load(SeqCst)) { return; }
    let (f, nguon, da, tt) = { let d = giu(&DS); match d.get(i) { Some(m) => (m.f.clone(), crate::nguon::sach(&m.ng), m.da.clone(), m.tt), None => return } };
    if tt == Tt::Dang { return; }
    huy_xem_truoc();
    let (tham, yeu) = { let _k = giu(&XT_KHOA);
        let y = XT_YEU.fetch_add(1, SeqCst) + 1;
        *giu(&XT_CHO) = Some((f.clone(), day_du)); XT_DANG.store(true, SeqCst); XT_DAY_DU.store(day_du, SeqCst);
        (tham_xem_truoc(day_du, day_du.then(mau_chon), &nguon, da.as_deref()), y) };
    if !tre {
        CT_DONG.store(i as isize, SeqCst);
        let mut st: LVITEMW = std::mem::zeroed(); st.stateMask = LVIS_SELECTED | LVIS_FOCUSED; st.state = st.stateMask; SendMessageW(con(h, BANG), LVM_SETITEMSTATE, i, &st as *const _ as isize);
    }
    ve(h);
    let h = h as isize;
    std::thread::spawn(move || xem_truoc_chay(h, f, tham, yeu, day_du, tre));
}
/// Tu dong xem truoc nhanh khi mo chi tiet mot file dang cho sua
unsafe fn tu_dong_xem_truoc(h: HWND, i: usize) {
    let (cho_sua, da_co) = { let d = giu(&DS); let Some(m) = d.get(i) else { return };
        let da_co = giu(&XT_KQ).as_ref().is_some_and(|x| x.f == m.f) || giu(&XT_CHO).as_ref().is_some_and(|x| x.0 == m.f);
        (m.tt == Tt::Cho, da_co) };
    if cho_sua && !da_co && !CHAY.load(SeqCst) && !XT_DAY_DU.load(SeqCst) { bat_xem_truoc(h, i, false, true); }
}

/// Chay mot file, doc loi in ra tung dong. Tra ve ma ket thuc
fn chay_mot(h: isize, k: usize, f: &Path) -> Result<i32, String> {
    let (nguon, da) = { let d = giu(&DS); (crate::nguon::sach(&d[k].ng), d[k].da.clone()) };
    let mut c = Command::new(std::env::current_exe().map_err(|e| e.to_string())?).env(crate::ketqua::BIEN, "1").arg("--sua").args(THEO.load(SeqCst).then_some("--theo")).args(if FORM.load(SeqCst) { vec!["--format", mau_chon().ma()] } else { vec![] }).args(nguon_lenh(NGUON_BAT.load(SeqCst), &nguon, da.as_deref())).arg(f).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
    let o = c.stdout.take().unwrap(); *giu(&CON) = Some(c);
    for l in BufReader::new(o).split(b'\n') {
        let Ok(l) = l else { break }; let l = String::from_utf8_lossy(&l); if l.trim().is_empty() { continue; } let t = Tin::doc(&l);
        let tien = matches!(t, Tin::Tien(_) | Tin::TienDo { .. });
        { let mut d = giu(&DS); let m = &mut d[k]; match &t {
            Tin::Tien(s) => m.chu = s.clone(), Tin::TienDo { xong, tong } => m.chu = format!("Đang sửa: {xong}/{tong} công thức"),
            Tin::SaoLuu(p) => { m.sl.get_or_insert(p.into()); }
            Tin::Nguon(Viec::Ghi | Viec::Doi, s) => { m.da = Some(nguon.clone()); m.chu = s.clone() } Tin::Nguon(Viec::Xoa, s) => { m.da = None; m.chu = s.clone() }
            Tin::Chinh(s) | Tin::KhongGi(s) => m.chu = s.clone(), _ => {} }
            if !tien { m.kq.0.push(t) } }
        if tien { xin_tien(h, k); } else { xin_ve(h); }
    }
    let mut c = giu(&CON).take().ok_or("đã dừng")?; Ok(c.wait().map_err(|e| e.to_string())?.code().unwrap_or(-1))
}
unsafe fn tam_dung_gan(h: HWND) {
    if CHAY.load(SeqCst) && !TAM_DUNG.swap(true, SeqCst) { ve(h); }
}
unsafe fn tiep_tuc(h: HWND) {
    if CHAY.load(SeqCst) {
        let _k = giu(&WAKE_KHOA); TAM_DUNG.store(false, SeqCst); ket_thuc_nghi(); WAKE.notify_all(); drop(_k); ve(h);
    }
}
unsafe fn dung_han(h: HWND) {
    if CHAY.load(SeqCst) {
        let _k = giu(&WAKE_KHOA); TAM_DUNG.store(false, SeqCst); DUNG.store(true, SeqCst); ket_thuc_nghi(); WAKE.notify_all(); drop(_k); ve(h);
    }
}
fn bat_dau(h: HWND) {
    if CHAY.swap(true, SeqCst) { return; }
    unsafe { huy_xem_truoc(); }
    DUNG.store(false, SeqCst); TAM_DUNG.store(false, SeqCst); DONG.store(false, SeqCst);
    bat_dau_do();
    let ds_tep: Vec<String> = { let d = giu(&DS); d.iter().filter(|m| m.tt == Tt::Cho || m.tt == Tt::Loi).map(|m| khoa_tep(&m.f)).collect() };
    *giu(&ME_TEP) = ds_tep;
    for m in giu(&DS).iter_mut().filter(|m| m.tt == Tt::Loi) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() }
    unsafe { ve(h) } let h = h as isize;
    std::thread::spawn(move || { lam_het(h, chay_mot); TAM_DUNG.store(false, SeqCst); CHAY.store(false, SeqCst); unsafe { PostMessageW(h as HWND, M_XONG, 0, 0); } });
}
/// Lam lan luot tung file dang cho; tam dung chi co hieu luc giua cac file (het file cho thi thoat)
fn lam_het(h: isize, chay: impl Fn(isize, usize, &Path) -> Result<i32, String>) {
    loop {
        if !cho_phep_chay() { break; }
        let Some((k, f)) = ({ let mut d = giu(&DS); d.iter_mut().enumerate().find(|(_, m)| m.tt == Tt::Cho).map(|(k, m)| { m.tt = Tt::Dang; m.chu = "Đang đọc file...".into(); m.kq = KetQua::default(); m.sl = None; (k, m.f.clone()) }) }) else { break };
        xin_ve(h);
        let r = crate::an_toan(|| chay(h, k, &f)); if r.is_err() { if let Some(mut c) = giu(&CON).take() { let _ = c.kill(); let _ = c.wait(); } }
        { let mut d = giu(&DS); let m = &mut d[k]; match r {
            Ok(n @ (0 | 1)) => { m.tt = if n == 0 { Tt::Xong } else { Tt::Luu }; m.chu = m.kq.cot(Some(n)) }
            r => { m.tt = Tt::Loi; m.chu = m.kq.cot(None); if !m.kq.0.iter().any(|t| matches!(t, Tin::Loi(_))) { if !DUNG.load(SeqCst) { crate::nhatky::ghi(&format!("{}: dừng giữa chừng, {}", f.file_name().unwrap_or_default().to_string_lossy(), match &r { Ok(n) => format!("mã {n:#x}"), Err(e) => e.to_string() })) } m.kq.0.push(Tin::Dong(format!("Hãy thử lại. Vẫn bị thì bấm \"Báo lỗi qua Facebook\" và gửi kèm file này. Mã lỗi: {}", match r { Ok(n) => n.to_string(), Err(e) => e }))) } }
        } }
        xin_ve(h);
    }
}

/// Tai ban moi o nhan rieng, xong thi bao cua so
fn tai_moi(h: HWND) {
    let Some(m) = giu(&MOI).clone() else { return }; if CHAY.load(SeqCst) || DANG_TAI.swap(true, SeqCst) { return; }
    unsafe { EnableWindow(con(h, CN), 0); dat(h, CN, "Đang tải...") } let h = h as isize;
    std::thread::spawn(move || { let r = crate::capnhat::lay(&m, |a, b| if b > 0 { unsafe { PostMessageW(h as HWND, M_TAI, a * 100 / b, 0); } }); *giu(&TAI) = Some(r); unsafe { PostMessageW(h as HWND, M_CAI, 0, 0); } });
}
unsafe fn ten_nut_moi(h: HWND) { if let Some(m) = &*giu(&MOI) { dat(h, MC, &format!("Đã có bản mới: {}", m.ban)); dat(h, CN, "Cập nhật") } EnableWindow(con(h, CN), 1); CO_MOI.store(true, SeqCst); xep(h, false) }

fn co_gi(m: &crate::capnhat::Moi) -> String { if m.tt.is_empty() { String::new() } else { format!("Có gì mới:\n{}\n\n", m.tt.iter().map(|x| format!("•  {x}")).collect::<Vec<_>>().join("\n")) } }
/// (tieu de, noi dung, nut thu hai). tam: da thu cap nhat ma khong duoc, cho dung tam
fn loi_moi(m: &crate::capnhat::Moi, tam: bool) -> (String, String, &'static str) {
    let duoi = format!("{}Chương trình sẽ tự tải và tự cài. Hãy lưu và đóng hết Word trước khi cập nhật.", co_gi(m)); let ban = crate::caidat::BAN;
    if m.ep() { (format!("Cần cập nhật lên bản {} để dùng tiếp", m.ban), format!("Bạn đang dùng bản {ban}, đã cũ {} bản.\n\n{duoi}", m.cach), if tam { "Dùng tạm bản cũ" } else { "Thoát" }) }
    else { (format!("Đã có {TEN} bản mới: {}", m.ban), format!("Bạn đang dùng bản {ban}.\n\n{duoi}"), "Để sau") }
}
/// Dang phai cap nhat moi cho dung tiep
fn phai_moi() -> bool { !TAM.load(SeqCst) && giu(&MOI).as_ref().is_some_and(|m| m.ep()) }
/// Cua so bao co ban moi. Dang sua file hay dang mo hop thoai khac thi de sau
unsafe fn hoi_moi(h: HWND) {
    let Some(m) = giu(&MOI).clone() else { return };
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

/// Dat lai cho cac phan. buoc: lam ca khi khong co gi doi
unsafe fn xep(h: HWND, buoc: bool) {
    let mut r: RECT = std::mem::zeroed(); GetClientRect(h, &mut r); if r.right <= 0 || r.bottom <= 0 { return; }
    // o chi tiet phai dung be ngang thi moi dem dung so dong
    let mo = CT_DONG.load(SeqCst) >= 0; if mo { let o = con(h, CT); let mut q: RECT = std::mem::zeroed(); GetWindowRect(o, &mut q); let x = V { x: 20, y: 0, r: ve::dv(r.right) - 40, c: 0 }.lui(18, 0).px(); if q.right - q.left != x.right - x.left { SetWindowPos(o, std::ptr::null_mut(), 0, 0, x.right - x.left, q.bottom - q.top, SWP_NOMOVE | SWP_NOZORDER | SWP_NOREDRAW | SWP_NOACTIVATE); } }
    let co = Co { file: giu(&DS).len(), moi: CO_MOI.load(SeqCst), nguon: NGUON_BAT.load(SeqCst), form: FORM.load(SeqCst), chi_tiet: if mo { (SendMessageW(con(h, CT), EM_GETLINECOUNT, 0, 0) as i32).max(1) } else { 0 }, word: TU_WORD.load(SeqCst) }; let ks = (r.right, r.bottom);
    if !buoc && giu(&CHO).as_ref().is_some_and(|c| c.0 == ks && c.1 == co) { cot(h); return; }
    let b = bo_cuc(ve::dv(r.right), ve::dv(r.bottom), &co); *giu(&CHO) = Some((ks, co, b));
    let ds = V { r: if co.file > 0 { b.ds.r } else { 0 }, ..b.ds }; let go = if b.ng.co() { b.ng.lui(12, 9) } else { b.ng };
    let v = [(TUA, b.tua), (TT, b.tom), (THEM, b.them), (BA, b.ba), (MC, b.moi_chu), (CN, b.cn), (BANG, if ds.co() { ds.lui(6, 6) } else { ds }), (KEO, b.keo), (CT, if b.ct.co() { b.ct.lui(18, 10) } else { b.ct }), (FM, b.fm), (M1, b.mau[0]), (M1 + 1, b.mau[1]), (M3, b.mau[2]), (NC, b.nc), (NL, b.nl), (NG, go), (TH, b.th), (CHAN, b.chan), (SUA, b.sua)];
    for (i, x) in v { let o = con(h, i); if x.co() { let q = x.px(); MoveWindow(o, q.left, q.top, q.right - q.left, q.bottom - q.top, 1); } ShowWindow(o, if x.co() { SW_SHOWNA } else { SW_HIDE }); }
    cot(h); cuon_ct(h); RedrawWindow(h, null(), std::ptr::null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
}
/// Cot ten file rong bang danh sach; hai cot kia rong 0, chi de trinh doc man hinh doc
unsafe fn cot(h: HWND) { let b = con(h, BANG); let mut k: RECT = std::mem::zeroed(); GetClientRect(b, &mut k); if SendMessageW(b, LVM_GETCOLUMNWIDTH, 0, 0) != k.right as isize { SendMessageW(b, LVM_SETCOLUMNWIDTH, 0, k.right as isize); } }
/// O chi tiet: chu vua khung thi giau thanh cuon
unsafe fn cuon_ct(h: HWND) { let o = con(h, CT); let mut r: RECT = std::mem::zeroed(); GetClientRect(o, &mut r); ShowScrollBar(o, SB_VERT, (SendMessageW(o, EM_GETLINECOUNT, 0, 0) as i32 * px(18) > r.bottom) as i32); }

/// Vung lam viec cua man hinh chinh (tru thanh tac vu)
fn lam_viec() -> RECT { let mut r = RECT { left: 0, top: 0, right: 1024, bottom: 700 }; unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0); } r }
unsafe fn tao_cua_so(h: HWND) -> LRESULT {
    let nut = WS_TABSTOP | BS_PUSHBUTTON as u32; let gat = WS_TABSTOP | BS_AUTOCHECKBOX as u32; const SS_CENTER: u32 = 1; const SS_NOPREFIX: u32 = 0x80; const SS_ENDELLIPSIS: u32 = 0x4000; let dong = SS_NOPREFIX | SS_ENDELLIPSIS;
    // thu tu nay la thu tu phim Tab
    for (i, lop, t, kieu, f) in [(TUA, "STATIC", TEN, dong, F::Tua), (TT, "STATIC", "", dong, F::Thuong), (THEM, "BUTTON", "Thêm file", nut, F::Nut), (BA, "BUTTON", "Thêm lựa chọn", nut, F::Nut), (MC, "STATIC", "", dong, F::Ten), (CN, "BUTTON", "Cập nhật", nut, F::Nut),
        (BANG, "SysListView32", "", WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOCOLUMNHEADER, F::Thuong), (KEO, "STATIC", "", dong | SS_CENTER, F::Thuong), (CT, "EDIT", "", WS_TABSTOP | WS_VSCROLL | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32, F::Nho),
        (FM, "BUTTON", "Xếp theo format", gat, F::Ten), (M1, "BUTTON", Mau::HET[0].ten(), BS_AUTORADIOBUTTON as u32 | WS_TABSTOP | WS_GROUP, F::Nut), (M1 + 1, "BUTTON", Mau::HET[1].ten(), BS_AUTORADIOBUTTON as u32, F::Nut), (M3, "BUTTON", Mau::HET[2].ten(), BS_AUTORADIOBUTTON as u32, F::Nut), (NC, "BUTTON", "Ghi nguồn đề", gat | WS_GROUP, F::Ten), (NL, "STATIC", "", dong, F::Nho), (NG, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL as u32, F::Thuong), (TH, "BUTTON", "Chọn tất cả", nut, F::Nut),
        (CHAN, "STATIC", "Bản cũ luôn được cất lại trước khi sửa", dong, F::Nho), (SUA, "BUTTON", "Sửa", WS_TABSTOP | BS_DEFPUSHBUTTON as u32, F::Nut)] {
        let c = CreateWindowExW(0, w(lop).as_ptr(), w(t).as_ptr(), WS_CHILD | kieu, 0, 0, 0, 0, h, i as _, GetModuleHandleW(null()), null()); SendMessageW(c, WM_SETFONT, ve::font(f) as usize, 1);
    }
    let l = con(h, BANG); SendMessageW(l, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as isize); SendMessageW(l, LVM_SETBKCOLOR, 0, mau(M::The) as isize);
    // anh rong 1 cham de moi dong cao dung DONG
    SendMessageW(l, LVM_SETIMAGELIST, LVSIL_SMALL as usize, ImageList_Create(1, px(ve::DONG) - 1, ILC_COLOR, 1, 1));
    for (i, t) in ["File", "Nguồn sẽ ghi", "Trạng thái"].iter().enumerate() { let mut t = w(t); let mut c: LVCOLUMNW = std::mem::zeroed(); c.mask = LVCF_TEXT | LVCF_WIDTH; c.pszText = t.as_mut_ptr(); SendMessageW(l, LVM_INSERTCOLUMNW, i, &c as *const _ as isize); }
    SendMessageW(con(h, NG), EM_LIMITTEXT, 200, 0); let c = mau(M::Nen); DwmSetWindowAttribute(h, DWMWA_CAPTION_COLOR as u32, &c as *const _ as _, 4);
    SendMessageW(con(h, FM), BM_SETCHECK, FORM.load(SeqCst) as usize, 0); SendMessageW(con(h, M1 + MAU.load(SeqCst)), BM_SETCHECK, 1, 0); DragAcceptFiles(h, 1); ve(h); 0
}
unsafe fn chon_mau(h: HWND, i: usize) {
    if CHAY.load(SeqCst) { return; }
    if MAU.swap(i - M1, SeqCst) != i - M1 {
        for m in giu(&DS).iter_mut().filter(|m| matches!(m.tt, Tt::Xong | Tt::Luu)) { m.tt = Tt::Cho; m.chu = "Chờ sửa".into() }
        huy_xem_truoc(); ve(h)
    }
    for i in M1..=M3 { InvalidateRect(con(h, i), null(), 0); }
}
unsafe fn bat_nguon(h: HWND) {
    let v = SendMessageW(con(h, NC), BM_GETCHECK, 0, 0) == 1; NGUON_BAT.store(v, SeqCst);
    if v { cho_ghi_nguon(&mut giu(&DS)) }
    DANG_VE.store(true, SeqCst);
    SendMessageW(con(h, BANG), LVM_SETEXTENDEDLISTVIEWSTYLE, LVS_EX_CHECKBOXES as usize, if v { LVS_EX_CHECKBOXES as isize } else { 0 });
    DANG_VE.store(false, SeqCst); huy_xem_truoc(); ve(h);
}
unsafe fn lenh_ng(h: HWND, a: WPARAM) {
    match (a >> 16) as u32 {
        EN_CHANGE => go_nguon(h),
        EN_SETFOCUS | EN_KILLFOCUS => { if let Some(r) = giu(&CHO).as_ref().map(|c| c.2.ng.px()) { InvalidateRect(h, &r, 0); } }
        _ => {}
    }
}
/// Mở Explorer chọn sẵn một file
fn mo_explorer(p: &Path) { let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn(); }
unsafe fn mo_ban_sao(h: HWND) {
    let c = chon(h);
    let p = { let d = giu(&DS); c.and_then(|i| d.get(i)).and_then(|m| m.sl.clone()).or_else(|| d.iter().rev().find_map(|m| m.sl.clone())) };
    if let Some(p) = p { mo_explorer(&p); }
}
/// Hoàn tác file đang chọn về bản sao lưu gần nhất
unsafe fn hoan_tac_gan(h: HWND) {
    let Some(i) = dong_chon(h) else { return };
    let (f, duoc) = { let d = giu(&DS); match d.get(i) { Some(m) => (m.f.clone(), !CHAY.load(SeqCst) && !XT_DANG.load(SeqCst) && m.tt != Tt::Dang), None => return } };
    if !duoc { return; }
    let ten = f.file_name().unwrap_or_default().to_string_lossy().to_string();
    match crate::taicho::hoan_tac(&f, None) {
        Ok(ban) => {
            huy_xem_truoc();
            { let mut d = giu(&DS); if let Some(m) = d.get_mut(i) { m.tt = Tt::Cho; m.chu = format!("Đã hoàn tác bản sao lưu {}", ban.file_name().unwrap_or_default().to_string_lossy()); m.kq = KetQua::default(); m.sl = None; m.da = None; } }
            crate::nhatky::ghi(&format!("hoàn tác {ten}: xong (bản {})", ban.file_name().unwrap_or_default().to_string_lossy()));
            ve(h);
        }
        Err(e) => { crate::nhatky::ghi(&format!("hoàn tác {ten}: lỗi {}", e.ma.ten())); hoi(h, &crate::loinoi::ca_file_hoan_tac(&e), MB_ICONWARNING); }
    }
}
/// Mở thư mục sao lưu của file đang chọn (chọn sẵn bản mới nhất nếu có)
unsafe fn mo_thu_muc_sao_luu(h: HWND) {
    let f = { let d = giu(&DS); chon(h).and_then(|i| d.get(i)).or_else(|| (d.len() == 1).then(|| &d[0])).map(|m| m.f.clone()) };
    let Some(f) = f else { return };
    let g = crate::taicho::thu_muc(&f);
    if !g.is_dir() { hoi(h, "Chưa có thư mục sao lưu cho file này.", MB_ICONINFORMATION); return; }
    if let Some((p, _)) = crate::taicho::ds_sao_luu(&f).into_iter().next() { mo_explorer(&p); }
    else { let _ = Command::new("explorer").raw_arg(format!("\"{}\"", g.display())).spawn(); }
}
/// Tóm tắt hàng đợi cho file chẩn đoán, không kèm nội dung đề hay công thức
fn tom_tat_hang_doi(d: &[Muc]) -> String {
    if d.is_empty() { return "không có file nào".into(); }
    let dem = |t: Tt| d.iter().filter(|m| m.tt == t).count();
    let mut s = format!("{} file: {} chờ, {} đang sửa, {} xong, {} cần xem lại, {} lỗi", d.len(), dem(Tt::Cho), dem(Tt::Dang), dem(Tt::Xong), dem(Tt::Luu), dem(Tt::Loi));
    if let Some(e) = d.iter().filter(|m| m.tt == Tt::Loi).find_map(|m| m.kq.0.iter().find_map(|t| if let Tin::Loi(x) = t { Some(x.clone()) } else { None })) { s += &format!("; lỗi gần nhất: {e}"); }
    s
}
/// Tạo file chẩn đoán từ trạng thái hiện tại
unsafe fn tao_chan_doan(h: HWND) -> Result<PathBuf, String> {
    let (hang, ten) = { let d = giu(&DS); let ten = chon(h).and_then(|i| d.get(i)).or_else(|| d.iter().find(|m| m.tt == Tt::Loi)).or_else(|| (d.len() == 1).then(|| &d[0])).and_then(|m| m.f.file_name()).map(|x| x.to_string_lossy().into_owned()); (tom_tat_hang_doi(&d), ten) };
    let env = crate::chandoan::Env::that(hang, crate::vi_tri_sap());
    let log = crate::nhatky::doc_cuoi(crate::chandoan::SO_DONG);
    crate::chandoan::xuat(&crate::mt::duong_kho(), &env, &log, ten.as_deref())
}
/// Tạo file chẩn đoán, chép đường dẫn, mở Explorer; mo_fb: mở trang báo lỗi sau đó
unsafe fn bao_chan_doan(h: HWND, mo_fb_sau: bool) {
    match tao_chan_doan(h) {
        Ok(p) => {
            let chep = crate::chandoan::chep_chu(&p.to_string_lossy()); mo_explorer(&p);
            let nhac = if chep { "Đường dẫn đã được chép sẵn, bạn có thể dán vào cửa sổ chat." } else { "Hãy chép đường dẫn trong thông báo này để gửi kèm." };
            hoi(h, &format!("Đã tạo file chẩn đoán:\n{}\n\nFile này không chứa nội dung đề hay công thức.\n{nhac}", p.display()), MB_ICONINFORMATION);
        }
        Err(e) => { hoi(h, &format!("Không tạo được file chẩn đoán: {e}"), MB_ICONWARNING); }
    }
    if mo_fb_sau { mo_fb(); }
}
unsafe fn lenh(h: HWND, a: WPARAM) -> LRESULT {
    match a & 0xffff {
        FM if !CHAY.load(SeqCst) => { FORM.store(SendMessageW(con(h, FM), BM_GETCHECK, 0, 0) == 1, SeqCst); huy_xem_truoc(); xep(h, false); ve(h) }
        i @ M1..=M3 if !CHAY.load(SeqCst) && SendMessageW(con(h, i), BM_GETCHECK, 0, 0) == 1 => chon_mau(h, i),
        NC => bat_nguon(h),
        NG => lenh_ng(h, a),
        THEM => mo_file(h), MO => mo_word(h, None), TH => tich_het(h), CN => tai_moi(h), BL => bao_chan_doan(h, true), XCT => if let Some(i) = chon(h) { doi_chi_tiet(h, i as isize) },
        BA => { let mut r: RECT = std::mem::zeroed(); GetWindowRect(con(h, BA), &mut r); menu(h, None, r.right, r.bottom + px(4), TPM_RIGHTALIGN) }
        // Enter: dang o danh sach thi mo file, khong thi nhu bam nut chinh. Esc: dong chi tiet
        1 => { let f = GetFocus(); if f == con(h, BANG) { mo_word(h, None) } else if f != con(h, NG) && f != con(h, CT) && IsWindowEnabled(con(h, SUA)) != 0 { SendMessageW(h, WM_COMMAND, SUA, 0); } }
        2 => if CT_DONG.load(SeqCst) >= 0 { CT_DONG.store(-1, SeqCst); ve(h) },
        XOA if !CHAY.load(SeqCst) && !XT_DANG.load(SeqCst) => { huy_xem_truoc(); giu(&DS).clear(); giu(&ME_TEP).clear(); DUNG.store(false, SeqCst); TAM_DUNG.store(false, SeqCst); DONG.store(false, SeqCst); CT_DONG.store(-1, SeqCst); ve(h) }
        SL => mo_ban_sao(h),
        HOAN_TAC => hoan_tac_gan(h),
        MO_TM => mo_thu_muc_sao_luu(h),
        XUAT_CD => bao_chan_doan(h, false),
        XT_NHANH => { if let Some(i) = dong_chon(h) { bat_xem_truoc(h, i, false, false); } }
        XT_FULL => { if let Some(i) = dong_chon(h) { bat_xem_truoc(h, i, true, false); } }
        XT_DUNG => { huy_xem_truoc(); ve(h); }
        TAM_DUNG_M if CHAY.load(SeqCst) => if TAM_DUNG.load(SeqCst) { tiep_tuc(h) } else { tam_dung_gan(h); },
        DUNG_HAN_M => dung_han(h),
        SUA if DANG_TAI.load(SeqCst) || XT_DAY_DU.load(SeqCst) => {}
        SUA if CHAY.load(SeqCst) => if TAM_DUNG.load(SeqCst) { tiep_tuc(h) } else { DUNG.store(true, SeqCst); ve(h); },
        SUA if phai_moi() => hoi_moi(h),
        SUA => bat_dau(h),
        _ => {}
    }
    0
}
unsafe fn tha_file(h: HWND, a: WPARAM) {
    let d = a as HDROP; let mut v = vec![];
    for i in 0..DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0) {
        let mut t = vec![0u16; DragQueryFileW(d, i, std::ptr::null_mut(), 0) as usize + 1];
        let n = DragQueryFileW(d, i, t.as_mut_ptr(), t.len() as u32) as usize;
        use std::os::windows::ffi::OsStringExt; v.push(std::ffi::OsString::from_wide(&t[..n]).into())
    }
    DragFinish(d); them(h, v);
}
unsafe fn list_item_changed(h: HWND, b: LPARAM) -> LRESULT {
    let k = &*(b as *const NMLISTVIEW);
    if !DANG_VE.load(SeqCst) && k.uChanged & LVIF_STATE != 0 && (k.uNewState ^ k.uOldState) & LVIS_STATEIMAGEMASK != 0 {
        if let Some(m) = giu(&DS).get_mut(k.iItem as usize) { m.tich = (k.uNewState & LVIS_STATEIMAGEMASK) >> 12 == 2 }
        xin_ve(h as isize);
    }
    if k.uChanged & LVIF_STATE != 0 && (k.uNewState ^ k.uOldState) & LVIS_SELECTED != 0 { xin_ve(h as isize); }
    0
}
unsafe fn list_dblclick(h: HWND, n: &NMHDR, b: LPARAM) -> LRESULT {
    let k = &*(b as *const NMITEMACTIVATE);
    let Ok(i) = usize::try_from(k.iItem) else { return 0 };
    let r = o_dong(n.hwndFrom, i);
    if vung(ve::dv(k.ptAction.x - r.left), ve::dv(r.right - r.left), NGUON_BAT.load(SeqCst)) == Vung::Dong { mo_word(h, Some(i)) }
    0
}
unsafe fn list_hot_track(n: &NMHDR, b: LPARAM) -> LRESULT {
    let k = &*(b as *const NMLISTVIEW);
    let moi = match usize::try_from(k.iItem) {
        Ok(i) => { let r = o_dong(n.hwndFrom, i); if vung(ve::dv(k.ptAction.x - r.left), ve::dv(r.right - r.left), NGUON_BAT.load(SeqCst)) == Vung::Nut { i as isize } else { -1 } }
        _ => -1
    };
    if NONG.swap(moi, SeqCst) != moi { InvalidateRect(n.hwndFrom, null(), 0); }
    0
}
unsafe fn thong_bao(h: HWND, b: LPARAM) -> LRESULT {
    let n = &*(b as *const NMHDR);
    if n.idFrom != BANG {
        if n.code == NM_CUSTOMDRAW { let k = &*(b as *const NMCUSTOMDRAW); return if k.dwDrawStage == CDDS_PREPAINT { ve_nut(h, k); CDRF_SKIPDEFAULT as isize } else { CDRF_DODEFAULT as isize }; }
        return 0;
    }
    match n.code {
        LVN_ITEMCHANGED => list_item_changed(h, b),
        NM_CLICK => { let k = &*(b as *const NMITEMACTIVATE); bam_dong(h, k.iItem as isize, k.ptAction); 0 }
        NM_DBLCLK => list_dblclick(h, n, b),
        // mui ten doi dong: chi tiet dang mo thi theo dong moi. Phim cach: mo, dong chi tiet (dang ghi nguon thi Windows dung phim nay de tich)
        LVN_KEYDOWN => { let k = &*(b as *const NMLVKEYDOWN); if k.wVKey == VK_SPACE && !NGUON_BAT.load(SeqCst) { if let Some(i) = chon(h) { doi_chi_tiet(h, i as isize) } } else { PostMessageW(h, M_THEO, 0, 0); } 0 }
        LVN_HOTTRACK => list_hot_track(n, b),
        NM_CUSTOMDRAW => { let k = &*(b as *const NMLVCUSTOMDRAW); match k.nmcd.dwDrawStage { CDDS_PREPAINT => CDRF_NOTIFYITEMDRAW as isize, CDDS_ITEMPREPAINT => { ve_dong(h, &k.nmcd); CDRF_SKIPDEFAULT as isize } _ => CDRF_DODEFAULT as isize } }
        _ => 0
    }
}
unsafe fn mau_ctl(a: WPARAM, b: LPARAM) -> LRESULT {
    let i = GetDlgCtrlID(b as HWND) as usize; let trong = i == KEO && giu(&DS).is_empty(); let nen = if matches!(i, CT | NL | MC) || trong { M::The } else { M::Nen };
    SetBkColor(a as HDC, mau(nen)); SetTextColor(a as HDC, mau(if matches!(i, TUA | CT | MC | NG) || trong { M::Chu } else { M::Phu })); ve::choi(nen) as isize
}
unsafe fn khi_cai(h: HWND) -> LRESULT {
    let r = giu(&TAI).take();
    match r {
        Some(Ok(f)) => {
            let khop = giu(&MOI).as_ref().is_some_and(|m| crate::capnhat::kiem_file(&f, &m.ma));
            if !khop { let _ = std::fs::remove_file(&f); DANG_TAI.store(false, SeqCst); TAM.store(true, SeqCst); ten_nut_moi(h); hoi(h, "Bản cập nhật vừa tải không còn khớp mã kiểm tra nên chưa cài. Hãy thử lại.", MB_ICONWARNING); return 0; }
            match Command::new(&f).arg("--cap-nhat").spawn() { Ok(_) => { DestroyWindow(h); } Err(_) => { DANG_TAI.store(false, SeqCst); TAM.store(true, SeqCst); ten_nut_moi(h); hoi(h, "Đã tải bản mới nhưng Windows không cho mở. Có thể phần mềm diệt virus đang chặn.", MB_ICONERROR); } }
        }
        Some(Err(e)) => { DANG_TAI.store(false, SeqCst); TAM.store(true, SeqCst); ten_nut_moi(h); hoi(h, &e, MB_ICONWARNING); }
        None => {}
    } 0
}
/// Tổng kết mẻ này từ DS tại lúc xong (chỉ các file thuộc mẻ trong `tep`): (tiêu đề, nội dung, có file cần xem/lỗi, có lỗi)
fn ket_thuc_me(d: &[Muc], tep: &[String], giay: f64) -> (String, String, bool, bool) {
    let ds: Vec<&Muc> = d.iter().filter(|m| tep.iter().any(|k| *k == khoa_tep(&m.f))).collect();
    let dem = |t: Tt| ds.iter().filter(|m| m.tt == t).count();
    let xong: Vec<&&Muc> = ds.iter().filter(|m| m.tt == Tt::Xong).collect();
    let khong_gi = xong.iter().filter(|m| m.kq.khong_gi()).count(); let xong_co = xong.len().saturating_sub(khong_gi);
    let (can_xem, loi) = (dem(Tt::Luu), dem(Tt::Loi));
    let da_sua: usize = ds.iter().filter_map(|m| m.kq.sua()).sum();
    let mut than = format!("Xong {} file trong {:.1} giây.", ds.len(), giay);
    let mut dong = vec![];
    for (n, t) in [(xong_co, "file sửa xong"), (khong_gi, "file không có gì phải sửa"), (can_xem, "file cần xem lại"), (loi, "file bị lỗi")] { if n > 0 { dong.push(format!("•  {n} {t}")); } }
    if da_sua > 0 { dong.push(format!("•  Đã sửa {da_sua} công thức")); }
    if !dong.is_empty() { than.push_str("\n\n"); than.push_str(&dong.join("\n")); }
    let loi_ten: Vec<String> = ds.iter().filter(|m| m.tt == Tt::Loi).map(|m| format!("•  {}\n   {}", m.f.file_name().unwrap_or_default().to_string_lossy(), m.chu)).collect();
    if !loi_ten.is_empty() { than.push_str(&format!("\n\n{} file chưa sửa được:\n{}", loi_ten.len(), loi_ten.iter().take(8).cloned().collect::<Vec<_>>().join("\n"))); if loi_ten.len() > 8 { than.push_str("\n..."); } }
    let tua = if loi > 0 { "Có file chưa sửa được" } else if can_xem > 0 { "Đã sửa xong, có chỗ cần xem lại" } else if khong_gi == ds.len() && !ds.is_empty() { "Không có gì phải sửa" } else { "Đã sửa xong" };
    (tua.to_string(), than, can_xem + loi > 0, loi > 0)
}
/// Một dòng thống kê mẻ gọn để ghi thong-ke.txt và đưa vào chẩn đoán
fn thong_ke_me(d: &[Muc], tep: &[String], giay: f64) -> String {
    let ds: Vec<&Muc> = d.iter().filter(|m| tep.iter().any(|k| *k == khoa_tep(&m.f))).collect();
    let dem = |t: Tt| ds.iter().filter(|m| m.tt == t).count();
    let xong = dem(Tt::Xong); let khong_gi = ds.iter().filter(|m| m.tt == Tt::Xong && m.kq.khong_gi()).count();
    let sua: usize = ds.iter().filter_map(|m| m.kq.sua()).sum();
    format!("me file={} xong={} khong_gi={} can_xem={} loi={} sua={} giay={:.1}", ds.len(), xong, khong_gi, dem(Tt::Luu), dem(Tt::Loi), sua, giay)
}
unsafe fn khi_xong(h: HWND) -> LRESULT {
    ve(h); if DONG.load(SeqCst) { DestroyWindow(h); return 0; }
    if TU_WORD.load(SeqCst) {
        if SAU.load(SeqCst) && de_lai() { DestroyWindow(h); return 0; }
        let s = { let d = giu(&DS); d.iter().find(|m| m.tt != Tt::Xong).map(|m| (m.tt == Tt::Loi, if m.tt == Tt::Loi { format!("Chưa sửa được file:\n{}", m.chu) } else { let v = m.kq.xem(); format!("Đã sửa xong. Còn vài chỗ cần bạn xem lại:\n\n{}{}", v.iter().take(12).copied().collect::<Vec<_>>().join("\n"), if v.len() > 12 { "\n..." } else { "" }) })) };
        if let Some((loi, s)) = s { hoi(h, &s, if loi { MB_ICONERROR } else { MB_ICONWARNING }); }
        nhac_word(h);
        DestroyWindow(h); return 0;
    }
    let cho = { let d = giu(&DS); d.iter().filter(|m| m.tt == Tt::Cho).count() };
    if cho > 0 { if CHUA_HOI.load(SeqCst) { hoi_moi(h) } return 0; }     // da dung giua hang doi: con file cho, chua tong ket
    DUNG.store(false, SeqCst);
    let tep = giu(&ME_TEP).clone(); let giay = thoi_gian_chay().as_secs_f64();
    let ((tua, than, co_xem, co_loi), tk) = { let d = giu(&DS); (ket_thuc_me(&d, &tep, giay), thong_ke_me(&d, &tep, giay)) };
    crate::nhatky::them_thong_ke(&tk);
    let chon = if co_xem { hop(h, &tua, &than, &["Xem file cần xem lại", "Xuất file chẩn đoán", "Đóng"], if co_loi { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, "") }
        else { hop(h, &tua, &than, &["Đóng"], TD_INFORMATION_ICON, ""); 2 };
    if chon == 0 {
        let i = { let d = giu(&DS); d.iter().position(|m| m.tt == Tt::Loi).or_else(|| d.iter().position(|m| m.tt == Tt::Luu)) };
        if let Some(i) = i { CT_DONG.store(i as isize, SeqCst); ve(h); let mut s: LVITEMW = std::mem::zeroed(); s.stateMask = LVIS_SELECTED | LVIS_FOCUSED; s.state = s.stateMask; SendMessageW(con(h, BANG), LVM_SETITEMSTATE, i, &s as *const _ as isize); SendMessageW(con(h, BANG), LVM_ENSUREVISIBLE, i, 0); }
    } else if chon == 1 { bao_chan_doan(h, false); }
    if CHUA_HOI.load(SeqCst) { hoi_moi(h) } 0
}
/// Nguoi dung da dong y o hop thoai dong ngay chua; chon Khong thi bo co DONG de tiep tuc
fn dong_sau_hoi(dong: &AtomicBool, dong_y: bool) -> bool {
    if dong_y { true } else { dong.store(false, SeqCst); false }
}
unsafe fn dong_cua_so(h: HWND) -> LRESULT {
    if CHAY.load(SeqCst) {
        if !DONG.swap(true, SeqCst) { DUNG.store(true, SeqCst); danh_thuc(); ve(h); return 0; }
        if !dong_sau_hoi(&DONG, hoi(h, "Đang sửa dở một file. Cửa sổ sẽ tự đóng khi xong file đó.\n\nVẫn muốn đóng ngay? (bản gốc không mất)", MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES) { return 0; }
        if let Some(c) = giu(&CON).as_mut() { let _ = c.kill(); }
        { let _k = giu(&WAKE_KHOA); TAM_DUNG.store(false, SeqCst); DUNG.store(true, SeqCst); ket_thuc_nghi(); WAKE.notify_all(); }
        huy_xem_truoc(); DestroyWindow(h); 0
    } else { huy_xem_truoc(); DestroyWindow(h); 0 }
}
unsafe extern "system" fn xu_ly(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_CREATE => tao_cua_so(h),
        WM_SIZE => { xep(h, false); 0 }
        WM_ERASEBKGND => 1, WM_PAINT => { ve_nen(h); 0 }
        WM_MOUSEMOVE => { if NONG.swap(-1, SeqCst) >= 0 { InvalidateRect(con(h, BANG), null(), 0); } 0 }
        WM_LBUTTONDOWN => { let p = POINT { x: b as i16 as i32, y: (b >> 16) as i16 as i32 }; let o = giu(&CHO).as_ref().map(|c| c.2.ng.px()); if o.is_some_and(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom) { SetFocus(con(h, NG)); } 0 }
        WM_CONTEXTMENU if a as HWND == con(h, BANG) => { if let Some(i) = chon(h) { let (mut x, mut y) = (b as i16 as i32, (b >> 16) as i16 as i32); if b == -1 { let r = o_dong(con(h, BANG), i); let mut p = POINT { x: r.left + px(40), y: r.top + px(40) }; ClientToScreen(con(h, BANG), &mut p); (x, y) = (p.x, p.y) } menu(h, Some(i), x, y, TPM_LEFTALIGN) } 0 }
        WM_GETMINMAXINFO => { let k = &mut *(b as *mut MINMAXINFO); k.ptMinTrackSize = { let l = lam_viec(); POINT { x: px(640).min(l.right - l.left), y: px(480).min(l.bottom - l.top) } }; 0 }
        WM_DROPFILES => { tha_file(h, a); 0 }
        WM_COMMAND => lenh(h, a),
        WM_NOTIFY => thong_bao(h, b),
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => mau_ctl(a, b),
        M_THEO => { if CT_DONG.load(SeqCst) >= 0 { if let Some(i) = chon(h) { CT_DONG.store(i as isize, SeqCst); ve(h); tu_dong_xem_truoc(h, i); } } 0 }
        M_VE => { VE_PENDING.store(false, SeqCst); ve(h); 0 }
        M_TIEN => { let k = TIEN_CHO.swap(-1, SeqCst); if k >= 0 { ve_tien(h, k as usize); } 0 }
        M_XT => { ve(h); 0 }
        M_MOI => { ten_nut_moi(h); hoi_moi(h); 0 }
        M_TAI => { dat(h, CN, &format!("Đang tải {a}%")); 0 }
        M_CAI => khi_cai(h),
        M_XONG => khi_xong(h),
        WM_CLOSE => dong_cua_so(h),
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, a, b),
    }
}

/// Hop thoai co nut tu dat ten. Tra ve so thu tu nut da bam; dong bang X hay Esc thi tra ve nut cuoi
fn hop(h: HWND, tua: &str, than: &str, nut: &[&str], hinh: windows_sys::core::PCWSTR, chan: &str) -> usize {
    unsafe extern "system" fn len_truoc(h: HWND, m: u32, _: WPARAM, _: LPARAM, _: isize) -> i32 { if m == TDN_CREATED as u32 { SetForegroundWindow(h); } 0 }
    let chu: Vec<_> = nut.iter().map(|x| w(x)).collect(); let ds: Vec<_> = chu.iter().enumerate().map(|(i, x)| TASKDIALOG_BUTTON { nButtonID: 100 + i as i32, pszButtonText: x.as_ptr() }).collect();
    let (t, a, b, c) = (w(TEN), w(tua), w(than), w(chan)); let mut n = 0; let mut d: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32; d.hwndParent = h; d.dwFlags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT | TDF_POSITION_RELATIVE_TO_WINDOW; d.pfCallback = Some(len_truoc);
    d.pszWindowTitle = t.as_ptr(); d.pszMainInstruction = a.as_ptr(); d.pszContent = b.as_ptr(); if !chan.is_empty() { d.pszFooter = c.as_ptr() } d.Anonymous1.pszMainIcon = hinh; d.cButtons = ds.len() as u32; d.pButtons = ds.as_ptr(); d.nDefaultButton = 100;
    if unsafe { TaskDialogIndirect(&d, &mut n, std::ptr::null_mut(), std::ptr::null_mut()) } < 0 { let k = if nut.len() > 1 { MB_OKCANCEL } else { MB_OK }; return if hoi_chung(&format!("{tua}\n\n{than}"), k) == IDOK { 0 } else { nut.len() - 1 }; }
    if n >= 100 { n as usize - 100 } else { nut.len() - 1 }
}
/// Dang o trong Word thi khong chan viec dang lam, chi nhac va mo giup cua so chinh
fn nhac_word(h: HWND) {
    let Some(m) = crate::capnhat::nhac() else { return }; let (a, b) = if m.ep() { (format!("{TEN} đã cũ {} bản, cần cập nhật", m.cach), "Hãy cập nhật sớm: lần tới mở TDE Tools ở Desktop sẽ phải cập nhật mới dùng tiếp được.") } else { (format!("Đã có {TEN} bản mới: {}", m.ban), "Khi nào rảnh hãy cập nhật.") };
    if hop(h, &a, &format!("{}{b} Nhớ lưu và đóng hết Word trước khi cập nhật.", co_gi(&m)), &[&format!("Mở {TEN}"), "Để sau"], if m.ep() { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, "") == 0 { if let Ok(x) = std::env::current_exe() { let _ = Command::new(x).spawn(); } }
}

/// Ghi ket qua cho lan goi --ket-qua. false: file bi loi hoac khong ghi duoc, phai bao ngay
fn de_lai() -> bool {
    let d = giu(&DS); let Some(m) = d.first().filter(|m| matches!(m.tt, Tt::Xong | Tt::Luu)) else { return false }; let Some(g) = crate::capnhat::cho() else { return false };
    let _ = std::fs::create_dir_all(&g); std::fs::write(g.join(KET_QUA), format!("{}\n{}", m.f.display(), m.kq.viet())).is_ok()
}
/// (tieu de, noi dung, con cho phai xem lai)
fn loi_ket_qua(f: &Path, k: &KetQua, giay10: u64) -> (String, String, bool) {
    let ten = f.file_name().unwrap_or_default().to_string_lossy(); let ng = k.nguon(); let lau = format!("{},{} giây", giay10 / 10, giay10 % 10);
    // nut "Đánh dấu nguồn": khong dung den cong thuc
    if (k.tong().is_none() || k.khong_gi()) && !ng.is_empty() { return (format!("{} {lau}", match ng[0].0 { Viec::Giu => "Câu nào cũng đã có nguồn. Đã kiểm tra trong", Viec::Doi => "Đã đổi nguồn xong trong", Viec::Xoa => "Đã xoá nguồn xong trong", Viec::Ghi => "Đã đánh dấu nguồn xong trong" }), format!("{ten}\n\n{}", ng.iter().map(|x| format!("•  {}", x.1)).collect::<Vec<_>>().join("\n")), false); }
    let tua = format!("{} {lau}", if k.form().is_some() { "Đã format xong trong" } else if k.sua().is_some() { "Đã sửa xong trong" } else { "Không có gì phải sửa. Đã kiểm tra trong" });
    let mut s = format!("{ten}\n\n{}•  Công thức vừa sửa: {}\n•  Công thức có trong file: {}\n•  Số ký tự trong file: {} (không tính công thức)", k.form().map_or(String::new(), |c| format!("•  Đã xếp theo form: {c}\n")), k.sua().unwrap_or(0), k.tong().unwrap_or(0), crate::loinoi::so(k.ky_tu().unwrap_or(0)));
    let v = k.xem(); for x in ng { s += &format!("\n•  {}", x.1) }
    if !v.is_empty() { s += &format!("\n\nCần bạn xem lại:\n{}{}", v.iter().take(12).copied().collect::<Vec<_>>().join("\n"), if v.len() > 12 { "\n..." } else { "" }) }
    (tua, s, !v.is_empty())
}
/// Word goi sau khi da mo lai file: bao mat bao lau, bao nhieu cong thuc, bao nhieu ky tu
pub fn ket_qua(giay10: u64) {
    let Some(f) = crate::capnhat::cho().map(|g| g.join(KET_QUA)) else { return }; let Ok(t) = std::fs::read_to_string(&f) else { return }; let _ = std::fs::remove_file(&f);
    let (dau, t) = t.split_once('\n').unwrap_or((&t, "")); let k = KetQua::doc(t); let (a, b, xem) = loi_ket_qua(Path::new(dau), &k, giay10); let chan = if k.co_sao_luu() { format!("Bản cũ nằm trong thư mục \"{}\" cạnh file này.", crate::taicho::THU_MUC) } else { String::new() };
    hop(std::ptr::null_mut(), &a, &b, &["Đóng"], if xem { TD_WARNING_ICON } else { TD_INFORMATION_ICON }, &chan);
    nhac_word(std::ptr::null_mut())
}
// ---------------------------------------------------------------- hoi ten nguon
const O_TEN: usize = 20; const O_CHON: usize = 21; const O_XEM: usize = 22; const O_XOA: usize = 23;
static TRA: AtomicBool = AtomicBool::new(false);
/// Cac dong trong o chon: (nguon cu; rong: cau chua co nguon, "*": moi nguon dang co, chu hien ra)
static CHON: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);
/// Lua chon lan truoc: (ten nguon moi, nguon cu can doi)
fn doc_nguon() -> Option<(String, String)> { let t = std::fs::read_to_string(crate::capnhat::cho()?.join(TEP_NGUON)).ok()?; let (a, b) = t.split_once('\n')?; Some((b.trim().to_string(), a.trim().to_string())) }
unsafe fn chu_o(h: HWND) -> String { let mut b = [0u16; 400]; let n = GetWindowTextW(con(h, O_TEN), b.as_mut_ptr(), 400); crate::nguon::sach(&String::from_utf16_lossy(&b[..n.max(0) as usize])) }
unsafe fn dang_chon(h: HWND) -> String { let i = SendMessageW(con(h, O_CHON), CB_GETCURSEL, 0, 0).max(0) as usize; giu(&CHON).get(i).map_or(String::new(), |x| x.0.clone()) }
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
        let h = CreateWindowExW(WS_EX_TOPMOST, ten.as_ptr(), w(&format!("{TEN}: đánh dấu nguồn")).as_ptr(), kieu, (GetSystemMetrics(SM_CXSCREEN) - rw) / 2, (GetSystemMetrics(SM_CYSCREEN) - rh) / 2, rw, rh, std::ptr::null_mut(), std::ptr::null_mut(), hi, null()); if h.is_null() { return 1; }
        let mut nc: NONCLIENTMETRICSW = std::mem::zeroed(); nc.cbSize = std::mem::size_of::<NONCLIENTMETRICSW>() as u32; SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, nc.cbSize, &mut nc as *mut _ as _, 0); let font = CreateFontIndirectW(&nc.lfMessageFont); nc.lfMessageFont.lfWeight = 700; let dam = CreateFontIndirectW(&nc.lfMessageFont);
        for (i, lop, chu, kieu, ex, x, y, rong, cao) in [(0usize, "STATIC", "Áp dụng cho:", 0u32, 0u32, 16, 14, 488, 20), (O_CHON, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32, 0, 16, 36, 488, 320), (0, "STATIC", "Nguồn ghi ở đầu mỗi câu:", 0, 0, 16, 76, 488, 20), (O_TEN, "EDIT", s.as_str(), WS_TABSTOP | ES_AUTOHSCROLL as u32, WS_EX_CLIENTEDGE, 16, 98, 488, 26), (O_XEM, "STATIC", "", 0, 0, 16, 134, 488, 20),
            (1, "BUTTON", "Ghi nguồn", WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 0, 164, 172, 110, 32), (O_XOA, "BUTTON", "Xoá nguồn", WS_TABSTOP | BS_PUSHBUTTON as u32, 0, 284, 172, 110, 32), (2, "BUTTON", "Thôi", WS_TABSTOP | BS_PUSHBUTTON as u32, 0, 404, 172, 100, 32)] {
            let c = CreateWindowExW(ex, w(lop).as_ptr(), w(chu).as_ptr(), WS_CHILD | WS_VISIBLE | kieu, px(x), px(y), px(rong), px(cao), h, i as _, hi, null()); SendMessageW(c, WM_SETFONT, if i == O_XEM { dam } else { font } as usize, 1);
        }
        for x in &v { let t = w(&x.1); SendMessageW(con(h, O_CHON), CB_ADDSTRING, 0, t.as_ptr() as isize); } *giu(&CHON) = v; SendMessageW(con(h, O_CHON), CB_SETCURSEL, 0, 0);
        doi_muc(h, true); ShowWindow(h, SW_SHOWNORMAL); SetForegroundWindow(h); SetFocus(con(h, O_TEN)); SendMessageW(con(h, O_TEN), EM_SETSEL, 0, -1);
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 { if IsDialogMessageW(h, &m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
    }
    if TRA.load(SeqCst) { 0 } else { 1 }
}

/// Word vua dong file va goi: hien cua so, tu sua, tu dong. 0 xong, 1 con cong thuc giu nguyen, 2 loi
pub fn tu_word(f: PathBuf, theo: bool, form: Option<Mau>, nguon: bool, sau: bool) -> i32 {
    THEO.store(theo, SeqCst); FORM.store(form.is_some(), SeqCst); let mau = form.unwrap_or_default(); MAU.store(Mau::HET.iter().position(|&m| m == mau).unwrap_or(0), SeqCst); if nguon { let Some(x) = doc_nguon() else { return 2 }; *giu(&NGUON_WORD) = Some(x) } SAU.store(sau, SeqCst);
    for _ in 0..50 { match crate::taicho::doc_rieng(&f) { Err(e) if e.ma == crate::loi::Ma::DangMo => std::thread::sleep(std::time::Duration::from_millis(100)), _ => break } }     // cho Word nha file
    TU_WORD.store(true, SeqCst); mo(vec![f]); 
    giu(&DS).first().map_or(2, |m| match m.tt { Tt::Xong => 0, Tt::Luu => 1, _ => 2 })
}

pub fn mo(v: Vec<PathBuf>) {
    crate::nut::sua_neu_can();
    unsafe {
        let k = INITCOMMONCONTROLSEX { dwSize: 8, dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES }; InitCommonControlsEx(&k);
        let ten = w("MTNhanhCuaSo"); let hi = GetModuleHandleW(null()); let mut c: WNDCLASSW = std::mem::zeroed(); c.lpfnWndProc = Some(xu_ly); c.hInstance = hi; c.lpszClassName = ten.as_ptr(); c.hbrBackground = ve::choi(M::Nen); c.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW); c.hIcon = LoadIconW(hi, 1 as _); RegisterClassW(&c);
        let l = lam_viec(); let (rong, cao) = (px(720).min(l.right - l.left), px(640).min(l.bottom - l.top)); let h = CreateWindowExW(0, ten.as_ptr(), w(&format!("{TEN} v{}", crate::caidat::BAN)).as_ptr(), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, l.left + (l.right - l.left - rong) / 2, l.top + (l.bottom - l.top - cao) / 2, rong, cao, std::ptr::null_mut(), std::ptr::null_mut(), hi, null());
        ShowWindow(h, SW_SHOWNORMAL);
        if !v.is_empty() { them(h, v) }
        if TU_WORD.load(SeqCst) { SetForegroundWindow(h); crate::capnhat::hoi_ngam(); bat_dau(h) }
        else { let h = h as isize; std::thread::spawn(move || { crate::capnhat::don(); if let Ok(Some(m)) = crate::capnhat::hoi() { *giu(&MOI) = Some(m); PostMessageW(h as HWND, M_MOI, 0, 0); } }); }
        let mut m: MSG = std::mem::zeroed(); while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 { if IsDialogMessageW(h, &m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::ketqua::Can;
    #[test] fn bao_ban_moi() {
        let mut m = crate::capnhat::Moi { ban: "2099.1.2".into(), cach: 9, tt: vec!["Một".into(), "Hai".into()], ..Default::default() };
        let (a, b, n) = loi_moi(&m, false); assert!(a.contains("2099.1.2") && b.contains("Có gì mới:\n•  Một\n•  Hai\n") && n == "Để sau");
        m.cach = 10; let (a, b, n) = loi_moi(&m, false); assert!(a.starts_with("Cần cập nhật") && b.contains("đã cũ 10 bản") && n == "Thoát"); assert_eq!(loi_moi(&m, true).2, "Dùng tạm bản cũ");
        m.tt.clear(); assert!(!loi_moi(&m, false).1.contains("Có gì mới"));
    }
    /// Cac test dung DS/co trang thai chung chay lan luot de khong gianh nhau
    static THU_DS: Mutex<()> = Mutex::new(());
    /// Mot file lam sap nhan chay ngam: file do thanh loi, file sau van chay, cua so van dung duoc
    #[test] fn sap_giua_chung() {
        let _g = giu(&THU_DS);
        *giu(&DS) = ["a", "b"].map(|t| Muc { f: t.into(), tt: Tt::Cho, chu: String::new(), kq: KetQua::default(), sl: None, ng: String::new(), tich: false, da: None }).into();
        lam_het(0, |_, k, _| { let _g = giu(&DS); if k == 0 { panic!("co y") } Ok(0) }); let d = giu(&DS); assert!(d[0].tt == Tt::Loi && d[0].chu.starts_with("LỖI") && d[1].tt == Tt::Xong, "{} / {}", d[0].chu, d[1].chu);
    }
    #[test] fn tam_dung_giua_file() {
        let _g = giu(&THU_DS);
        let mk = |t: &str| Muc { f: t.into(), tt: Tt::Cho, chu: String::new(), kq: KetQua::default(), sl: None, ng: String::new(), tich: false, da: None };
        *giu(&DS) = vec![mk("a"), mk("b")]; TAM_DUNG.store(false, SeqCst); DUNG.store(false, SeqCst);
        let (bat_tx, bat_rx) = std::sync::mpsc::channel::<()>(); let (tha_tx, tha_rx) = std::sync::mpsc::channel::<()>(); let (xong_tx, xong_rx) = std::sync::mpsc::channel::<()>();
        let t = std::thread::spawn(move || { lam_het(0, |_, k, _| { if k == 0 { let _ = bat_tx.send(()); let _ = tha_rx.recv_timeout(Duration::from_secs(5)); } Ok(0) }); let _ = xong_tx.send(()); });
        bat_rx.recv_timeout(Duration::from_secs(5)).unwrap(); TAM_DUNG.store(true, SeqCst); tha_tx.send(()).unwrap();
        for _ in 0..100 { if giu(&DS)[0].tt == Tt::Xong { break; } std::thread::sleep(Duration::from_millis(10)); }
        assert!(giu(&DS)[0].tt == Tt::Xong); std::thread::sleep(Duration::from_millis(100));
        assert!(giu(&DS)[1].tt == Tt::Cho, "tam dung phai co hieu luc giua cac file");
        assert!(giu(&DONG_HO).nghi_bat.is_some(), "chi tinh gio nghi khi worker thuc su vao cho");
        TAM_DUNG.store(false, SeqCst); ket_thuc_nghi(); danh_thuc(); xong_rx.recv_timeout(Duration::from_secs(5)).unwrap(); t.join().unwrap();
        assert!(giu(&DS)[1].tt == Tt::Xong); giu(&DS).clear(); TAM_DUNG.store(false, SeqCst); DUNG.store(false, SeqCst);
    }
    #[test] fn tam_dung_file_cuoi_khong_treo() {
        let _g = giu(&THU_DS);
        let m = Muc { f: "a".into(), tt: Tt::Cho, chu: String::new(), kq: KetQua::default(), sl: None, ng: String::new(), tich: false, da: None };
        *giu(&DS) = vec![m]; TAM_DUNG.store(false, SeqCst); DUNG.store(false, SeqCst);
        let (bat_tx, bat_rx) = std::sync::mpsc::channel::<()>(); let (tha_tx, tha_rx) = std::sync::mpsc::channel::<()>(); let (xong_tx, xong_rx) = std::sync::mpsc::channel::<()>();
        let t = std::thread::spawn(move || { lam_het(0, |_, _, _| { let _ = bat_tx.send(()); let _ = tha_rx.recv_timeout(Duration::from_secs(5)); Ok(0) }); let _ = xong_tx.send(()); });
        bat_rx.recv_timeout(Duration::from_secs(5)).unwrap(); TAM_DUNG.store(true, SeqCst); tha_tx.send(()).unwrap();
        xong_rx.recv_timeout(Duration::from_secs(5)).expect("het file cho thi phai thoat du dang yeu cau tam dung"); t.join().unwrap();
        assert!(giu(&DS)[0].tt == Tt::Xong); giu(&DS).clear(); TAM_DUNG.store(false, SeqCst); DUNG.store(false, SeqCst);
    }
    /// Cong tac nguon tat: file da ghi nguon tu truoc cung khong bi dung toi
    #[test] fn nguon_tat() {
        assert!(nguon_lenh(false, "A", None).is_empty() && nguon_lenh(false, "", Some("A")).is_empty() && nguon_lenh(false, "B", Some("A")).is_empty());
        assert_eq!(nguon_lenh(true, "A", None), ["--nguon", "A"]); assert_eq!(nguon_lenh(true, "", Some("A")), ["--nguon", "", "--doi-nguon", "A"]); assert!(nguon_lenh(true, "", None).is_empty());
        let m = |tt, ng: &str, da: Option<&str>| Muc { f: "a".into(), tt, chu: String::new(), kq: KetQua::default(), sl: None, ng: ng.into(), tich: true, da: da.map(Into::into) }; let mut d = [m(Tt::Xong, "A", None), m(Tt::Xong, "A", Some("A")), m(Tt::Xong, "", None), m(Tt::Loi, "A", None), m(Tt::Xong, "", Some("A"))];
        cho_ghi_nguon(&mut d); assert!(d[0].tt == Tt::Cho && d[1].tt == Tt::Xong && d[2].tt == Tt::Xong && d[3].tt == Tt::Loi && d[4].tt == Tt::Xong);
        *giu(&NGUON_WORD) = Some(("T".to_string(), "C".to_string()));
        assert_eq!(nguon_lenh(true, "A", None), ["--chi-nguon", "--nguon", "T", "--doi-nguon", "C"]);
        assert_eq!(nguon_xem_lenh(true, "A", None), ["--nguon", "T", "--doi-nguon", "C"]);
        *giu(&NGUON_WORD) = Some(("T".to_string(), String::new())); assert_eq!(nguon_xem_lenh(false, "", None), ["--nguon", "T"]); *giu(&NGUON_WORD) = None;
    }
    #[test] fn don_tam_xem_truoc_theo_pid() {
        let pid = u32::MAX; let t = std::env::temp_dir(); let (f1, f2, khac) = (t.join(format!("mtn_form_{pid}.docx")), t.join(format!("mtn_dot_{pid}.txt")), t.join(format!("mtn_form_{}.docx", pid - 1)));
        let _ = std::fs::write(&f1, b"x"); let _ = std::fs::write(&f2, b"x"); let _ = std::fs::write(&khac, b"x");
        don_tam_xem_truoc(pid); assert!(!f1.exists() && !f2.exists() && khac.exists());
        let _ = std::fs::remove_file(&khac);
    }
    #[test] fn bam_trung_vung() { assert_eq!([vung(20, 660, true), vung(20, 660, false), vung(44, 660, true), vung(525, 660, true), vung(526, 660, true), vung(649, 660, false), vung(650, 660, false)], [Vung::Tich, Vung::Dong, Vung::Dong, Vung::Dong, Vung::Nut, Vung::Nut, Vung::Dong]) }
    #[test] fn tom_tat_cho_chan_doan() {
        let m = |tt, kq| Muc { f: "a.docx".into(), tt, chu: String::new(), kq: KetQua(kq), sl: None, ng: String::new(), tich: false, da: None };
        assert_eq!(tom_tat_hang_doi(&[]), "không có file nào");
        let d = [m(Tt::Xong, vec![]), m(Tt::Loi, vec![Tin::Loi("File Word này bị lỗi.".into())]), m(Tt::Cho, vec![])];
        let s = tom_tat_hang_doi(&d); assert!(s.contains("3 file: 1 chờ") && s.contains("1 lỗi") && s.ends_with("lỗi gần nhất: File Word này bị lỗi."), "{s}");
    }
    #[test] fn nhan_va_tom_tat() {
        assert_eq!([ten_nut_sua(false, 3, false), ten_nut_sua(false, 0, false), ten_nut_sua(true, 3, false), ten_nut_sua(true, 3, true)], ["Sửa 3 file", "Sửa", "Dừng", "Tiếp tục"]);
        assert_eq!(tom_tat(&[0, 0, 0, 3], 0, 3, false, false, false), "3 file đang chờ sửa"); assert_eq!(tom_tat(&[1, 1, 1, 0], 0, 3, false, false, false), "1 file xong, 1 file cần xem lại, 1 file bị lỗi");
        assert_eq!(tom_tat(&[1, 0, 0, 1], 1, 3, true, false, false), "Đang sửa file 2/3, 1 file xong, 1 file đang chờ sửa");
        assert_eq!(tom_tat(&[1, 0, 0, 1], 1, 3, true, true, false), "Sẽ dừng sau file đang sửa...");
        assert_eq!(tom_tat(&[1, 0, 0, 1], 1, 3, true, false, true), "Sẽ tạm dừng sau file đang sửa...");
        assert_eq!(tom_tat(&[1, 0, 0, 1], 0, 2, true, false, true), "Đã tạm dừng — đã xử lý 1/2 file, còn 1 file chờ sửa");
        assert_eq!(tom_tat(&[0, 1, 1, 1], 0, 3, true, false, true), "Đã tạm dừng — đã xử lý 2/3 file, còn 1 file chờ sửa (1 cần xem lại, 1 lỗi)");
        assert_eq!(tom_tat(&[1, 0, 0, 1], 0, 2, false, true, false), "Đã dừng — còn 1 file chờ sửa");
        assert!(tom_tat(&[0; 4], 0, 0, false, false, false).starts_with("Chuẩn hoá"));
    }
    #[test] fn tong_ket_me() {
        let m = |ten: &str, tt, kq| Muc { f: ten.into(), tt, chu: "x".into(), kq: KetQua(kq), sl: None, ng: String::new(), tich: false, da: None };
        let d = [m("a.docx", Tt::Xong, vec![Tin::Tong(5), Tin::Sua(4), Tin::Chinh("Đã sửa".into())]), m("b.docx", Tt::Xong, vec![Tin::KhongGi("Không có gì phải sửa".into()), Tin::Tong(0)]), m("c.docx", Tt::Luu, vec![Tin::Can(Can::Form)]), m("d.docx", Tt::Loi, vec![Tin::Loi("File Word này bị lỗi.".into())]), m("old.docx", Tt::Xong, vec![Tin::Sua(99)])];
        let tep: Vec<String> = ["a.docx", "b.docx", "c.docx", "d.docx"].into_iter().map(|n| khoa_tep(Path::new(n))).collect();
        let (tua, than, co_xem, co_loi) = ket_thuc_me(&d, &tep, 2.34);
        assert_eq!((tua.as_str(), co_xem, co_loi), ("Có file chưa sửa được", true, true));
        assert!(than.contains("Xong 4 file trong 2.3 giây") && than.contains("1 file sửa xong") && than.contains("1 file không có gì phải sửa") && than.contains("1 file cần xem lại") && than.contains("1 file bị lỗi") && than.contains("Đã sửa 4 công thức") && than.contains("chưa sửa được") && than.contains("d.docx") && !than.contains("old.docx") && !than.contains("99"), "{than}");
        let tep2: Vec<String> = ["a.docx", "b.docx"].into_iter().map(|n| khoa_tep(Path::new(n))).collect();
        let (tua, _, co_xem, co_loi) = ket_thuc_me(&d, &tep2, 0.5); assert_eq!((tua.as_str(), co_xem, co_loi), ("Đã sửa xong", false, false));
        assert_eq!(ket_thuc_me(&[m("x.docx", Tt::Xong, vec![Tin::KhongGi("x".into())])], &[khoa_tep(Path::new("x.docx"))], 0.1).0, "Không có gì phải sửa");
    }
    #[test] fn dong_ho_tam_dung() {
        let b = Instant::now().checked_sub(Duration::from_secs(20)).unwrap();
        let h = DongHo { bat: Some(b), nghi_tong: Duration::from_secs(2), nghi_bat: None };
        assert_eq!(h.thoi_gian_den(b + Duration::from_secs(10)), Duration::from_secs(8));
        let h = DongHo { bat: Some(b), nghi_tong: Duration::from_secs(2), nghi_bat: Some(b + Duration::from_secs(6)) };
        assert_eq!(h.thoi_gian_den(b + Duration::from_secs(10)), Duration::from_secs(4));
        let mut h = DongHo { bat: Some(b), ..Default::default() }; let moc = b + Duration::from_secs(3); h.nghi_bat = Some(moc); h.bat_dau_nghi(); assert_eq!(h.nghi_bat, Some(moc));
    }
    #[test] fn dong_cua_so_chon_khong_bo_co() {
        let d = AtomicBool::new(true); assert!(!dong_sau_hoi(&d, false)); assert!(!d.load(SeqCst));
        let d = AtomicBool::new(true); assert!(dong_sau_hoi(&d, true)); assert!(d.load(SeqCst));
    }
    #[test] fn bang_ket_qua() {
        let k = |v: &[Tin], g: u64| loi_ket_qua(Path::new("C:\\a\\Bài 4.docx"), &KetQua(v.to_vec()), g); let ng = |v: Viec| Tin::Nguon(v, "Nguồn 3 câu.".into());
        let (a, b, x) = k(&[Tin::Tong(60), Tin::Chinh("Đã sửa".into()), Tin::Sua(58), Tin::KyTu(12345), ng(Viec::Ghi)], 32); assert_eq!(a, "Đã sửa xong trong 3,2 giây"); assert!(b.starts_with("Bài 4.docx\n") && b.contains("vừa sửa: 58\n") && b.contains("trong file: 60\n") && b.contains("ký tự trong file: 12.345 (") && b.ends_with("•  Nguồn 3 câu") && !x);
        let (a, b, _) = k(&[Tin::KhongGi("x".into()), Tin::Tong(7), Tin::KyTu(9)], 5); assert!(a.contains("0,5 giây") && a.starts_with("Không có gì")); assert!(b.contains("vừa sửa: 0\n") && b.contains("trong file: 7\n"));
        let (_, b, x) = k(&[Tin::Can(Can::CongThuc), Tin::Xem("Còn 1 công thức".into()), Tin::Xem("- $x$: sai".into())], 5); assert!(x && b.ends_with("Cần bạn xem lại:\nCòn 1 công thức\n- $x$: sai"));
        assert!(k(&[Tin::Tong(1), Tin::Sua(1), Tin::Form("4 câu: 1 TN".into())], 5).1.contains("Đã xếp theo form: 4 câu: 1 TN\n")); for (v, t) in [(Viec::Ghi, "Đã đánh dấu"), (Viec::Doi, "Đã đổi"), (Viec::Xoa, "Đã xoá"), (Viec::Giu, "Câu nào cũng")] { let r = k(&[ng(v)], 5); assert!(r.0.starts_with(t) && r.1.ends_with("•  Nguồn 3 câu")) }
        assert_eq!([0, 999, 1000, 1234567].map(crate::loinoi::so), ["0", "999", "1.000", "1.234.567"]);
    }
    #[test] fn doc_ket_qua_xem_va_thong_ke_me() {
        let v = serde_json::json!({"file":"a.docx","kieu":"nhanh","ma":0,"se_doi":0,"dem":{"tex":0,"eq":0,"cu":0,"mt":0,"san":0,"chu":1,"mat_ngoac":0,"so":0,"bang":0,"tong":0,"loi":0,"tran":0,"bang_loi":0},"canh":[],"format":null,"nguon":null,"loi":null});
        assert!(chu_ket_qua_xem(&v.to_string(), 0).contains("a.docx"));
        assert!(chu_ket_qua_xem("không phải json", 2).contains("mã thoát 2"));
        let m = |ten: &str, tt, kq| Muc { f: ten.into(), tt, chu: "x".into(), kq: KetQua(kq), sl: None, ng: String::new(), tich: false, da: None };
        let d = [m("a.docx", Tt::Xong, vec![Tin::Sua(4), Tin::Chinh("x".into())]), m("b.docx", Tt::Loi, vec![Tin::Loi("y".into())])];
        assert_eq!(thong_ke_me(&d, &[khoa_tep(Path::new("a.docx")), khoa_tep(Path::new("b.docx"))], 2.34), "me file=2 xong=1 khong_gi=0 can_xem=0 loi=1 sua=4 giay=2.3");
    }
}
