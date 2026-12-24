//! Chu Viet trong cong thuc. MathType chi ve duoc bang ma Tay Au, nen moi chu Viet nam o mot o cua font rieng (be rong lay theo Palatino Linotype).
//! Anh trong Word thi doi sang Palatino Linotype that cua Windows: may khong cai TDE Tools van xem va in dung.
use crate::{bangviet::BANG, taicho::w};
use std::{fs, path::PathBuf, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{Graphics::Gdi::*, System::Registry::*, UI::WindowsAndMessaging::*};

/// Chu thuong va chu hoa hai font: mot font thi thieu o, phai dung ca nhung o MathType tuong la dau phep tinh nen gian chu
pub const FONT: [&str; 2] = ["MTNhanhViet", "MTNhanhHoa"];
const TTF: [&[u8]; 2] = [include_bytes!("../khuon/viet0.ttf"), include_bytes!("../khuon/viet1.ttf")];
const GIAY_PHEP: &[u8] = include_bytes!("../khuon/viet-OFL.txt");
const KHOA: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Fonts";

/// Ghep dau roi (Unicode to hop) thanh chu dung san
pub fn ghep(t: &str) -> String {
    let mut o: Vec<char> = vec![]; let mut i = 0; let v: Vec<char> = t.chars().collect();
    let dau = |c: char| matches!(c as u32, 0x300..=0x303 | 0x306 | 0x309 | 0x31b | 0x323);
    while i < v.len() {
        let mut c = v[i]; let mut e = i + 1; while e < v.len() && dau(v[e]) { e += 1 }
        let mut d = v[i + 1..e].to_vec(); d.sort_by_key(|x| !matches!(*x as u32, 0x302 | 0x306 | 0x31b));      // mu, trang, moc truoc; thanh sau
        let mut le = vec![];
        for x in d { match BANG.iter().find(|b| b.4 == c && b.5 == x as u32) { Some(b) => c = b.0, None => le.push(x) } }
        o.push(c); o.extend(le); i = e;
    }
    o.into_iter().collect()
}
/// (font, o). Dau + - = , : ; / * de lai cho Euclid: trong font rieng MathType cung gian ra
pub fn o_chu(c: char) -> Option<(usize, u8)> {
    if let Some(b) = BANG.iter().find(|b| b.0 == c) { return Some((b.1, b.2)); }
    (c.is_ascii_alphanumeric() || " ().!?\"'".contains(c)).then_some((0, c as u8))
}
pub fn co_viet(t: &str) -> bool { t.chars().any(|c| BANG.iter().any(|b| b.0 == c)) }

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

/// Doi chu font rieng trong anh sang Palatino Linotype, bang ma Viet 1258
pub fn sua_anh(b: Vec<u8>) -> Vec<u8> { if con_font(&b) { doi(&b).unwrap_or(b) } else { b } }
fn doi(b: &[u8]) -> Option<Vec<u8>> {
    let u = |d: &[u8], i: usize| d.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]));
    let mut ob: Vec<Option<Option<Option<usize>>>> = vec![]; let mut dang = None; let mut o: Vec<Vec<u8>> = vec![];       // o vat the: None trong, Some(Some(font rieng nao)) la font
    for (f, d) in lenh(b)? {
        let mut d = d.to_vec(); let mut them = None;
        match f {
            0x2fb => { let v = la_font(&d); if v.is_some() { d.truncate(18); d[13] = 163; d.extend(b"Palatino Linotype\0"); d.resize(50, 0) } them = Some(Some(v)) }
            0x2fa | 0x2fc | 0xf7 | 0x1f9 | 0x142 | 0x6ff => them = Some(None),
            0x12d => if let Some(Some(v)) = ob.get(u(&d, 0)? as usize)? { dang = *v },
            0x1f0 => *ob.get_mut(u(&d, 0)? as usize)? = None,
            0x521 if dang.is_some() => return None,
            0xa32 if dang.is_some() => {
                let (n, co) = (u(&d, 4)? as usize, u(&d, 6)?); let p = if co & 6 != 0 { 16 } else { 8 }; let q = p + n + n % 2;
                let (mut s, mut dx) = (vec![], vec![]);
                for i in 0..n {
                    let c = *d.get(p + i)?; let m = BANG.iter().find(|x| Some(x.1) == dang && x.2 == c).map_or(vec![c], |x| x.3.to_vec());
                    dx.extend(d.get(q + 2 * i..q + 2 * i + 2)?); dx.extend(vec![0; 2 * (m.len() - 1)]); s.extend(m);
                }
                let mut m = d[..4].to_vec(); m.extend((s.len() as u16).to_le_bytes()); m.extend(&d[6..p]); if s.len() % 2 == 1 { s.push(0) } m.extend(s); m.extend(dx); d = m;
            }
            _ => {}
        }
        if let Some(t) = them { match ob.iter().position(|x| x.is_none()) { Some(i) => ob[i] = Some(t), None => ob.push(Some(t)) } }
        let mut r = ((d.len() / 2 + 3) as u32).to_le_bytes().to_vec(); r.extend(f.to_le_bytes()); r.extend(d); o.push(r);
    }
    let mut h = b[..40].to_vec(); let tong = o.iter().map(|x| x.len()).sum::<usize>() / 2 + 9; let lon = o.iter().map(|x| x.len() / 2).max()?;
    h[28..32].copy_from_slice(&(tong as u32).to_le_bytes()); h[34..38].copy_from_slice(&(lon as u32).to_le_bytes()); h.extend(o.concat()); Some(h)
}

// ---------------------------------------------------------------- cai font cho rieng nguoi dung
unsafe extern "system" fn thay(_: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, p: isize) -> i32 { *(p as *mut bool) = true; 0 }
/// Windows da co ca hai font
pub fn co_font() -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    *C.get_or_init(|| unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let du = FONT.iter().all(|t| {
            let mut l: LOGFONTW = std::mem::zeroed(); l.lfCharSet = DEFAULT_CHARSET; for (i, x) in t.encode_utf16().enumerate() { l.lfFaceName[i] = x }
            let mut co = false; EnumFontFamiliesExW(dc, &l, Some(thay), &mut co as *mut bool as isize, 0); co
        });
        DeleteDC(dc); du
    })
}
fn cho() -> Result<PathBuf, String> { Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("không thấy LOCALAPPDATA")?).join(r"Microsoft\Windows\Fonts")) }
pub fn da_cai() -> bool { cho().is_ok_and(|g| FONT.iter().all(|t| g.join(format!("{t}.ttf")).exists())) }
/// MathType, Word dang mo cung nhan ra font ngay
fn bao_font() { unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_FONTCHANGE, 0, 0, SMTO_ABORTIFHUNG, 1000, null_mut()); } }
fn muc(k: usize) -> String { format!("{} (TrueType)", FONT[k]) }
pub fn cai() -> Result<(), String> {
    let g = cho()?; let e = |e: std::io::Error| format!("không cài được font tiếng Việt: {e}");
    fs::create_dir_all(&g).map_err(e)?; let _ = fs::write(g.join("MTNhanhViet-OFL.txt"), GIAY_PHEP);
    for k in 0..2 {
        let f = g.join(format!("{}.ttf", FONT[k])); let v = w(&f.to_string_lossy());
        if fs::read(&f).ok().as_deref() != Some(TTF[k]) { unsafe { RemoveFontResourceW(v.as_ptr()) }; fs::write(&f, TTF[k]).map_err(e)? }
        unsafe {
            if RegSetKeyValueW(HKEY_CURRENT_USER, w(KHOA).as_ptr(), w(&muc(k)).as_ptr(), REG_SZ, v.as_ptr() as _, v.len() as u32 * 2) != 0 { return Err("không ghi được font tiếng Việt vào Windows".into()); }
            if AddFontResourceW(v.as_ptr()) == 0 { return Err("Windows không nhận font tiếng Việt".into()); }
        }
    }
    bao_font(); Ok(())
}
pub fn go() {
    let Ok(g) = cho() else { return }; let fs_: Vec<_> = FONT.iter().map(|t| g.join(format!("{t}.ttf"))).collect(); if !fs_.iter().any(|f| f.exists()) { return; }
    for (k, f) in fs_.iter().enumerate() { unsafe { let v = w(&f.to_string_lossy()); for _ in 0..20 { if RemoveFontResourceW(v.as_ptr()) == 0 { break; } } RegDeleteKeyValueW(HKEY_CURRENT_USER, w(KHOA).as_ptr(), w(&muc(k)).as_ptr()); } }
    bao_font(); for f in fs_ { let _ = fs::remove_file(f); } let _ = fs::remove_file(g.join("MTNhanhViet-OFL.txt"));
}
