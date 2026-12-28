//! Chu Viet trong cong thuc. MathType chi ve duoc bang ma Tay Au, nen moi chu Viet nam o mot o cua font rieng (be rong lay theo Palatino Linotype).
//! Anh trong Word thi doi sang Palatino Linotype that cua Windows: may khong cai TDE Tools van xem va in dung.
use crate::{bangviet::BANG, taicho::w};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{Graphics::Gdi::*, System::Registry::*, UI::WindowsAndMessaging::*};

/// Chu thuong va chu hoa hai font: mot font thi thieu o, phai dung ca nhung o MathType tuong la dau phep tinh nen gian chu
/// Hai font sau (dung va nghieng) net manh nhu Euclid, cho chu go thang trong cua so MathType: dung canh chu Euclid nen Palatino trong day va lech
pub const FONT: [&str; 4] = ["MTNhanhViet", "MTNhanhHoa", "MTNhanhMong", "MTNhanhMongHoa"];
pub const MONG: usize = 2;
const TTF: [&[u8]; 2] = [include_bytes!("../khuon/viet0.ttf"), include_bytes!("../khuon/viet1.ttf")];
const TTF_MONG: [[&[u8]; 2]; 2] = [[include_bytes!("../khuon/viet2.ttf"), include_bytes!("../khuon/viet2i.ttf")], [include_bytes!("../khuon/viet3.ttf"), include_bytes!("../khuon/viet3i.ttf")]];
const GIAY_PHEP: &[u8] = include_bytes!("../khuon/viet-OFL.txt"); const GIAY_PHEP_MONG: &[u8] = include_bytes!("../khuon/mong-LICENSE.txt");
/// (file, muc trong registry, noi dung)
fn moi_font() -> Vec<(String, String, &'static [u8])> {
    let mut o: Vec<_> = (0..MONG).map(|k| (format!("{}.ttf", FONT[k]), format!("{} (TrueType)", FONT[k]), TTF[k])).collect();
    for k in 0..2 { let t = FONT[MONG + k]; o.push((format!("{t}.ttf"), format!("{t} (TrueType)"), TTF_MONG[k][0])); o.push((format!("{t}-Italic.ttf"), format!("{t} Italic (TrueType)"), TTF_MONG[k][1])); }
    o
}
const KHOA: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Fonts";

static MAP_CHU: OnceLock<HashMap<char, (usize, u8)>> = OnceLock::new();
static MAP_GHEP: OnceLock<HashMap<(char, u32), char>> = OnceLock::new();
static MAP_O: OnceLock<HashMap<(usize, u8), &[u8]>> = OnceLock::new();
fn map_chu() -> &'static HashMap<char, (usize, u8)> { MAP_CHU.get_or_init(|| BANG.iter().map(|b| (b.0, (b.1, b.2))).collect()) }
fn map_ghep() -> &'static HashMap<(char, u32), char> { MAP_GHEP.get_or_init(|| BANG.iter().map(|b| ((b.4, b.5), b.0)).collect()) }
fn map_o() -> &'static HashMap<(usize, u8), &'static [u8]> { MAP_O.get_or_init(|| BANG.iter().map(|b| ((b.1, b.2), b.3)).collect()) }
/// Ghep dau roi (Unicode to hop) thanh chu dung san
pub fn ghep(t: &str) -> String {
    let mut o: Vec<char> = vec![]; let mut i = 0; let v: Vec<char> = t.chars().collect(); let map = map_ghep();
    let dau = |c: char| matches!(c as u32, 0x300..=0x303 | 0x306 | 0x309 | 0x31b | 0x323);
    while i < v.len() {
        let mut c = v[i]; let mut e = i + 1; while e < v.len() && dau(v[e]) { e += 1 }
        let mut d = v[i + 1..e].to_vec(); d.sort_by_key(|x| !matches!(*x as u32, 0x302 | 0x306 | 0x31b));      // mu, trang, moc truoc; thanh sau
        let mut le = vec![];
        for x in d { if let Some(&m) = map.get(&(c, x as u32)) { c = m } else { le.push(x) } }
        o.push(c); o.extend(le); i = e;
    }
    o.into_iter().collect()
}
/// (font, o). Dau + - = , : ; / * de lai cho Euclid: trong font rieng MathType cung gian ra
pub fn o_chu(c: char) -> Option<(usize, u8)> {
    if let Some(&x) = map_chu().get(&c) { return Some(x); }
    (c.is_ascii_alphanumeric() || " ().!?\"'".contains(c)).then_some((0, c as u8))
}
pub fn co_viet(t: &str) -> bool { let m = map_chu(); t.chars().any(|c| m.contains_key(&c)) }

// ---------------------------------------------------------------- anh WMF
fn la_font(d: &[u8]) -> Option<usize> { FONT.iter().position(|f| d.get(18..).and_then(|x| x.strip_prefix(f.as_bytes())).is_some_and(|x| x.first() == Some(&0))) }
fn lenh(b: &[u8]) -> Option<Vec<(u16, &[u8])>> {
    if b.len() < 46 || b[..4] != [0xd7, 0xcd, 0xc6, 0x9a] { return None; }
    let (mut p, mut o) = (40, vec![]);
    loop {
        let n = 2 * u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?) as usize; let f = u16::from_le_bytes([*b.get(p + 4)?, *b.get(p + 5)?]);
        if n < 6 { return None; }
        o.push((f, b.get(p + 6..p + n)?)); p += n; if f == 0 { return Some(o); }
    }
}
/// Anh con ve bang font rieng (nguoi dung vua sua cong thuc trong MathType): can ve lai
pub fn con_font(b: &[u8]) -> bool { lenh(b).is_some_and(|v| v.iter().any(|(f, d)| *f == 0x2fb && la_font(d).is_some())) }

/// Font ky hieu cua bo Euclid: ngoac, can, dau tru...
const KY_HIEU: [&[u8]; 5] = [b"Wingdings\0", b"Euclid Symbol\0", b"Euclid Extra\0", b"Euclid Math One\0", b"Euclid Math Two\0"];
/// Cho ghi bang ma (lfCharSet) cua cac font ky hieu MathType de la 1. Tren man hinh va khi in thi khong sao, nhung luc Word xuat PDF no tim font theo so nay: phai la 2 (SYMBOL_CHARSET), khong thi no lay Calibri va mat ngoac
fn cho_bang_ma(b: &[u8]) -> Vec<usize> {
    let (mut p, mut o) = (40, vec![]); if !b.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) { return o; }
    while let Some(d) = b.get(p..p + 6) {
        let n = 2 * u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize; if n < 6 || b.len() - p < n { break; }
        if d[4..] == [0xfb, 2] && n > 24 && b[p + 19] == 1 && KY_HIEU.iter().any(|t| b[p + 24..p + n].starts_with(t)) { o.push(p + 19) } p += n;
    } o
}
pub fn sai_bang_ma(b: &[u8]) -> bool { !cho_bang_ma(b).is_empty() }
pub fn sua_bang_ma(b: &mut [u8]) { for i in cho_bang_ma(b) { b[i] = 2 } }

/// Duong net mot o cua font manh, don vi 1/2048 co chu, y huong len: tung vong kin
fn net(k: usize, ng: bool, o: u8) -> Option<Vec<Vec<(i32, i32)>>> {
    unsafe {
        let dc = CreateCompatibleDC(null_mut()); let t = w(FONT[k]); let f = CreateFontW(-2048, 0, 0, 0, 400, ng as u32, 0, 0, ANSI_CHARSET as u32, OUT_TT_ONLY_PRECIS as u32, 0, 0, 0, t.as_ptr()); let cu = SelectObject(dc, f);
        let mut ten = [0u16; 40]; GetTextFaceW(dc, 40, ten.as_mut_ptr()); SetTextAlign(dc, TA_BASELINE); SetBkMode(dc, TRANSPARENT as i32);
        BeginPath(dc); TextOutA(dc, 0, 0, &o, 1); EndPath(dc); FlattenPath(dc);
        let n = GetPath(dc, null_mut(), null_mut(), 0); let (mut d, mut loai) = (vec![windows_sys::Win32::Foundation::POINT { x: 0, y: 0 }; n.max(0) as usize], vec![0u8; n.max(0) as usize]); if n > 0 { GetPath(dc, d.as_mut_ptr(), loai.as_mut_ptr(), n); }
        SelectObject(dc, cu); DeleteObject(f); DeleteDC(dc);
        if n <= 0 || ten[..t.len()] != t[..] { return None; }
        let mut v: Vec<Vec<(i32, i32)>> = vec![]; for (p, l) in d.iter().zip(&loai) { if *l == PT_MOVETO as u8 { v.push(vec![]) } v.last_mut()?.push((p.x, -p.y)) }
        Some(v)
    }
}
/// Doi chu font rieng trong anh. Palatino Linotype, bang ma Viet 1258, cho chu trong $...$; duong net cho chu go thang (font manh, may khac khong co)
pub fn sua_anh(b: Vec<u8>) -> Vec<u8> { if con_font(&b) { doi(&b).unwrap_or(b) } else { b } }
fn u2(d: &[u8], i: usize) -> Option<u16> { d.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]])) }
type Vat = Option<Option<(usize, i32, bool)>>;        // None trong, Some(Some(font rieng nao, co, nghieng)) la font
struct DoiCtx { ob: Vec<Option<Vat>>, dang: Option<(usize, i32, bool)>, cho: (i32, i32), mau: [u8; 4], can: u16, o: Vec<Vec<u8>>, them_vat: u16 }
fn doi_font(d: &mut Vec<u8>) -> Option<Vat> {
    let v = la_font(d);
    if let Some(k) = v { d.truncate(18); if k < MONG { d[13] = 163; d.extend(b"Palatino Linotype\0") } else { d.extend(b"Euclid\0") } d.resize(50, 0) }
    let co = -(u2(d, 0)? as i16 as i32);
    Some(Some(v.map(|k| (k, co, d[10] != 0))))
}
impl DoiCtx {
    fn ghi(&mut self, f: u16, d: &[u16]) { let mut r = (d.len() as u32 + 3).to_le_bytes().to_vec(); r.extend(f.to_le_bytes()); for x in d { r.extend(x.to_le_bytes()) } self.o.push(r); }
    fn chu_mong(&mut self, d: &[u8]) -> Option<()> {
        let (k, co, ng) = self.dang?; let (n, c6) = (u2(d, 4)? as usize, u2(d, 6)?); let p = if c6 & 6 != 0 { 16 } else { 8 }; let q = p + n + n % 2;
        if self.can != 0x19 || co <= 0 { return None; }       // MathType luon viet tai cho dang dung, theo chan chu
        let trong = |ob: &Vec<Option<Vat>>, bo: Option<usize>| (0..).find(|i| Some(*i) != bo && ob.get(*i).is_none_or(Option::is_none)).unwrap();
        let but = trong(&self.ob, None); let son = trong(&self.ob, Some(but));
        self.ghi(0x1e, &[]); self.ghi(0x2fa, &[5, 0, 0, 0, 0]); self.ghi(0x2fc, &[0, u16::from_le_bytes([self.mau[0], self.mau[1]]), self.mau[2] as u16, 0]); self.ghi(0x12d, &[but as u16]); self.ghi(0x12d, &[son as u16]); self.ghi(0x106, &[2]);
        for i in 0..n {
            let tl = |x: i32| (x * co + 1024).div_euclid(2048);
            let mut v: Vec<Vec<(i32, i32)>> = net(k, ng, *d.get(p + i)?)?.iter().map(|v| v.iter().map(|&(x, y)| (self.cho.0 + tl(x), self.cho.1 - tl(y))).collect()).collect();
            for x in &mut v { x.dedup(); if x.len() > 1 && x.first() == x.last() { x.pop(); } }
            v.retain(|x| x.len() > 2);
            let mut m = vec![v.len() as u16]; m.extend(v.iter().map(|x| x.len() as u16)); m.extend(v.iter().flatten().flat_map(|&(x, y)| [x as i16 as u16, y as i16 as u16])); self.ghi(0x538, &m);
            self.cho.0 += u2(d, q + 2 * i)? as i16 as i32;
        }
        self.ghi(0x127, &[u16::MAX]); self.ghi(0x1f0, &[but as u16]); self.ghi(0x1f0, &[son as u16]); self.ghi(0x214, &[self.cho.1 as i16 as u16, self.cho.0 as i16 as u16]); self.them_vat = 2;
        Some(())
    }
    fn chu_thuong(&mut self, d: &mut Vec<u8>) -> Option<()> {
        let (n, co) = (u2(d, 4)? as usize, u2(d, 6)?); let p = if co & 6 != 0 { 16 } else { 8 }; let q = p + n + n % 2;
        let (mut s, mut dx) = (vec![], vec![]);
        for i in 0..n {
            let c = *d.get(p + i)?; let m = self.dang.and_then(|x| map_o().get(&(x.0, c)).copied()).map_or_else(|| vec![c], <[u8]>::to_vec);
            dx.extend(d.get(q + 2 * i..q + 2 * i + 2)?); dx.extend(vec![0; 2 * (m.len() - 1)]); s.extend(m);
        }
        let mut m = d[..4].to_vec(); m.extend((s.len() as u16).to_le_bytes()); m.extend(&d[6..p]); if s.len() % 2 == 1 { s.push(0) } m.extend(s); m.extend(dx); *d = m;
        Some(())
    }
}
fn doi(b: &[u8]) -> Option<Vec<u8>> {
    let mut c = DoiCtx { ob: vec![], dang: None, cho: (0, 0), mau: [0; 4], can: 0, o: vec![], them_vat: 0 };
    for (f, d) in lenh(b)? {
        let mut d = d.to_vec(); let mut them: Option<Vat> = None;
        match f {
            0x2fb => them = Some(doi_font(&mut d)?),
            0x2fa | 0x2fc | 0xf7 | 0x1f9 | 0x142 | 0x6ff => them = Some(None),
            0x12d => if let Some(Some(v)) = c.ob.get(u2(&d, 0)? as usize)? { c.dang = *v },
            0x1f0 => *c.ob.get_mut(u2(&d, 0)? as usize)? = None,
            0x12e => c.can = u2(&d, 0)?,
            0x209 => c.mau.copy_from_slice(d.get(..4)?),
            0x214 => c.cho = (u2(&d, 2)? as i16 as i32, u2(&d, 0)? as i16 as i32),
            0x521 if c.dang.is_some() => return None,
            0xa32 if c.dang.is_some_and(|(k, ..)| k >= MONG) => { c.chu_mong(&d)?; continue; }
            0xa32 if c.dang.is_some() => { c.chu_thuong(&mut d)?; }
            _ => {}
        }
        if let Some(t) = them { match c.ob.iter().position(Option::is_none) { Some(i) => c.ob[i] = Some(t), None => c.ob.push(Some(t)) } }
        let mut r = ((d.len() / 2 + 3) as u32).to_le_bytes().to_vec(); r.extend(f.to_le_bytes()); r.extend(d); c.o.push(r);
    }
    let mut h = b[..40].to_vec(); let vat = u2(b, 32)? + c.them_vat; h[32..34].copy_from_slice(&vat.to_le_bytes()); let tong = c.o.iter().map(Vec::len).sum::<usize>() / 2 + 9; let lon = c.o.iter().map(|x| x.len() / 2).max()?;
    h[28..32].copy_from_slice(&(tong as u32).to_le_bytes()); h[34..38].copy_from_slice(&(lon as u32).to_le_bytes()); h.extend(c.o.concat()); Some(h)
}

// ---------------------------------------------------------------- cai font cho rieng nguoi dung
unsafe extern "system" fn thay(_: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, p: isize) -> i32 { *(p as *mut bool) = true; 0 }
/// Windows da co hai font chu thuong, chu hoa
pub fn co_font() -> bool { static C: OnceLock<bool> = OnceLock::new(); *C.get_or_init(|| co(&FONT[..MONG])) }
/// Co them hai font manh
pub fn co_mong() -> bool { static C: OnceLock<bool> = OnceLock::new(); *C.get_or_init(|| co(&FONT[MONG..])) }
fn co(ten: &[&str]) -> bool {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let du = ten.iter().all(|t| {
            let mut l: LOGFONTW = std::mem::zeroed(); l.lfCharSet = DEFAULT_CHARSET; for (i, x) in t.encode_utf16().enumerate() { l.lfFaceName[i] = x }
            let mut co = false; EnumFontFamiliesExW(dc, &l, Some(thay), &mut co as *mut bool as isize, 0); co
        });
        DeleteDC(dc); du
    }
}
fn cho() -> Result<PathBuf, String> { Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("không thấy LOCALAPPDATA")?).join(r"Microsoft\Windows\Fonts")) }
/// Nguoi dung da chon cai phan tieng Viet. Chi xet hai font dau: ban truoc 2026.12.15 chua co font manh, cap nhat len phai cai them chu khong go
pub fn da_cai() -> bool { cho().is_ok_and(|g| FONT[..MONG].iter().all(|t| g.join(format!("{t}.ttf")).exists())) }
/// MathType, Word dang mo cung nhan ra font ngay
fn bao_font() { unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_FONTCHANGE, 0, 0, SMTO_ABORTIFHUNG, 1000, null_mut()); } }
/// Ghi file font: ưu tiên thay nguyên tử; nếu Word/MathType đang giữ file thì thử ghi đè tại chỗ như bản cũ,
/// cuối cùng vẫn không được mà file cũ còn đó (font chỉ khác metadata) thì giữ bản cũ để cập nhật không gãy.
/// Trả về false khi giữ bản cũ.
fn dat_font(f: &Path, ttf: &[u8]) -> std::io::Result<bool> {
    let bi_giu = |e: &std::io::Error| matches!(e.raw_os_error(), Some(5 | 32 | 33));
    match crate::taicho::ghi_thay(f, ttf) {
        Ok(()) => Ok(true),
        Err(e) if bi_giu(&e) => match fs::write(f, ttf) {
            Ok(()) => Ok(true),
            Err(e2) if bi_giu(&e2) && f.exists() => Ok(false),
            Err(e2) => Err(e2),
        },
        Err(e) => Err(e),
    }
}
pub fn cai() -> Result<(), String> {
    let g = cho()?; let e = |e: std::io::Error| format!("không cài được font tiếng Việt: {e}");
    fs::create_dir_all(&g).map_err(e)?; let _ = fs::write(g.join("MTNhanhViet-OFL.txt"), GIAY_PHEP); let _ = fs::write(g.join("MTNhanhMong-LICENSE.txt"), GIAY_PHEP_MONG);
    let mut giu_cu = vec![];
    for (ten, muc, ttf) in moi_font() {
        let f = g.join(&ten); let v = w(&f.to_string_lossy());
        if fs::read(&f).ok().as_deref() != Some(ttf) {
            unsafe { RemoveFontResourceW(v.as_ptr()) };
            if !dat_font(&f, ttf).map_err(e)? { giu_cu.push(ten.clone()); }
        }
        unsafe {
            if RegSetKeyValueW(HKEY_CURRENT_USER, w(KHOA).as_ptr(), w(&muc).as_ptr(), REG_SZ, v.as_ptr() as _, v.len() as u32 * 2) != 0 { return Err("không ghi được font tiếng Việt vào Windows".into()); }
            if AddFontResourceW(v.as_ptr()) == 0 { return Err("Windows không nhận font tiếng Việt".into()); }
        }
    }
    if !giu_cu.is_empty() { crate::nhatky::ghi(&format!("font tiếng Việt đang được chương trình khác dùng, giữ bản cũ: {}", giu_cu.join(", "))); }
    bao_font(); Ok(())
}
pub fn go() {
    let Ok(g) = cho() else { return }; let fs_: Vec<_> = moi_font().into_iter().map(|(t, m, _)| (g.join(t), m)).collect(); if !fs_.iter().any(|f| f.0.exists()) { return; }
    for (f, muc) in &fs_ { unsafe { let v = w(&f.to_string_lossy()); for _ in 0..20 { if RemoveFontResourceW(v.as_ptr()) == 0 { break; } } RegDeleteKeyValueW(HKEY_CURRENT_USER, w(KHOA).as_ptr(), w(muc).as_ptr()); } }
    bao_font(); for (f, _) in fs_ { let _ = fs::remove_file(f); } for t in ["MTNhanhViet-OFL.txt", "MTNhanhMong-LICENSE.txt"] { let _ = fs::remove_file(g.join(t)); }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn dat_font_khi_bi_giu() {
        use std::os::windows::fs::OpenOptionsExt;
        let g = std::env::temp_dir().join(format!("mtn_font_{}", std::process::id())); let _ = fs::remove_dir_all(&g); fs::create_dir_all(&g).unwrap();
        let f = g.join("a.ttf"); fs::write(&f, b"cu").unwrap();
        { let _h = fs::OpenOptions::new().read(true).share_mode(1).open(&f).unwrap(); assert!(!dat_font(&f, b"moi").unwrap()); assert_eq!(fs::read(&f).unwrap(), b"cu"); }
        assert!(dat_font(&f, b"moi").unwrap()); assert_eq!(fs::read(&f).unwrap(), b"moi");
        assert_eq!(fs::read_dir(&g).unwrap().count(), 1, "không để lại file tạm");
        fs::remove_dir_all(&g).unwrap();
    }
    /// Can MathType: cargo test anh_mong -- --ignored
    #[test] #[ignore] fn anh_mong() {
        for t in ["viet2", "viet2i", "viet3", "viet3i"] { assert!(unsafe { AddFontResourceW(w(&format!(r"{}\khuon\{t}.ttf", env!("CARGO_MANIFEST_DIR"))).as_ptr()) } > 0); }
        let m = crate::mt::May::mo().unwrap(); let g = std::env::temp_dir().join("mong"); fs::create_dir_all(&g).unwrap();
        for (ten, ng, tex) in [("nghieng", true, r"h\text{ư}\text{ơ}ng"), ("dung", false, r"\text{h}\text{ư}\text{ơ}\text{ng}"), ("nguyen", true, r"nguy\text{ễ}n"), ("mu", true, r"\frac{\text{ở}}{x^{\text{ộ}}}\text{Ễ}")] {
            let mut e = crate::mtef::tu_tex(tex).unwrap();
            for f in 0..2 { let cu = [FONT[f].as_bytes(), &[0, 8]].concat(); if let Some(i) = e.windows(cu.len()).position(|x| x == cu) { let j = i + cu.len(); let so = e[j]; e.splice(i..j + 2, [FONT[MONG + f].as_bytes(), &[0, 8, so, 2 * ng as u8]].concat()); } }
            let a = m.ve(&e).unwrap(); fs::write(g.join(format!("{ten}.wmf")), &a.wmf).unwrap(); assert!(!con_font(&a.wmf), "{ten}"); assert!(lenh(&a.wmf).unwrap().iter().any(|x| x.0 == 0x538), "{ten}");
        }
        for t in ["viet2", "viet2i", "viet3", "viet3i"] { unsafe { RemoveFontResourceW(w(&format!(r"{}\khuon\{t}.ttf", env!("CARGO_MANIFEST_DIR"))).as_ptr()); } }
    }
    /// N2: WMF dùng font Việt riêng phải được đổi sang Palatino Linotype và bảng mã 1258 khi xuất ảnh
    #[test] fn sua_anh_doi_font_rieng() {
        let mut font = vec![0u8; 18]; font[8] = 144; font[9] = 1; font.extend(b"MTNhanhViet"); font.push(0); font.resize(50, 0);
        let b = crate::bangviet::BANG.iter().find(|x| x.0 == 'ư' && x.1 == 0).unwrap();
        let wmf = crate::lo::dung_wmf(&[crate::lo::Net::Chu { font, c: b.2, x: 100, y: 200, dx: 100 }], (0, 0, 500, 300), &[0, 1, 2]);
        assert!(con_font(&wmf)); let ra = sua_anh(wmf.clone()); assert_ne!(ra, wmf);
        assert!(ra.windows(b"Palatino Linotype".len()).any(|x| x == b"Palatino Linotype"));
        assert!(!con_font(&ra));
    }
}
