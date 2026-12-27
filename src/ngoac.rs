//! Sua truc tiep tren ma MTEF: ngoac go tran ( ) [ ] { } | | thanh khuon ngoac tu co gian cua MathType; dat mau cho ca cong thuc.
use crate::lo::{ban_ghi, het};
type B = Vec<u8>;

/// Vi tri ban ghi dau tien sau phan khai bao cua MTEF 5
fn dau(m: &[u8]) -> Option<usize> {
    if m.first() != Some(&5) { return None; }
    let mut i = m.get(5..)?.iter().position(|&x| x == 0)? + 7;
    while matches!(m.get(i)?, 10..=14 | 17..=19 | 100..) { i = ban_ghi(m, i)?.0 }
    Some(i)
}
/// (kieu chu, ma ky tu) cua ky tu thuong, khong dau phu
fn ky(b: &[u8]) -> Option<(u8, u16)> { if b.len() >= 5 && b[0] == 2 && b[1] & 0x29 == 0 { Some((b[2], b[3] as u16 | (b[4] as u16) << 8)) } else { None } }
/// Cong thuc chi la mot so thuong nhu 5 hay 27,7
pub fn so_thuong(m: &[u8]) -> Option<String> {
    let mut i = dau(m)?; if m.get(i..i + 2)? != [1, 0] { return None; } i += 2; let mut s = String::new();
    while *m.get(i)? != 0 { let j = ban_ghi(m, i)?.0; match m[i] { 2 => s.push(char::from_u32(ky(&m[i..j])?.1 as u32).filter(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))?), 8 | 10..=14 => {} _ => return None } i = j }
    (m[i..].iter().all(|&x| x == 0) && s.starts_with(|c: char| c.is_ascii_digit()) && s.ends_with(|c: char| c.is_ascii_digit())).then_some(s)
}
fn ngoac(b: &[u8]) -> Option<char> { ky(b).filter(|k| k.0 >= 0x80).and_then(|k| char::from_u32(k.1 as u32)).filter(|c| "()[]{}|∣".contains(*c)).map(|c| if c == '∣' { '|' } else { c }) }
fn khuon(sel: u8, var: u8, th: &[B], fc: &[u16]) -> B {
    let mut o = vec![3, 0, sel, var, 0, 1, 0]; o.extend(th.concat()); o.push(0);
    for c in fc { o.extend([2, 0, 0x96]); o.extend(c.to_le_bytes()) } o.push(0); o
}
fn doi_tuong(b: &[u8]) -> bool { matches!(b[0], 2..=5) }
fn dau_tinh(b: &[u8]) -> bool { ky(b).is_some_and(|k| char::from_u32(k.1 as u32).is_some_and(|c| "+-−=<>≤≥≠⩽⩾→⇔⇒∈∉⊂∪∩⋅×÷±:,;≈≡/".contains(c))) }

/// Cap gach dung |x|. Chi ghep khi chac: so gach chan, ben trong khong bat dau hay ket thuc bang phep tinh, khong chua dau ngan
fn gach(v: Vec<B>, doi: &mut bool) -> Vec<B> {
    let p: Vec<usize> = (0..v.len()).filter(|&i| ngoac(&v[i]) == Some('|')).collect();
    if p.is_empty() || p.len() % 2 == 1 { return v; }
    let duoc = p.chunks(2).all(|c| {
        let t: Vec<&B> = v[c[0] + 1..c[1]].iter().filter(|b| doi_tuong(b)).collect(); if t.is_empty() { return false; }
        let mo_am = ky(t[0]).is_some_and(|k| matches!(k.1, 0x2212 | 0x2d | 0xb1)); (!dau_tinh(t[0]) || (mo_am && t.len() > 1)) && !dau_tinh(t[t.len() - 1])
            && !t.iter().any(|b| ky(b).is_some_and(|k| char::from_u32(k.1 as u32).is_some_and(|c| ",;:=<>≤≥≠∈".contains(c))))
    });
    if !duoc { return v; }
    *doi = true; let mut o = vec![]; let mut j = 0;
    for c in p.chunks(2) { o.extend(v[j..c[0]].iter().cloned()); o.push(khuon(4, 3, &v[c[0] + 1..c[1]], &[0xec07, 0xec08])); j = c[1] + 1 }
    o.extend(v[j..].iter().cloned()); o
}
fn mot_dong(v: Vec<B>, doi: &mut bool) -> Vec<B> {
    let mut st: Vec<(Option<(char, B)>, Vec<B>)> = vec![(None, vec![])];
    for b in v {
        match ngoac(&b) {
            Some(c @ ('(' | '[' | '{')) => st.push((Some((c, b)), vec![])),
            Some(c @ (')' | ']' | '}')) if st.len() > 1 => {
                let (o, th) = st.pop().unwrap(); let (o, goc) = o.unwrap(); let t = &mut st.last_mut().unwrap().1;
                let k = match (o, c) { ('(', ')') => Some((1, 3)), ('{', '}') => Some((2, 3)), ('[', ']') => Some((3, 3)), ('[', ')') => Some((9, 0x12)), ('(', ']') => Some((9, 0x30)), _ => None };
                match k { Some((s, va)) => { *doi = true; let th = gach(th, doi); t.push(khuon(s, va, &th, &[o as u16, c as u16])) } None => { t.push(goc); t.extend(th); t.push(b) } }
            }
            _ => st.last_mut().unwrap().1.push(b),
        }
    }
    while st.len() > 1 {
        let (o, mut th) = st.pop().unwrap(); let (c, goc) = o.unwrap(); let t = &mut st.last_mut().unwrap().1;
        // { hoac [ dung truoc mot chong dong: he phuong trinh, tap nghiem
        let k = th.iter().position(|b| doi_tuong(b)).filter(|&k| c != '(' && matches!(th[k][0], 4 | 5));
        if let Some(k) = k { *doi = true; let sau = th.split_off(k + 1); t.push(khuon(if c == '{' { 2 } else { 3 }, 1, &th, &[c as u16])); t.extend(sau) } else { t.push(goc); t.extend(th) }
    }
    gach(st.pop().unwrap().1, doi)
}
/// Do sau toi da cua MTEF long nhau: file la khong lam tran stack (catch_unwind khong bat duoc)
const SAU: usize = 100;
fn quet(m: &[u8], mut i: usize, dong: bool, doi: &mut bool, sau: usize) -> Option<(Vec<B>, usize)> {
    if sau > SAU { return None; }
    let mut v = vec![];
    while *m.get(i)? != 0 {
        let (j, ds) = ban_ghi(m, i)?; let mut b = m[i..j].to_vec();
        i = if ds { let (c, k) = quet(m, j, m[i] == 1, doi, sau + 1)?; b.extend(c.concat()); b.push(0); k + 1 } else { j };
        v.push(b);
    }
    Some((if dong { mot_dong(v, doi) } else { v }, i))
}
/// None: khong co ngoac tran nao sua duoc
pub fn sua(m: &[u8]) -> Option<B> {
    let i = dau(m)?; let mut doi = false; let (v, k) = quet(m, i, false, &mut doi, 0)?;
    if !doi || k + 1 != m.len() { return None; }
    Some([&m[..i], &v.concat(), &[0]].concat())
}

// ---------------------------------------------------------------- mau
pub type Mau = Option<[u8; 3]>;                                            // None: den
/// Mau cua tung ky tu, theo thu tu; chi liet ke khi doi mau
fn cac_mau(m: &[u8]) -> Option<Vec<Mau>> {
    let mut i = dau(m)?; let (mut khai, mut nay, mut o): (Vec<Mau>, Mau, Vec<Mau>) = (vec![], None, vec![]);
    while i < m.len() {
        if m[i] == 0 { i += 1; continue; }
        let (j, _) = ban_ghi(m, i)?;
        match m[i] {
            16 => { let s = |k: usize| (((m[i + 2 + 2 * k] as u32 | (m[i + 3 + 2 * k] as u32) << 8) * 255 + 500) / 1000).min(255) as u8; let c = if m[i + 1] & 1 == 0 { [s(0), s(1), s(2)] } else { [1, 1, 1] }; khai.push((c != [0; 3]).then_some(c)) }
            15 => nay = if m[i + 1] == 0 { None } else { *khai.get(m[i + 1] as usize - 1)? },
            2 => if o.last() != Some(&nay) { o.push(nay) },
            _ => {}
        }
        i = j;
    }
    Some(o)
}
/// Dat mau cho ca cong thuc. None: da dung mau, hoac cong thuc co nhieu mau thi de nguyen
pub fn dat_mau(m: &[u8], c: Mau) -> Option<B> {
    let v = cac_mau(m)?; let gan = |a: Mau, b: Mau| match (a, b) { (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1), (a, b) => a == b };
    if v.len() != 1 || gan(v[0], c) { return None; }
    let mut i = dau(m)?; let mut o = m[..i].to_vec(); let mut da = c.is_none();
    while i < m.len() {
        if m[i] == 0 { o.push(0); i += 1; continue; }
        let (j, ds) = ban_ghi(m, i)?;
        if !matches!(m[i], 15 | 16) { o.extend(&m[i..j]) }
        if let (false, Some(c), 1, true) = (da, c, m[i], ds) { da = true; o.extend([16, 0]); for x in c { o.extend(((x as u32 * 1000 + 127) / 255).to_le_bytes()[..2].iter()) } o.extend([15, 1]) }
        i = j;
    }
    het(&o, dau(&o)?)?; da.then_some(o)
}

#[cfg(test)]
mod thu {
    use super::*;
    /// MTEF long nhau qua sau phai tra None, khong tran stack
    #[test] fn khong_tran_stack_khi_long_sau() {
        let mut m = vec![5, 0, 0, 0, 0, 0, 0];
        for _ in 0..150 { m.extend([1, 0]); }
        m.extend(std::iter::repeat(0).take(151));
        assert!(sua(&m).is_none());
        let mut doi = false;
        assert!(quet(&m, 7, false, &mut doi, 0).is_none());
    }
}
