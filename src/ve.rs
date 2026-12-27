//! Phan ve cua so chinh theo kieu One UI: mau, font, the bo tron, va phep xep cho (chi tinh toan, theo don vi 96 dpi).
use crate::taicho::w;
use std::sync::OnceLock;
use windows_sys::Win32::{Foundation::*, Graphics::{Gdi::*, GdiPlus::*}, UI::{Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW}, HiDpi::GetDpiForSystem, WindowsAndMessaging::*}};

/// Ban debug: TDE_DPI=144 de xem thu cua so o 150% ma khong phai doi man hinh
fn dpi() -> i32 {
    static D: OnceLock<i32> = OnceLock::new();
    *D.get_or_init(|| {
        #[cfg(debug_assertions)]
        if let Some(d) = std::env::var("TDE_DPI").ok().and_then(|x| x.parse().ok()) { return d; }
        unsafe { GetDpiForSystem() as i32 }
    })
}
pub fn px(x: i32) -> i32 { x * dpi() / 96 }
/// Nguoc lai cua px
pub fn dv(x: i32) -> i32 { x * 96 / dpi() }

#[derive(Clone, Copy, PartialEq)]
pub enum M { Nen, The, Chu, Phu, Chinh, TrenChinh, Xong, Xem, Loi, Ke, Tat }
/// Windows dang bat tuong phan cao: dung mau he thong
fn tuong_phan() -> bool {
    static T: OnceLock<bool> = OnceLock::new();
    *T.get_or_init(|| unsafe { let mut h: HIGHCONTRASTW = std::mem::zeroed(); h.cbSize = std::mem::size_of::<HIGHCONTRASTW>() as u32; SystemParametersInfoW(SPI_GETHIGHCONTRAST, h.cbSize, &mut h as *mut _ as _, 0) != 0 && h.dwFlags & HCF_HIGHCONTRASTON != 0 })
}
/// Mau dang RRGGBB
const fn rgb(m: M) -> u32 { match m { M::Nen => 0xF2F3F7, M::The | M::TrenChinh => 0xFFFFFF, M::Chu => 0x1C1C1E, M::Phu => 0x4A4E55, M::Chinh => 0x0B66E4, M::Xong => 0x1B7A2E, M::Xem => 0x9A5200, M::Loi => 0xC42B1C, M::Ke => 0xE3E5EA, M::Tat => 0xB4B8C0 } }
pub fn mau(m: M) -> COLORREF {
    if tuong_phan() { return unsafe { GetSysColor(match m { M::Nen | M::The => COLOR_WINDOW, M::Chinh => COLOR_HIGHLIGHT, M::TrenChinh => COLOR_HIGHLIGHTTEXT, M::Tat | M::Ke => COLOR_GRAYTEXT, _ => COLOR_WINDOWTEXT }) }; }
    dao(rgb(m))
}
/// RRGGBB <-> BBGGRR
const fn dao(c: u32) -> u32 { (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff }
/// Tron hai mau, k phan tram mau b
pub fn tron_mau(a: COLORREF, b: COLORREF, k: u32) -> COLORREF { let f = |s: u32| ((a >> s & 0xff) * (100 - k) + (b >> s & 0xff) * k) / 100; f(0) | f(8) << 8 | f(16) << 16 }
/// Choi nen dac, giu lai dung suot doi chuong trinh
pub fn choi(m: M) -> HBRUSH { static C: [OnceLock<isize>; 2] = [const { OnceLock::new() }; 2]; *C[(m == M::The) as usize].get_or_init(|| unsafe { CreateSolidBrush(mau(if m == M::The { M::The } else { M::Nen })) as isize }) as HBRUSH }

/// Font nhung san (Montserrat rut gon) de may nao cung nhu nhau; chi rieng chuong trinh nay thay. Khong nap duoc thi dung Segoe UI
fn ten_font() -> &'static str {
    static T: OnceLock<&str> = OnceLock::new();
    *T.get_or_init(|| { let nap = |b: &'static [u8]| unsafe { let mut n = 0; !AddFontMemResourceEx(b.as_ptr() as _, b.len() as u32, std::ptr::null(), &mut n).is_null() && n > 0 }; if nap(include_bytes!("../khuon/ui.ttf")) && nap(include_bytes!("../khuon/ui-dam.ttf")) { "TDE UI" } else { "Segoe UI" } })
}
#[derive(Clone, Copy)]
pub enum F { Tua, Ten, Nut, Thuong, Nho, /// nut chinh o duoi cung
    Lon }
pub fn font(f: F) -> HFONT {
    static C: [OnceLock<isize>; 6] = [const { OnceLock::new() }; 6]; let (co, dam) = match f { F::Tua => (28, 600), F::Ten => (15, 600), F::Nut => (15, 600), F::Thuong => (14, 400), F::Nho => (13, 400), F::Lon => (19, 600) };
    *C[f as usize].get_or_init(|| unsafe { CreateFontW(-px(co), 0, 0, 0, dam, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, w(ten_font()).as_ptr()) as isize }) as HFONT
}

/// Logo Tam Duc: chi luu do dam tung cham, to mau luc ve. Phan hinh luc giac nam o LOGO_HINH cham ben trai
const LOGO: (i32, i32) = (1001, 314); const LOGO_HINH: i32 = 285;
fn cham_logo() -> &'static [u32] {
    static A: OnceLock<Vec<u32>> = OnceLock::new();
    A.get_or_init(|| { use std::io::Read; let mut b = vec![]; let _ = flate2::read::ZlibDecoder::new(&include_bytes!("../khuon/logo.bin")[..]).read_to_end(&mut b); b.resize((LOGO.0 * LOGO.1) as usize, 0); let c = dao(mau(M::Chu)); b.into_iter().map(|a| (a as u32) << 24 | c).collect() })
}
/// Be ngang cua logo khi cao c
pub const fn logo_rong(c: i32, ca: bool) -> i32 { c * (if ca { LOGO.0 } else { LOGO_HINH }) / LOGO.1 }

/// But ve co khu rang cua. Khong mo duoc GDI+ thi cac lenh ve hinh bo qua, chu van hien
pub struct But(*mut GpGraphics);
impl Drop for But { fn drop(&mut self) { if !self.0.is_null() { unsafe { GdipDeleteGraphics(self.0); } } } }
fn argb(c: COLORREF) -> u32 { 0xff00_0000 | dao(c) }
impl But {
    pub fn moi(dc: HDC) -> But { unsafe {
        static MO: OnceLock<bool> = OnceLock::new(); let mut g = std::ptr::null_mut();
        if *MO.get_or_init(|| { let (mut t, v) = (0, GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() }); GdiplusStartup(&mut t, &v, std::ptr::null_mut()) == Ok }) && GdipCreateFromHDC(dc, &mut g) == Ok { GdipSetSmoothingMode(g, SmoothingModeAntiAlias); GdipSetPixelOffsetMode(g, PixelOffsetModeHalf); }
        But(g)
    } }
    unsafe fn duong(r: &RECT, bk: i32, lui: f32) -> *mut GpPath {
        let mut p = std::ptr::null_mut(); GdipCreatePath(FillModeAlternate, &mut p); let (x, y, x2, y2) = (r.left as f32 + lui, r.top as f32 + lui, r.right as f32 - lui, r.bottom as f32 - lui); let d = (2 * bk) as f32; let d = d.min(x2 - x).min(y2 - y).max(1.0);
        for (a, b, g) in [(x, y, 180.0), (x2 - d, y, 270.0), (x2 - d, y2 - d, 0.0), (x, y2 - d, 90.0)] { GdipAddPathArc(p, a, b, d, d, g, 90.0); } GdipClosePathFigure(p); p
    }
    /// Hinh chu nhat bo goc, to dac
    pub fn the(&self, r: &RECT, bk: i32, c: COLORREF) {
        if self.0.is_null() { return; }
        unsafe { let p = Self::duong(r, bk, 0.0); let mut b = std::ptr::null_mut(); GdipCreateSolidFill(argb(c), &mut b); GdipFillPath(self.0, b as _, p); GdipDeleteBrush(b as _); GdipDeletePath(p); }
    }
    /// Vien bo goc, nam gon trong r
    pub fn vien(&self, r: &RECT, bk: i32, c: COLORREF, day: i32) {
        if self.0.is_null() { return; }
        unsafe { let p = Self::duong(r, bk, day as f32 / 2.0); let mut b = std::ptr::null_mut(); GdipCreatePen1(argb(c), day as f32, UnitPixel, &mut b); GdipDrawPath(self.0, b, p); GdipDeletePen(b); GdipDeletePath(p); }
    }
    /// Net gay khuc qua cac diem
    pub fn net(&self, v: &[(f32, f32)], c: COLORREF, day: f32) {
        if self.0.is_null() { return; }
        unsafe { let mut b = std::ptr::null_mut(); GdipCreatePen1(argb(c), day, UnitPixel, &mut b); GdipSetPenLineCap197819(b, LineCapRound, LineCapRound, DashCapRound); for k in v.windows(2) { GdipDrawLine(self.0, b, k[0].0, k[0].1, k[1].0, k[1].1); } GdipDeletePen(b); }
    }
    /// Dau trong vong tron: 0 xong, 1 can xem, 2 loi
    pub fn dau(&self, x: i32, y: i32, co: i32, loai: u8, c: COLORREF) {
        let r = RECT { left: x, top: y, right: x + co, bottom: y + co }; self.the(&r, co, c); let t = mau(M::TrenChinh); let k = co as f32; let d = |a: f32, b: f32| (x as f32 + a * k, y as f32 + b * k); let day = k * 0.12;
        match loai { 0 => self.net(&[d(0.27, 0.52), d(0.44, 0.68), d(0.74, 0.35)], t, day), 1 => { self.net(&[d(0.5, 0.24), d(0.5, 0.56)], t, day); self.net(&[d(0.5, 0.75), d(0.5, 0.76)], t, day) } _ => { self.net(&[d(0.33, 0.33), d(0.67, 0.67)], t, day); self.net(&[d(0.67, 0.33), d(0.33, 0.67)], t, day) } }
    }
    /// Logo vua khung r. ca: ca chu "TÂM ĐỨC", khong thi chi hinh luc giac
    pub fn logo(&self, r: &RECT, ca: bool) {
        if self.0.is_null() { return; } const ARGB: i32 = 0x26200A; let mut b = std::ptr::null_mut();
        unsafe { if GdipCreateBitmapFromScan0(LOGO.0, LOGO.1, LOGO.0 * 4, ARGB, cham_logo().as_ptr() as _, &mut b) == Ok { GdipSetInterpolationMode(self.0, InterpolationModeHighQualityBicubic); GdipDrawImageRectRectI(self.0, b as _, r.left, r.top, r.right - r.left, r.bottom - r.top, 0, 0, if ca { LOGO.0 } else { LOGO_HINH }, LOGO.1, UnitPixel, std::ptr::null(), 0, std::ptr::null_mut()); GdipDisposeImage(b as _); } }
    }
    /// O tich tron
    pub fn tich(&self, r: &RECT, co: bool) { let k = r.right - r.left; if co { self.dau(r.left, r.top, k, 0, mau(M::Chinh)) } else { self.vien(r, k, mau(M::Tat), px(2).max(1)) } }
    /// Cong tac gat
    pub fn cong_tac(&self, r: &RECT, bat: bool, dung: bool) {
        let h = r.bottom - r.top; let nen = mau(if bat { M::Chinh } else { M::Tat }); self.the(r, h, if dung { nen } else { tron_mau(nen, mau(M::The), 55) }); let l = px(3); let d = h - 2 * l; let x = if bat { r.right - l - d } else { r.left + l };
        self.the(&RECT { left: x, top: r.top + l, right: x + d, bottom: r.top + l + d }, d, mau(M::TrenChinh))
    }
}
/// Mot dong chu, dai qua thi cat bang "…". k: DT_LEFT, DT_CENTER, DT_RIGHT
pub fn chu(dc: HDC, f: F, s: &str, r: &RECT, c: COLORREF, k: u32) { unsafe { let cu = SelectObject(dc, font(f)); SetBkMode(dc, TRANSPARENT as i32); SetTextColor(dc, c); let mut r = *r; let t = w(s); DrawTextW(dc, t.as_ptr(), -1, &mut r, k | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX); SelectObject(dc, cu); } }

/// Mot vung theo don vi 96 dpi: x, y, rong, cao. Rong bang 0 la khong hien
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V { pub x: i32, pub y: i32, pub r: i32, pub c: i32 }
impl V {
    pub fn px(&self) -> RECT { RECT { left: px(self.x), top: px(self.y), right: px(self.x + self.r), bottom: px(self.y + self.c) } }
    pub fn lui(&self, a: i32, b: i32) -> V { V { x: self.x + a, y: self.y + b, r: self.r - 2 * a, c: self.c - 2 * b } }
    pub fn co(&self) -> bool { self.r > 0 }
}
const fn v(x: i32, y: i32, r: i32, c: i32) -> V { V { x, y, r, c } }
/// Dang co nhung gi tren cua so
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Co { pub file: usize, pub moi: bool, pub nguon: bool, /// dang bat xep theo format: hien ba nut chon loai
    pub form: bool, /// so dong chu trong o chi tiet, 0: dang dong
    pub chi_tiet: i32, /// Word goi: khong co gi de chon
    pub word: bool }
#[derive(Clone, Copy, Default, Debug)]
pub struct BoCuc { /// hinh luc giac canh ten; ca logo khi chua co file
    pub logo: V, pub logo_to: V, pub tua: V, pub tom: V, pub them: V, pub ba: V, /// the bao ban moi, cau trong do, nut
    pub moi: V, pub moi_chu: V, pub cn: V, /// the danh sach, cau moi keo file
    pub ds: V, pub keo: V, pub ct: V, /// the tuy chon: hai cong tac, roi phan go nguon
    pub tuy: V, pub fm: V, pub mau: [V; 3], pub nc: V, pub nl: V, pub ng: V, pub th: V, pub chan: V, pub sua: V }
pub const DONG: i32 = 64; pub const NUT_CAO: i32 = 40;
fn xep_tuy(b: &mut BoCuc, k: &Co, r: i32, l: i32, d: i32, thap: bool) -> i32 {
    let dc = if !thap { 58 } else if k.form && k.nguon { 36 } else { 42 };
    let ng = if !k.nguon { 0 } else if thap { 64 } else { 72 };
    let ch = if !k.form { 0 } else if thap { 34 } else { 42 };
    let le = if thap { 4 } else { 6 };
    let t = 2 * dc + ch + ng + 2 * le;
    b.tuy = v(l, d - t, r, t); b.fm = v(l + 6, d - t + le, r - 12, dc); b.nc = v(l + 6, d - t + le + dc + ch, r - 12, dc);
    if k.form { let o = (r - 36 - 2 * 8) / 3; b.mau = [0, 1, 2].map(|i| v(l + 18 + i * (o + 8), d - t + le + dc + if thap { 2 } else { 4 }, o, if thap { 30 } else { 34 })) }
    if k.nguon { let y = d - t + le + 2 * dc + ch; let x = if thap { 22 } else { 26 }; let rong = r + 2 * l; b.nl = v(l + 18, y + 2, r - 36, 20); b.ng = v(l + 18, y + x, r - 36 - 124, 38); b.th = v(rong - l - 18 - 114, y + x + 1, 114, 36); }
    t
}
fn xep_trong(b: &mut BoCuc, k: &Co, rong: i32, y: i32, con: i32, l: i32) {
    if k.file != 0 { return; }
    let y = if con >= 230 { let y = y + (con - 190) / 2; b.logo_to = v((rong - logo_rong(88, true)) / 2, y, logo_rong(88, true), 88); y + 88 + 30 } else { y + (con - 72).max(0) / 2 };
    let hep = con < 72; b.keo = v(l + 10, y, rong - 2 * l - 20, if hep { 20 } else { 24 }); b.them = v(rong / 2 - 70, y + if hep { 20 } else { 32 }, 140, NUT_CAO);
}
/// Xep cho. Man hinh thap thi moi phan mong di, danh sach nhan phan con lai
pub fn bo_cuc(rong: i32, cao: i32, k: &Co) -> BoCuc {
    let mut b = BoCuc::default(); const L: i32 = 20; const HO: i32 = 10; let r = rong - 2 * L; let thap = cao < 540; let mut y = if thap { 8 } else { 14 };
    let x = L + 2 + logo_rong(48, false) + 14; b.logo = v(L + 2, y + 5, logo_rong(48, false), 48); b.tua = v(x, y, rong - L - 180 - x, 38); b.tom = v(x, y + 38, rong - L - x, 20); b.ba = v(rong - L - NUT_CAO, y, NUT_CAO, NUT_CAO); b.them = v(rong - L - NUT_CAO - 8 - 124, y, 124, NUT_CAO); y += if thap { 64 } else { 70 };
    if k.moi { b.moi = v(L, y, r, 48); b.moi_chu = v(L + 18, y + 14, r - 210, 20); b.cn = v(rong - L - 8 - 170, y + 6, 170, 36); y += 48 + HO }
    let sc = if thap { 46 } else { 52 }; let mut d = cao - if thap { 8 } else { 14 }; b.sua = v(rong - L - 190, d - sc, 190, sc); b.chan = v(L + 4, d - sc / 2 - 10, r - 206, 20); d -= sc + if thap { 8 } else { 14 };
    // man hinh thap ma dang xem chi tiet: the tuy chon tam nhuong cho
    let tuy = !k.word && !(thap && k.chi_tiet > 0);
    if tuy { d -= xep_tuy(&mut b, k, r, L, d, thap) + HO; }
    if k.chi_tiet > 0 { let c = (k.chi_tiet * 18 + 24).min((d - y) * 45 / 100).max(56); b.ct = v(L, d - c, r, c); d -= c + HO }
    // the danh sach chi cao vua du; con du cho thi hien cau moi keo them file
    let can = k.file as i32 * DONG + 12; let con = d - y; let c = if k.file == 0 { con } else { can.min(con) }; b.ds = v(L, y, r, c); if k.file > 0 && !k.word && con - c >= 28 { b.keo = v(L, y + c + 6, r, 20) }
    xep_trong(&mut b, k, rong, y, con, L);
    b
}

#[cfg(test)]
mod thu {
    use super::*;
    fn kiem_bo_cuc(w: i32, h: i32, k: Co) {
        let b = bo_cuc(w, h, &k); let ten = format!("{w}x{h} {k:?} {b:?}");
        let to: Vec<V> = [b.moi, b.ds, b.ct, b.tuy, b.sua].into_iter().filter(V::co).collect();
        for x in to.windows(2) { assert!(x[0].y + x[0].c <= x[1].y, "{ten}") }
        assert!(b.tom.y + b.tom.c <= to[0].y, "{ten}"); assert!(b.ds.c >= 60, "{ten}");
        for x in [b.logo, b.logo_to, b.tua, b.tom, b.them, b.ba, b.moi, b.moi_chu, b.cn, b.ds, b.keo, b.ct, b.tuy, b.fm, b.mau[0], b.mau[1], b.mau[2], b.nc, b.nl, b.ng, b.th, b.chan, b.sua] { assert!(x.x >= 0 && x.y >= 0 && x.c >= 0 && x.x + x.r <= w && x.y + x.c <= h, "{x:?} {ten}") }
        for (a, c) in [(b.ng, b.th), (b.chan, b.sua), (b.moi_chu, b.cn), (b.them, b.ba)] { if a.co() && c.co() && a.y < c.y + c.c && c.y < a.y + a.c { assert!(a.x + a.r <= c.x, "{a:?} {c:?} {ten}") } }
        let tuy = !k.word && !(h < 540 && k.chi_tiet > 0); assert_eq!(b.tuy.co(), tuy);
        for m in b.mau { assert_eq!(m.co(), k.form && tuy); if m.co() { assert!(m.y >= b.fm.y + b.fm.c && m.y + m.c <= b.nc.y && m.r >= 150, "{ten}") } }
        if b.ng.co() { assert!(b.ng.y >= b.nl.y + b.nl.c && b.ng.y + b.ng.c <= b.tuy.y + b.tuy.c, "{ten}") }
        assert_eq!(b.ng.co(), k.nguon && tuy); assert!(b.logo.x + b.logo.r <= b.tua.x && b.logo.y + b.logo.c <= to[0].y && b.tua.x + b.tua.r <= if k.file > 0 { b.them.x } else { b.ba.x }, "{ten}");
        assert_eq!(b.logo_to.co(), k.file == 0 && b.ds.c >= 230);
        if k.file == 0 { assert!(!b.logo_to.co() || b.logo_to.y >= b.ds.y && b.logo_to.y + b.logo_to.c <= b.keo.y, "{ten}"); assert!(b.keo.y >= b.ds.y && b.keo.y + b.keo.c <= b.them.y && b.them.y + b.them.c <= b.ds.y + b.ds.c, "{ten}") }
        assert_eq!(b.ct.co(), k.chi_tiet > 0);
    }
    /// Man hinh thap nhat (640 x 480 tru vien) toi co mo dau: khong gi de len nhau, khong gi ra ngoai, danh sach con it nhat gan mot dong
    #[test] fn bo_cuc_du_cho() {
        for (w, h) in [(624, 441), (704, 601), (1300, 900)] { for i in 0..64 { for file in [0, 1, 3, 30] {
            kiem_bo_cuc(w, h, Co { file, moi: i & 1 > 0, nguon: i & 2 > 0, chi_tiet: if i & 4 > 0 && file > 0 { [1, 40][i / 16 % 2] } else { 0 }, word: i & 8 > 0, form: i & 32 > 0 });
        } } }
    }
    /// Logo va font nhung dung co: file hong thi cua so mat logo hoac roi ve Segoe UI ma khong ai bao
    #[test] fn logo_va_font() { let a = cham_logo(); assert_eq!(a.len(), (LOGO.0 * LOGO.1) as usize); let d = a.iter().filter(|&&x| x >> 24 > 200).count(); assert!((40_000..200_000).contains(&d), "{d}"); assert_eq!(ten_font(), "TDE UI"); assert_eq!((logo_rong(314, true), logo_rong(314, false)), (1001, 285)) }
    #[test] fn mau_sac() { assert_eq!(dao(0x0B66E4), 0xE4660B); assert_eq!(tron_mau(0, 0xffffff, 50), 0x7f7f7f); assert_eq!(tron_mau(0x123456, 0, 0), 0x123456) }
}
