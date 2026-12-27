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
