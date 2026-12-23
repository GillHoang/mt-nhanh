//! Go font va co chu bi ep rieng cho tung ky tu: nut Format cua MathType bo qua nhung cho nay.
use crate::mt::{chuan, PHAN_DAU};

fn hop(t: &str) -> bool { t.starts_with("Euclid") || t == "Cambria" || crate::viet::FONT.contains(&t) }     // Cambria: hai gach cua dau song song

/// Tra ve (ma da sua hoac None neu khong phai sua, cac ky tu van con font la)
pub fn sua(m: &[u8]) -> (Option<Vec<u8>>, Vec<char>) { duyet(m).unwrap_or((None, vec![])) }

fn duyet(m: &[u8]) -> Option<(Option<Vec<u8>>, Vec<char>)> {
    if !chuan(m) { return None; }
    let mut font: Vec<(String, usize, usize)> = ["Euclid", "Euclid Symbol", "Courier New", "Times New Roman", "Euclid Extra"].iter().map(|x| (x.to_string(), 0, 0)).collect();
    let mut kieu: Vec<(usize, u8, usize)> = vec![];                        // (font, dam/nghieng, vi tri byte kieu)
    let mut sua: Vec<(usize, usize, Vec<u8>)> = vec![]; let (mut la, mut doi_ten) = (vec![], vec![]);
    let mut i = PHAN_DAU.len(); let g = |i: usize| m.get(i).copied();
    let so = |i: &mut usize| -> Option<usize> { let v = g(*i)?; *i += 1; if v == 255 { let r = g(*i)? as usize | (g(*i + 1)? as usize) << 8; *i += 2; Some(r) } else { Some(v as usize) } };
    let day = |i: &mut usize, o: u8| -> Option<()> { if o & 8 != 0 { let x = (g(*i)?, g(*i + 1)?); *i += 2; if x == (128, 128) { *i += 4 } } Some(()) };
    let thuoc = |i: &mut usize| -> Option<()> { if g(*i)? == 7 { *i += 1 } let n = g(*i)? as usize; *i += 1 + 3 * n; Some(()) };
    while i < m.len() {
        let dau = i; let t = g(i)?; i += 1;
        match t {
            0 | 10..=14 => {}
            1 => { let o = g(i)?; i += 1; day(&mut i, o)?; if o & 4 != 0 { i += 2 } if o & 2 != 0 { thuoc(&mut i)? } }
            2 => {
                let o = g(i)?; i += 1; day(&mut i, o)?; let vtf = i; let tf = g(i)?; i += 1;
                let mut ma = 0; if o & 0x20 == 0 { ma = g(i)? as u16 | (g(i + 1)? as u16) << 8; i += 2 }
                if o & 4 != 0 { i += 1 } if o & 0x10 != 0 { i += 2 }
                if tf < 0x80 {
                    let (f, k, vk) = *kieu.get(0x7f - tf as usize)?; let c = char::from_u32(ma as u32).unwrap_or('?');
                    let ten = font.get(f.checked_sub(1)?)?;
                    if !hop(&ten.0) {
                        if c.is_ascii_alphabetic() { sua.push((vtf, vtf + 1, vec![if k & 2 != 0 { 0x83 } else { 0x81 }])) }
                        else if c.is_ascii_digit() { sua.push((vtf, vtf + 1, vec![0x88])) }
                        else if c == ' ' || "()[]{};,.%/!?'".contains(c) { sua.push((vtf, vtf + 1, vec![if c == ' ' { 0x81 } else { 0x82 }])) }
                        else if (c == '∥' || c == '‖') && o & 1 == 0 && ten.1 > 0 { sua.push((dau, i, [2, 0, tf, 0x7c, 0].repeat(2))); doi_ten.push((ten.1, ten.2, vk)) }
                        else { la.push(c) }
                    }
                }
            }
            3 => { let o = g(i)?; i += 1; day(&mut i, o)?; i += 1; if g(i)? & 0x80 != 0 { i += 1 } i += 2 }
            4 => { let o = g(i)?; i += 1; day(&mut i, o)?; i += 2; if o & 2 != 0 { thuoc(&mut i)? } }
            5 => { let o = g(i)?; i += 1; day(&mut i, o)?; let (r, c) = (g(i + 3)? as usize, g(i + 4)? as usize); i += 5 + (2 * (r + 1) + 7) / 8 + (2 * (c + 1) + 7) / 8 }
            6 => { let o = g(i)?; i += 1; day(&mut i, o)?; i += 1 }
            7 => { i -= 1; thuoc(&mut i)? }
            8 => { let f = so(&mut i)?; kieu.push((f, g(i)?, i)); i += 1 }
            9 => { match g(i)? { 101 => i += 3, 100 => i += 4, _ => i += 2 } sua.push((dau, i, vec![])) }
            15 => { so(&mut i)?; }
            16 => { let o = g(i)?; i += 1 + if o & 1 != 0 { 8 } else { 6 }; if o & 4 != 0 { i += m.get(i..)?.iter().position(|&x| x == 0)? + 1 } }
            17 => { so(&mut i)?; let n = m.get(i..)?.iter().position(|&x| x == 0)?; font.push((String::from_utf8_lossy(&m[i..i + n]).into_owned(), i, i + n)); i += n + 1 }
            19 => { i += m.get(i..)?.iter().position(|&x| x == 0)? + 1 }
            100.. => { let n = so(&mut i)?; i += n }
            _ => return None,
        }
    }
    if i != m.len() { return None; }
    doi_ten.sort(); doi_ten.dedup();
    // font bi doi ten chi duoc phuc vu dau song song, neu con ky tu la khac thi de nguyen va bao
    if !la.is_empty() { return Some((None, la)); }
    for (a, b, k) in doi_ten { if !sua.iter().any(|x| x.0 == a) { sua.push((a, b, b"Cambria".to_vec())) } if !sua.iter().any(|x| x.0 == k) { sua.push((k, k + 1, vec![2])) } }
    if sua.is_empty() { return Some((None, la)); }
    sua.sort(); let (mut o, mut j) = (vec![], 0);
    for (a, b, t) in sua { o.extend(&m[j..a]); o.extend(t); j = b; }
    o.extend(&m[j..]); Some((Some(o), la))
}
