//! Ve gop: MathType ton thoi gian theo SO LAN GOI chu khong theo do dai, nen xep nhieu cong thuc vao mot lan goi, moi cai trong mot khung, roi cat rieng ra.
//! Bat ky dieu gi khong khop thi tra ve None, noi goi se chia doi nhom hoac ve le.
use crate::mt::{Anh, May, KIEU, PHAN_DAU};
use std::{collections::HashMap, ffi::c_void};

pub fn u16_(b: &[u8], i: usize) -> Option<usize> { b.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize) }
fn i16_(b: &[u8], i: usize) -> Option<i32> { u16_(b, i).map(|x| x as u16 as i16 as i32) }

// ---------------------------------------------------------------- MTEF
/// So nguyen mot byte, hoac 255 roi hai byte: (gia tri, vi tri sau no)
pub fn so(m: &[u8], i: usize) -> Option<(usize, usize)> { let v = *m.get(i)? as usize; if v == 255 { Some((u16_(m, i + 1)?, i + 3)) } else { Some((v, i + 1)) } }
/// Phan day chu (tuy chon 8) nam sau byte tuy chon dai may byte
pub fn day(m: &[u8], i: usize, o: u8) -> Option<usize> { if o & 8 == 0 { return Some(0); } Some(if (*m.get(i)?, *m.get(i + 1)?) == (128, 128) { 6 } else { 2 }) }
fn b_day(m: &[u8], i: &mut usize, o: u8) -> Option<()> { *i += day(m, *i, o)?; Some(()) }
fn b_thuoc(m: &[u8], i: &mut usize) -> Option<()> { if *m.get(*i)? == 7 { *i += 1 } let n = *m.get(*i)? as usize; *i += 1 + 3 * n; Some(()) }
fn b_so(m: &[u8], i: &mut usize) -> Option<usize> { let r = so(m, *i)?; *i = r.1; Some(r.0) }
fn b_chuoi(m: &[u8], i: usize) -> Option<usize> { m.get(i..)?.iter().position(|&x| x == 0).map(|n| i + n + 1) }
fn b_nib(m: &[u8], i: &mut usize) -> Option<()> { let n = *m.get(*i)?; *i += 1; let mut d = 0; while d < n { let v = *m.get(*i)?; *i += 1; for h in [v >> 4, v & 15] { if d < n && h == 15 { d += 1 } } } Some(()) }
/// (het phan dau cua ban ghi, co danh sach con khong)
pub fn ban_ghi(m: &[u8], mut i: usize) -> Option<(usize, bool)> {
    let g = |i: usize| m.get(i).copied();
    let t = g(i)?; i += 1; let mut ds = false;
    match t {
        10..=14 => {}
        1 => {
            let o = g(i)?; i += 1; b_day(m, &mut i, o)?;
            if o & 4 != 0 { i += 2 }
            if o & 2 != 0 { b_thuoc(m, &mut i)? }
            ds = o & 1 == 0
        }
        2 => {
            let o = g(i)?; i += 1; b_day(m, &mut i, o)?; i += 1;
            if o & 0x20 == 0 { i += 2 }
            if o & 4 != 0 { i += 1 }
            if o & 0x10 != 0 { i += 2 }
            ds = o & 1 != 0
        }
        3 => { let o = g(i)?; i += 1; b_day(m, &mut i, o)?; i += 1; if g(i)? & 0x80 != 0 { i += 1 } i += 2; ds = true }
        4 => { let o = g(i)?; i += 1; b_day(m, &mut i, o)?; i += 2; if o & 2 != 0 { b_thuoc(m, &mut i)? } ds = true }
        5 => { let o = g(i)?; i += 1; b_day(m, &mut i, o)?; let (r, c) = (g(i + 3)? as usize, g(i + 4)? as usize); i += 5 + (2 * (r + 1) + 7) / 8 + (2 * (c + 1) + 7) / 8; ds = true }
        6 => { let o = g(i)?; i += 1; b_day(m, &mut i, o)?; i += 1 }
        7 => { i -= 1; b_thuoc(m, &mut i)? }
        8 => { b_so(m, &mut i)?; i += 1 }
        9 => i += match g(i)? { 101 => 3, 100 => 4, _ => 2 },
        15 => { b_so(m, &mut i)?; }
        16 => { let o = g(i)?; i += 1 + if o & 1 != 0 { 8 } else { 6 }; if o & 4 != 0 { i = b_chuoi(m, i)? } }
        17 => { b_so(m, &mut i)?; i = b_chuoi(m, i)? }
        18 => { i += 1; b_nib(m, &mut i)?; b_nib(m, &mut i)?; let n = g(i)?; i += 1; for _ in 0..n { if g(i)? != 0 { i += 1 } i += 1 } }
        19 => i = b_chuoi(m, i)?,
        100.. => { let n = b_so(m, &mut i)?; i += n }
        _ => return None,
    }
    if i > m.len() { None } else { Some((i, ds)) }
}
/// Do sau toi da cua MTEF long nhau: file la khong lam tran stack
const SAU: usize = 100;
fn het_sau(m: &[u8], i: usize, sau: usize) -> Option<usize> {
    if sau > SAU { return None; }
    let (mut j, ds) = ban_ghi(m, i)?;
    if ds { while *m.get(j)? != 0 { j = het_sau(m, j, sau + 1)? } j += 1 }
    Some(j)
}
pub fn het(m: &[u8], i: usize) -> Option<usize> { het_sau(m, i, 0) }
/// Doc lai tu dau den cuoi: phan dau dung chuan, moi ban ghi khop, co it nhat mot doi tuong
pub fn nguyen_ven(m: &[u8]) -> bool {
    let doc = || { let mut i = m.iter().skip(5).position(|&x| x == 0)? + 7; let mut n = 0; while *m.get(i)? != 0 { if matches!(m[i], 1..=5) { n += 1 } i = het(m, i)? } Some(i + 1 == m.len() && n > 0) };
    crate::mt::chuan(m) && doc() == Some(true)
}
/// Than cong thuc (cac doi tuong cap ngoai) neu gop duoc: khong khai font, mau, kieu rieng
pub fn than(m: &[u8]) -> Option<(Vec<u8>, u8)> {
    if m.first() != Some(&5) { return None; }
    let mut i = 5 + m.get(5..)?.iter().position(|&x| x == 0)? + 1; let kieu = *m.get(i)?; i += 1;
    while matches!(m.get(i)?, 17 | 18 | 19 | 100..) { i = ban_ghi(m, i)?.0 }
    if matches!(m.get(i)?, 10) { i += 1 }
    let (mut o, mut sau) = (vec![], 0usize);
    loop {
        let t = *m.get(i)?;
        if t == 0 { i += 1; if sau == 0 { break; } sau -= 1; o.push(0); continue; }
        let (j, ds) = ban_ghi(m, i)?;
        match t {
            8 | 17 | 18 | 19 => return None,
            16 => { if m[i + 1] != 0 || m[i + 2..j].iter().any(|&x| x != 0) { return None; } }      // chi bo khai bao mau den
            15 | 9 => {}
            3 if matches!(m[i + 2], 36 | 37) => return None,                 // khung va gach cheo lan voi khung xep: ve le
            5 if m[j - 1] != 0 || m[j - 2] != 0 => return None,
            _ => o.extend(&m[i..j]),
        }
        if ds { sau += 1 } i = j;
    }
    if o.is_empty() { None } else { Some((o, kieu)) }
}

// ---------------------------------------------------------------- WMF
#[derive(Clone, PartialEq, Debug)]
pub enum Net { Chu { font: Vec<u8>, c: u8, x: i32, y: i32, dx: i32 }, Vach { but: Vec<u8>, a: (i32, i32), b: (i32, i32) }, Da { but: Vec<u8>, co: Vec<u8>, p: Vec<(i32, i32)> } }

fn net_da(d: &[u8], but: &[u8], co: &[u8]) -> Option<Net> {
    let n = i16_(d, 0)? as usize; let mut v = vec![];
    for i in 0..n { v.push((i16_(d, 2 + 4 * i)?, i16_(d, 4 + 4 * i)?)); }
    Some(Net::Da { but: but.to_vec(), co: co.to_vec(), p: v })
}
fn net_chu(d: &[u8], f: &[u8], cp: &mut (i32, i32), o: &mut Vec<Net>) -> Option<()> {
    let n = i16_(d, 4)? as usize;
    if u16_(d, 6)? & 6 != 0 || (i16_(d, 0)?, i16_(d, 2)?) != (0, 0) { return None; }
    for i in 0..n {
        let dx = i16_(d, 8 + n + n % 2 + 2 * i)?; let c = *d.get(8 + i)?;
        if c != 32 { o.push(Net::Chu { font: f.to_vec(), c, x: cp.0, y: cp.1, dx }) }
        cp.0 += dx;
    }
    Some(())
}
/// Tach anh thanh tung ky tu, tung net. Gap lenh la thi thoi
pub fn doc_wmf(w: &[u8]) -> Option<Vec<Net>> {
    let (mut p, mut o) = (40, vec![]); let mut ob: Vec<Option<(usize, Vec<u8>)>> = vec![]; let (mut f, mut but, mut co) = (vec![], vec![], vec![]); let mut cp = (0, 0);
    loop {
        let n = 2 * (u16_(w, p)? | u16_(w, p + 2)? << 16); let fnc = u16_(w, p + 4)?;
        if fnc == 0 { return Some(o); }
        if n < 6 { return None; }
        let d = w.get(p + 6..p + n)?; p += n;
        match fnc {
            0x2fa..=0x2fc => {
                let v = if fnc == 0x2fb { let z = d.get(18..)?.iter().position(|&x| x == 0)?; let mut v = d[..18 + z].to_vec(); v.resize(50, 0); v } else { d.to_vec() };
                match ob.iter().position(Option::is_none) { Some(i) => ob[i] = Some((fnc, v)), None => ob.push(Some((fnc, v))) }
            }
            0x1f0 => *ob.get_mut(u16_(d, 0)?)? = None,
            0x12d => { let (k, v) = ob.get(u16_(d, 0)?)?.clone()?; match k { 0x2fb => f = v, 0x2fa => but = v, _ => co = v } }
            0x214 => cp = (i16_(d, 2)?, i16_(d, 0)?),
            0x213 => { let q = (i16_(d, 2)?, i16_(d, 0)?); o.push(Net::Vach { but: but.clone(), a: cp, b: q }); cp = q }
            0x324 => o.push(net_da(d, &but, &co)?),
            0xa32 => net_chu(d, &f, &mut cp, &mut o)?,
            0x626 | 0x209 | 0x201 | 0x102 | 0x12e | 0x20b | 0x20c | 0x103 | 0x104 | 0x106 | 0x107 => {}
            _ => return None,
        }
    }
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(h: *mut c_void) -> *mut c_void;
    fn CreateFontA(h: i32, w: i32, e: i32, o: i32, we: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, n: *const u8) -> *mut c_void;
    fn SelectObject(d: *mut c_void, o: *mut c_void) -> *mut c_void;
    fn DeleteDC(d: *mut c_void) -> i32;
    fn DeleteObject(o: *mut c_void) -> i32;
    fn GetGlyphOutlineA(d: *mut c_void, c: u32, f: u32, m: *mut [i32; 5], n: u32, b: *mut c_void, mat: *const [i16; 8]) -> u32;
}
pub struct Phong { dc: *mut c_void, f: HashMap<Vec<u8>, *mut c_void>, g: HashMap<Vec<u8>, HashMap<u8, [f64; 4]>> }
/// Khong tra font lai thi chay vai tram file mot luot la het cho cua Windows
impl Drop for Phong { fn drop(&mut self) { unsafe { DeleteDC(self.dc); for &f in self.f.values() { DeleteObject(f); } } } }
impl Phong {
    pub fn moi() -> Self { Phong { dc: unsafe { CreateCompatibleDC(std::ptr::null_mut()) }, f: HashMap::new(), g: HashMap::new() } }
    /// Khung muc cua ky tu theo ti le co chu
    fn muc(&mut self, f: &[u8], c: u8) -> [f64; 4] {
        let k = &f[8..]; if let Some(x) = self.g.get(k).and_then(|m| m.get(&c)) { return *x; }
        let h = *self.f.entry(k.to_vec()).or_insert_with(|| unsafe { CreateFontA(-2048, 0, 0, 0, u16::from_le_bytes([f[8], f[9]]) as i32, f[10] as u32, 0, 0, f[13] as u32, 0, 0, 0, 0, f[18..].as_ptr()) });
        let mut m = [0i32; 5];
        let r = unsafe { SelectObject(self.dc, h); GetGlyphOutlineA(self.dc, c as u32, 0, &mut m, 0, std::ptr::null_mut(), &[0, 1, 0, 0, 0, 0, 0, 1]) };
        let v = if r == u32::MAX { [0.0, -0.75, 0.6, 0.25] } else { [m[2] as f64 / 2048.0, -m[3] as f64 / 2048.0, (m[2] + m[0]) as f64 / 2048.0, (m[1] - m[3]) as f64 / 2048.0] };
        self.g.entry(k.to_vec()).or_default().insert(c, v); v
    }
    fn khung(&mut self, n: &Net) -> [f64; 4] {
        match n {
            Net::Chu { font, c, x, y, .. } => { let h = (i16::from_le_bytes([font[0], font[1]]) as f64).abs(); let m = self.muc(font, *c); [*x as f64 + m[0] * h, *y as f64 + m[1] * h, *x as f64 + m[2] * h, *y as f64 + m[3] * h] }
            Net::Vach { but, a, b } => { let r = i16_(but, 2).unwrap_or(0) as f64 / 2.0; [a.0.min(b.0) as f64 - r, a.1.min(b.1) as f64 - r, a.0.max(b.0) as f64 + r, a.1.max(b.1) as f64 + r] }
            Net::Da { p, .. } => { let x = p.iter().map(|q| q.0); let y = p.iter().map(|q| q.1); [x.clone().min().unwrap_or(0) as f64, y.clone().min().unwrap_or(0) as f64, x.max().unwrap_or(0) as f64, y.max().unwrap_or(0) as f64] }
        }
    }
}

fn i16b(x: i32) -> [u8; 2] { (x as i16).to_le_bytes() }
fn ghi_wmf(r: &mut Vec<Vec<u8>>, f: u16, d: &[u8]) { let mut d = d.to_vec(); if d.len() % 2 == 1 { d.push(0) } let mut o = ((d.len() / 2 + 3) as u32).to_le_bytes().to_vec(); o.extend(f.to_le_bytes()); o.extend(d); r.push(o) }
fn bang_vat(v: &[Net]) -> Vec<(u16, Vec<u8>)> {
    let mut vat: Vec<(u16, Vec<u8>)> = vec![];
    for n in v {
        let d: Vec<(u16, &Vec<u8>)> = match n { Net::Chu { font, .. } => vec![(0x2fb, font)], Net::Vach { but, .. } => vec![(0x2fa, but)], Net::Da { but, co, .. } => vec![(0x2fa, but), (0x2fc, co)] };
        for (k, x) in d { if !x.is_empty() && !vat.iter().any(|y| y.0 == k && y.1 == *x) { vat.push((k, x.clone())) } }
    }
    vat
}
fn chon_vat(r: &mut Vec<Vec<u8>>, vat: &[(u16, Vec<u8>)], dang: &mut HashMap<u16, usize>, l: u16, x: &[u8]) {
    if let Some(j) = vat.iter().position(|y| y.0 == l && y.1 == x) { if dang.insert(l, j) != Some(j) { ghi_wmf(r, 0x12d, &(j as u16).to_le_bytes()) } }
}
fn gom_chu(v: &[Net], k: usize, font: &[u8], x: i32, y: &i32) -> (Vec<u8>, Vec<u8>, i32, usize) {
    let (mut s, mut dx, mut cp) = (vec![], vec![], x); let mut e = k;          // cac chu lien nhau cung font gop mot lenh
    while let Some(Net::Chu { font: f2, c, x: x2, y: y2, dx: d }) = v.get(e) { if f2 != font || y2 != y || *x2 != cp { break; } s.push(*c); dx.extend(i16b(*d)); cp += d; e += 1 }
    (s, dx, cp, e)
}
pub(crate) fn dung_wmf(v: &[Net], (x0, y0, w, h): (i32, i32, i32, i32), mtef: &[u8]) -> Vec<u8> {
    let mut r: Vec<Vec<u8>> = vec![]; let i = |x: i32| (x as i16).to_le_bytes();
    ghi_wmf(&mut r, 0x20b, &[i(0), i(0)].concat()); ghi_wmf(&mut r, 0x20c, &[i(h), i(w)].concat());
    ghi_wmf(&mut r, 0x102, &[1, 0]); ghi_wmf(&mut r, 0x12e, &[0x19, 0]); ghi_wmf(&mut r, 0x209, &[0; 4]);
    // bang vat the: moi but, co, font tao mot lan
    let vat = bang_vat(v);
    for (k, x) in &vat { ghi_wmf(&mut r, *k, x) }
    let mut dang: HashMap<u16, usize> = HashMap::new(); let mut k = 0;
    let diem = |p: (i32, i32)| [i(p.1 - y0), i(p.0 - x0)].concat();
    while k < v.len() {
        match &v[k] {
            Net::Chu { font, x, y, .. } => {
                let (s, dx, _, e) = gom_chu(v, k, font, *x, y);
                chon_vat(&mut r, &vat, &mut dang, 0x2fb, font); ghi_wmf(&mut r, 0x214, &diem((*x, *y)));
                let mut d = [i(0), i(0), i(s.len() as i32), i(0)].concat(); let n = s.len(); d.extend(s); if n % 2 == 1 { d.push(0) } d.extend(dx); ghi_wmf(&mut r, 0xa32, &d); k = e; continue;
            }
            Net::Vach { but, a, b } => { chon_vat(&mut r, &vat, &mut dang, 0x2fa, but); ghi_wmf(&mut r, 0x214, &diem(*a)); ghi_wmf(&mut r, 0x213, &diem(*b)) }
            Net::Da { but, co, p } => { chon_vat(&mut r, &vat, &mut dang, 0x2fa, but); chon_vat(&mut r, &vat, &mut dang, 0x2fc, co); let mut d = i(p.len() as i32).to_vec(); for q in p { d.extend(i(q.0 - x0)); d.extend(i(q.1 - y0)) } ghi_wmf(&mut r, 0x324, &d) }
        }
        k += 1;
    }
    let n = (mtef.len() as u32).to_le_bytes(); let mut g = b"AppsMFCC\x01\0".to_vec(); g.extend(n); g.extend(n); g.extend(b"Design Science, Inc.\0"); g.extend(mtef);
    let mut d = 15u16.to_le_bytes().to_vec(); d.extend((g.len() as u16).to_le_bytes()); d.extend(g); ghi_wmf(&mut r, 0x626, &d); ghi_wmf(&mut r, 0, &[]);
    let mut o = vec![0xd7, 0xcd, 0xc6, 0x9a, 0, 0]; for x in [0, 0, w, h, 2304] { o.extend(i(x)) } o.extend([0; 4]);
    let kt = o.chunks(2).fold(0u16, |a, x| a ^ u16::from_le_bytes([x[0], x[1]])); o.extend(kt.to_le_bytes());
    let tong: usize = r.iter().map(|x| x.len() / 2).sum::<usize>() + 9; let lon = r.iter().map(|x| x.len() / 2).max().unwrap_or(3);
    o.extend([1, 0, 9, 0, 0, 3]); o.extend((tong as u32).to_le_bytes()); o.extend((vat.len() as u16).to_le_bytes()); o.extend((lon as u32).to_le_bytes()); o.extend([0, 0]);
    o.extend(r.concat()); o
}

// ---------------------------------------------------------------- Gop va cat
pub const MOC: u8 = b'A';
pub fn rong(b: &[u8]) -> usize { 700 + 60 * b.len() / 2 }

fn xep_dong(ds: &[(Vec<u8>, u8)]) -> Vec<Vec<u8>> {
    // xep thanh nhieu dong, moi dong mo dau bang mot chu moc de biet duong chan chu
    let (mut dong, mut r): (Vec<Vec<u8>>, usize) = (vec![], usize::MAX);
    for (b, _) in ds {
        if r.saturating_add(rong(b)) > 24000 { dong.push(vec![2, 4, 0x83, MOC, 0, MOC]); r = 0 }
        r += rong(b); let d = dong.last_mut().unwrap(); d.extend([3, 0, 37, 0x1e, 0]); d.extend(b); d.extend([0, 10]);
    }
    dong
}
fn quet_ma<'a>(e: &'a [u8], mut i: usize, o: &mut Vec<&'a [u8]>, sau: usize) -> Option<usize> {
    if sau > SAU { return None; }
    while *e.get(i)? != 0 {
        let (j, ds) = ban_ghi(e, i)?;
        if e[i] == 3 { let h = het(e, i)?; if e[i + 1] != 0 || e[i + 2] != 37 { return None; } o.push(&e[j..h - 1]); i = h }
        else if ds { i = quet_ma(e, j, o, sau + 1)? + 1 } else { i = j }
    }
    Some(i)
}
fn tach_hop(net: &[Net]) -> (Vec<[i32; 4]>, Vec<&Net>) {
    let (mut hop, mut con) = (vec![], vec![]); let mut k = 0;
    while k < net.len() {
        if let [Net::Vach { a: a1, b: b1, .. }, Net::Vach { a: a2, b: b2, .. }, Net::Vach { a: a3, b: b3, .. }, Net::Vach { a: a4, b: b4, .. }] = &net[k..(k + 4).min(net.len())] {
            let gan = |x: i32, y: i32| (x - y).abs() <= 14;
            if a1.0 == b1.0 && a2.0 == b2.0 && a3.1 == b3.1 && a4.1 == b4.1 && a1.1 == a2.1 && b1.1 == b2.1 && a3.0 == a4.0 && b3.0 == b4.0 && gan(a1.0, a3.0) && gan(a2.0, b3.0) && gan(a1.1, a3.1) && gan(b1.1, a4.1) && a2.0 > a1.0 && a4.1 > a3.1 {
                hop.push([a1.0, a3.1, a2.0, a4.1]); k += 4; continue;
            }
        }
        con.push(&net[k]); k += 1;
    }
    (hop, con)
}
fn chia_net(ph: &mut Phong, con: &[&Net], hop: &[[i32; 4]]) -> Option<(Vec<Vec<Net>>, Vec<i32>)> {
    let mut chia: Vec<Vec<Net>> = vec![vec![]; hop.len()]; let mut moc = vec![];
    for n in con {
        let q = ph.khung(n); let (x, y) = ((q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0);
        match hop.iter().position(|h| x > h[0] as f64 && x < h[2] as f64 && y > h[1] as f64 && y < h[3] as f64) {
            Some(h) => chia[h].push((*n).clone()),
            None => match n { Net::Chu { c: MOC, x, y, .. } if *x < 80 => moc.push(*y), _ => return None },
        }
    }
    Some((chia, moc))
}
pub fn ve(may: &May, ph: &mut Phong, ds: &[(Vec<u8>, u8)]) -> Option<Vec<Anh>> {
    let dong = xep_dong(ds); let sodong = dong.len();
    let mut m = PHAN_DAU.to_vec(); m.extend([4, 0, 1, 1]); for d in dong { m.extend([1, 0]); m.extend(d); m.push(0) } m.extend([0, 0]);
    let a = may.ve(&m).ok()?;
    // 1. cat ma: noi dung tung khung trong ma MathType tra ve
    if !crate::mt::chuan(&a.mtef) { return None; }
    let e = &a.mtef; let mut ma: Vec<&[u8]> = vec![];
    let i = quet_ma(e, PHAN_DAU.len(), &mut ma, 0)?; if i + 1 != e.len() || ma.len() != ds.len() { return None; }
    // 2. cat anh
    let net = doc_wmf(&a.wmf)?; let (hop, con) = tach_hop(&net);
    if hop.len() != ds.len() { return None; }
    let (chia, mut moc) = chia_net(ph, &con, &hop)?;
    moc.sort(); if moc.len() != sodong { return None; }
    let mut tt: Vec<(usize, usize)> = vec![];                                // (dong, khung)
    for (h, b) in hop.iter().enumerate() { let v: Vec<usize> = (0..moc.len()).filter(|&d| moc[d] > b[1] && moc[d] < b[3]).collect(); if v.len() != 1 { return None; } tt.push((v[0], h)) }
    tt.sort_by_key(|&(d, h)| (d, hop[h][0]));
    let mut o = vec![];
    for (j, (d, h)) in tt.into_iter().enumerate() {
        let v = &chia[h]; if v.is_empty() { return None; }
        let anh = cat(ph, v, moc[d], ma[j], ds[j].1, (moc[d] - hop[h][1], hop[h][3] - moc[d]))?; o.push(anh);
    }
    Some(o)
}
/// Khung bao nhu MathType: chua 2pt quanh net muc, lam tron 1pt, duong chan chu nam tren luoi
fn cat(ph: &mut Phong, v: &[Net], chan: i32, ma: &[u8], kieu: u8, (htren, hduoi): (i32, i32)) -> Option<Anh> {
    let mut q = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for n in v { let k = ph.khung(n); q = [q[0].min(k[0]), q[1].min(k[1]), q[2].max(k[2]), q[3].max(k[3])] }
    let tron = |x: f64| (x / 32.0).ceil().max(2.0) as i32 * 32;
    let x0 = (q[0] - 64.0).floor() as i32; let w = tron(q[2] + 64.0 - x0 as f64); let tren = tron(chan as f64 - q[1] + 64.0); let duoi = tron(q[3] - chan as f64 + 50.0);
    // cong thuc nhieu tang: MathType tinh ca khung bo cuc, cao hon net muc
    let tren = if htren > 430 { tren.max(tron(htren as f64 - 16.0)) } else { tren }; let duoi = if hduoi > 76 { duoi.max(tron(hduoi as f64 - 16.0)) } else { duoi };
    let (tren, duoi) = if ma.windows(4).any(|x| x == [3, 0, 27, 0]) { (tren.max(416), duoi.max(224)) } else { (tren, duoi) };      // co chi so duoi
    if w > 32000 || tren + duoi > 32000 { return None; }
    let mut m = PHAN_DAU.to_vec(); m[KIEU] = kieu; m.extend(ma); m.push(0);
    if !nguyen_ven(&m) { return None; }
    Some(Anh { wmf: dung_wmf(v, (x0, chan - tren, w, tren + duoi), &m), mtef: m, dims: [w, tren + duoi, duoi] })
}

/// So hai anh: cung chu, cung net, cung vi tri tuong doi (cho lech 2 don vi = 1/16 pt)
pub fn giong(a: &Anh, b: &Anh) -> bool {
    let sx = |a: &Anh| -> Option<Vec<(Vec<u8>, i32, i32, i32, i32)>> {
        let c = a.dims[1] - a.dims[2]; let mut v: Vec<_> = doc_wmf(&a.wmf)?.into_iter().filter_map(|n| match n {
            Net::Chu { font, c: k, x, y, .. } => Some(([&font[..2], &font[8..11], &font[18..], &[k]].concat(), x, y - c, 0, 0)),
            Net::Vach { a, b, .. } => Some((vec![1], a.0, a.1 - c, b.0, b.1 - c)),
            Net::Da { p, .. } => { let q = p.first()?; Some((vec![2], q.0, q.1 - c, p.len() as i32, 0)) }
        }).collect();
        let x = v.iter().map(|t| t.1).min()?; for t in &mut v { t.1 -= x; if t.0 == [1] { t.3 -= x } } v.sort_by_key(|t| (t.0.clone(), t.1 / 8, t.2 / 8)); Some(v)
    };
    let (Some(mut x), Some(mut y)) = (sx(a), sx(b)) else { return false };
    x.sort(); y.sort();
    x.len() == y.len() && x.iter().all(|p| y.iter().any(|q| p.0 == q.0 && (p.1 - q.1).abs() <= 3 && (p.2 - q.2).abs() <= 3 && (p.3 - q.3).abs() <= 3 && (p.4 - q.4).abs() <= 3))
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn tra_lai_font() {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetGuiResources}; let dem = || unsafe { GetGuiResources(GetCurrentProcess(), 0) }; let truoc = dem();
        for _ in 0..200 { let mut p = Phong::moi(); for t in ["Euclid", "Arial", "Symbol"] { let mut f = vec![0u8; 18]; f[8] = 144; f[9] = 1; f.extend(t.as_bytes()); f.resize(50, 0); p.muc(&f, b'x'); } }
        assert!(dem() < truoc + 100, "{truoc} -> {}", dem());
    }
    #[test] fn het_khong_tran_stack_khi_long_sau() {
        let mut m = vec![];
        for _ in 0..150 { m.extend([1, 0]); }
        m.extend(std::iter::repeat(0).take(151));
        assert!(het(&m, 0).is_none());
        let mut n = vec![]; for _ in 0..50 { n.extend([1, 0]); } n.extend(std::iter::repeat(0).take(51));
        assert!(het(&n, 0).is_some());
    }
    /// N2: WMF dung ra phai doc lai duoc, so anh va giong anh hoat dong dung
    #[test] fn wmf_di_ve() {
        let font = |ten: &str| { let mut f = vec![0u8; 18]; f[8] = 144; f[9] = 1; f.extend(ten.as_bytes()); f.push(0); f.resize(50, 0); f };
        let v = vec![
            Net::Chu { font: font("Euclid"), c: b'x', x: 100, y: 200, dx: 100 },
            Net::Chu { font: font("Euclid"), c: b'y', x: 200, y: 200, dx: 90 },
            Net::Vach { but: vec![5, 0, 0, 0, 0, 0], a: (0, 0), b: (300, 100) },
            Net::Da { but: vec![5, 0, 0, 0, 0, 0], co: vec![0, 0, 0, 0], p: vec![(10, 10), (20, 20), (30, 15)] },
        ];
        let wmf = dung_wmf(&v, (0, 0, 500, 300), &[1, 2, 3]); let n = doc_wmf(&wmf).unwrap(); assert_eq!(n.len(), 4);
        match &n[0] { Net::Chu { font: f, c, x, y, dx } => { assert_eq!(f, &font("Euclid")); assert_eq!((*c, *x, *y, *dx), (b'x', 100, 200, 100)); } _ => panic!("phải là chữ") }
        match &n[2] { Net::Vach { a, b, .. } => assert_eq!((*a, *b), ((0, 0), (300, 100))), _ => panic!("phải là vạch") }
        let anh = |w: Vec<u8>, d: [i32; 3]| Anh { wmf: w, mtef: vec![1], dims: d };
        assert!(giong(&anh(wmf.clone(), [500, 300, 0]), &anh(wmf.clone(), [500, 300, 0])));
        let mut n2 = n.clone(); if let Net::Chu { x, .. } = &mut n2[0] { *x += 100; }
        let wmf2 = dung_wmf(&n2, (0, 0, 500, 300), &[1, 2, 3]);
        assert!(!giong(&anh(wmf.clone(), [500, 300, 0]), &anh(wmf2, [500, 300, 0])));
        assert!(doc_wmf(&wmf[..20]).is_none());
    }
}
