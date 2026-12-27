//! Nhận diện văn bản dùng chung giữa `form` và `nguon`, không kéo hai module gọi vòng nhau.
use regex::Regex;
use std::sync::LazyLock;

macro_rules! re { ($t:expr) => { LazyLock::new(|| Regex::new($t).unwrap()) } }
static NGOAC: LazyLock<Regex> = re!(r"^[\s\x{fffc}]*(\((?:[^()]|\([^()]*\))*\)|(?:GK|CK|HK)\s*(?:\d|I{1,2})\s+\d\d\s*[-–]\s*\d\d\b[^()]{0,60}\))");
static LA_NGUON: LazyLock<Regex> = re!(r"(?i)\b\d\d\s*[-–]\s*\d\d(?:\b|_)|\b(?:THPT|THCS|THPTQG|TNTHPT|SGK|SBT|SBD|KSCL|HSG|Sở|Chuyên|Trường|(?:GK|CK|HK)\s*(?:\d|I{1,2}))\b|^\((?:trích|đề|nguồn)\b");
static DIEM: LazyLock<Regex> = re!(r"(?i)^\(\s*[\d.,/]+\s*(?:điểm|đ)\s*\)");

/// Nguon da co o dau doan chu: vi tri byte cua cum "(...)"
pub fn tim(s: &str) -> Option<(usize, usize)> { let m = NGOAC.captures(s)?.get(1)?; (LA_NGUON.is_match(m.as_str()) && !DIEM.is_match(m.as_str())).then(|| (m.start(), m.end())) }
/// Ten co giong nguon de that khong ("Document1" thi khong)
pub fn ro(s: &str) -> bool { LA_NGUON.is_match(&format!("({s})")) }

/// Ảnh WMF không ghi chú nào (dùng chung cho form và docx)
pub fn khong_chu(b: &[u8]) -> bool {
    let u = |i: usize| b.get(i..i + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as usize); let mut i = if b.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) { 22 } else { 0 }; if u(i) != 1 || u(i + 2) != 9 { return false; } i += 18;
    loop { let n = u(i) | u(i + 2) << 16; match u(i + 4) { _ if n < 3 => return true, 0x0a32 if b.get(i + 14..i + 14 + u(i + 10)).is_none_or(|t| t.iter().any(|&x| x > 32)) => return false, 0x0521 => return false, _ => i += n * 2 } if i >= b.len() { return true; } }
}
