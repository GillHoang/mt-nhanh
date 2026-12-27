//! Go font va co chu bi ep rieng cho tung ky tu: nut Format cua MathType bo qua nhung cho nay.
use crate::{lo::{ban_ghi, day, so, u16_}, mt::{chuan, PHAN_DAU}};

fn hop(t: &str) -> bool { t.starts_with("Euclid") || t == "Cambria" || t == "Wingdings" || crate::viet::FONT.contains(&t) }     // Cambria: hai gach cua dau song song; Wingdings: ✓ ★

/// Tra ve (ma da sua hoac None neu khong phai sua, cac ky tu van con font la)
pub fn sua(m: &[u8]) -> (Option<Vec<u8>>, Vec<char>) { duyet(m).unwrap_or((None, vec![])) }

type SuaFont = Vec<(usize, usize, Vec<u8>)>;
fn sua_ky((m, dau, i): (&[u8], usize, usize), kieu: &[(usize, u8, usize)], font: &[(String, usize, usize)], sua: &mut SuaFont, la: &mut Vec<char>, doi_ten: &mut Vec<(usize, usize, usize)>) -> Option<()> {
    let o = m[dau + 1]; let vtf = dau + 2 + day(m, dau + 2, o)?; let tf = m[vtf];
    if tf >= 0x80 { return Some(()); }
    let ma = if o & 0x20 == 0 { u16_(m, vtf + 1)? as u32 } else { 0 }; let c = char::from_u32(ma).unwrap_or('?');
    let (f, k, vk) = *kieu.get(0x7f - tf as usize)?; let ten = font.get(f.checked_sub(1)?)?;
    if hop(&ten.0) { return Some(()); }
    if c.is_ascii_alphabetic() { sua.push((vtf, vtf + 1, vec![if k & 2 != 0 { 0x83 } else { 0x81 }])) }
    else if c.is_ascii_digit() { sua.push((vtf, vtf + 1, vec![0x88])) }
    else if c == ' ' || "()[]{};,.%/!?'".contains(c) { sua.push((vtf, vtf + 1, vec![if c == ' ' { 0x81 } else { 0x82 }])) }
    else if (c == '∥' || c == '‖') && o & 1 == 0 && ten.1 > 0 { sua.push((dau, i, [2, 0, tf, 0x7c, 0].repeat(2))); doi_ten.push((ten.1, ten.2, vk)) }
    else { la.push(c) }
    Some(())
}
fn duyet(m: &[u8]) -> Option<(Option<Vec<u8>>, Vec<char>)> {
    if !chuan(m) { return None; }
    let mut font: Vec<(String, usize, usize)> = ["Euclid", "Euclid Symbol", "Courier New", "Times New Roman", "Euclid Extra"].iter().map(|x| (x.to_string(), 0, 0)).collect();
    let mut kieu: Vec<(usize, u8, usize)> = vec![];                        // (font, dam/nghieng, vi tri byte kieu)
    let mut sua: SuaFont = vec![]; let (mut la, mut doi_ten) = (vec![], vec![]);
    let mut i = PHAN_DAU.len();
    while i < m.len() {
        let dau = i; let t = m[i]; if t == 0 { i += 1; continue; }
        if t == 18 { return None; }
        i = ban_ghi(m, i)?.0;
        match t {
            2 => sua_ky((m, dau, i), &kieu, &font, &mut sua, &mut la, &mut doi_ten)?,
            8 => kieu.push((so(m, dau + 1)?.0, m[i - 1], i - 1)),
            9 => sua.push((dau, i, vec![])),
            17 => { let a = so(m, dau + 1)?.1; font.push((String::from_utf8_lossy(&m[a..i - 1]).into_owned(), a, i - 1)) }
            _ => {}
        }
    }
    doi_ten.sort(); doi_ten.dedup();
    // font bi doi ten chi duoc phuc vu dau song song, neu con ky tu la khac thi de nguyen va bao
    if !la.is_empty() { return Some((None, la)); }
    for (a, b, k) in doi_ten {
        if !sua.iter().any(|x| x.0 == a) { sua.push((a, b, b"Cambria".to_vec())) }
        if !sua.iter().any(|x| x.0 == k) { sua.push((k, k + 1, vec![2])) }
    }
    if sua.is_empty() { return Some((None, la)); }
    sua.sort(); let (mut o, mut j) = (vec![], 0);
    for (a, b, t) in sua { o.extend(&m[j..a]); o.extend(t); j = b; }
    o.extend(&m[j..]); Some((Some(o), la))
}

#[cfg(test)]
mod thu {
    use super::*;
    /// Phan dau + khai bao font (so 6) + kieu chu dau tien (0x7f) dung font do + cac ban ghi
    fn goi(ten: &str, kieu: u8, b: &[&[u8]]) -> Vec<u8> { [PHAN_DAU, &[17, 5], ten.as_bytes(), &[0, 8, 6, kieu], &b.concat(), &[0]].concat() }
    fn chu(tf: u8, c: char) -> Vec<u8> { let c = (c as u16).to_le_bytes(); vec![2, 0, tf, c[0], c[1]] }
    /// Font la: chu ve kieu bien (giu dam), so ve kieu so, dau cau ve kieu ham; ky tu khong chac thi bao lai va khong sua gi
    #[test] fn ky_tu_font_la() {
        for (k, c, tf) in [(0, 'x', 0x81), (1, 'x', 0x81), (2, 'x', 0x83), (3, 'Q', 0x83), (0, '7', 0x88), (0, ' ', 0x81), (0, '(', 0x82), (0, '\'', 0x82)] {
            assert_eq!(sua(&goi("Arial", k, &[&chu(0x7f, c)])), (Some(goi("Arial", k, &[&chu(tf, c)])), vec![]), "{c} {k}") }
        assert_eq!(sua(&goi("Arial", 0, &[&chu(0x7f, 'x'), &chu(0x7f, 'Ω')])), (None, vec!['Ω']));
        for ten in ["Euclid Math One", "Cambria", "Wingdings", crate::viet::FONT[0]] { assert_eq!(sua(&goi(ten, 0, &[&chu(0x7f, 'x')])), (None, vec![]), "{ten}") }
        assert_eq!(sua(&goi("Arial", 0, &[&chu(0x83, 'x')])), (None, vec![]));
    }
    /// Dau song song: hai gach dung, font la doi ten thanh Cambria va bo dam nghieng
    #[test] fn song_song() {
        let gach = [2, 0, 0x7f, 0x7c, 0].repeat(2);
        for c in ['∥', '‖'] { assert_eq!(sua(&goi("Arial", 1, &[&chu(0x7f, c), &chu(0x7f, c)])), (Some(goi("Cambria", 2, &[&gach, &gach])), vec![])) }
    }
    /// Co chu ep rieng bi bo, du ghi bang cach nao
    #[test] fn co_chu() { for co in [&[9, 101, 0, 3][..], &[9, 100, 1, 2, 3], &[9, 1, 5]] { assert_eq!(sua(&goi("Euclid", 0, &[co, &chu(0x83, 'x')])).0, Some(goi("Euclid", 0, &[&chu(0x83, 'x')])), "{co:?}") } }
    /// Di dung qua moi loai ban ghi va moi phan tuy chon: ky tu nam sau van duoc sua dung cho
    #[test] fn di_qua_moi_ban_ghi() {
        let ds: [&[u8]; 21] = [&[10], &[14], &[1, 0], &[1, 0, 0], &[1, 1], &[1, 0x0f, 5, 6, 1, 2, 7, 1, 1, 2, 3], &[1, 9, 128, 128, 1, 2, 3, 4], &[3, 0, 1, 2, 0], &[3, 8, 5, 6, 1, 0x82, 1, 0], &[4, 2, 1, 1, 7, 2, 1, 2, 3, 4, 5, 6], &[5, 0, 1, 1, 1, 1, 1, 0, 0], &[5, 0, 1, 1, 1, 4, 5, 0, 0, 0, 0],
            &[6, 0, 2], &[6, 8, 1, 1, 2], &[7, 1, 1, 2, 3], &[15, 3], &[15, 255, 0, 1], &[16, 0, 1, 2, 3, 4, 5, 6], &[16, 5, 1, 2, 3, 4, 5, 6, 7, 8, b'd', b'o', 0], &[19, b'a', 0], &[100, 3, 9, 9, 9]];
        for d in ds { assert_eq!(sua(&goi("Arial", 0, &[d, &chu(0x7f, 'x')])).0, Some(goi("Arial", 0, &[d, &chu(0x81, 'x')])), "{d:?}") }
        // vi tri byte kieu chu doi theo phan day chu; so font dai hai byte
        for (a, b) in [(&[2u8, 0x0c, 5, 6][..], &[b'x', 0, 9][..]), (&[2, 8, 128, 128, 1, 2, 3, 4], &[b'x', 0]), (&[2, 0x14], &[b'x', 0, 9, 1, 2])] { assert_eq!(sua(&goi("Arial", 0, &[a, &[0x7f], b])).0, Some(goi("Arial", 0, &[a, &[0x81], b])), "{a:?}") }
        assert_eq!(sua(&goi("Arial", 0, &[&[8, 255, 6, 0, 2], &chu(0x7e, 'x')])).0, Some(goi("Arial", 0, &[&[8, 255, 6, 0, 2], &chu(0x83, 'x')])));
    }
    /// Ma la hoac cut: khong dung vao
    #[test] fn ma_hong() {
        let m = goi("Arial", 0, &[&chu(0x7f, 'x')]); assert!(sua(&m).0.is_some()); for n in m.len() - 6..m.len() - 1 { assert_eq!(sua(&m[..n]), (None, vec![]), "{n}") }
        for b in [&[18, 0, 0, 0, 0][..], &[20], &[99], &[100, 200, 1], &[2, 0, 0x70, b'x', 0]] { assert_eq!(sua(&goi("Arial", 0, &[&chu(0x7f, 'x'), b])), (None, vec![]), "{b:?}") } assert_eq!(sua(b"x"), (None, vec![]));
    }
}
