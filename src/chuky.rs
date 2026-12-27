//! Chu ky cua ban cap nhat (ECDSA P-256, dung san BCrypt cua Windows). Ma SHA-256 lay tu GitHub chi biet file tai ve nguyen ven;
//! chu ky moi biet file do chinh tac gia lam ra, ke ca khi tai khoan GitHub bi chiem. Khoa rieng nam o may tac gia, khong bao gio vao kho ma.
use crate::{loi::Loi, taicho};
use std::{fs, path::{Path, PathBuf}, ptr::{null, null_mut}};
use windows_sys::Win32::Security::Cryptography::*;

/// Xoa bo nho chua khoa rieng truoc khi giai phong
struct Xoa(Vec<u8>);
impl Drop for Xoa { fn drop(&mut self) { for x in &mut self.0 { unsafe { std::ptr::write_volatile(x, 0); } } } }

pub type Khoa = [u8; 64];
/// Khoa cong khai dong trong chuong trinh, moi dong mot khoa (co the co khoa du phong)
pub fn khoa() -> Vec<Khoa> { doc_khoa(include_str!("../khuon/khoa-cong.txt")) }
pub fn doc_khoa(t: &str) -> Vec<Khoa> { t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| tu_hex(l)?.try_into().ok()).collect() }
pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn tu_hex(t: &str) -> Option<Vec<u8>> { let t = t.trim(); if t.len() % 2 != 0 || !t.bytes().all(|c| c.is_ascii_hexdigit()) { return None; } (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok()).collect() }
pub fn sha(b: &[u8]) -> Option<[u8; 32]> { let mut o = [0u8; 32]; (unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, b.as_ptr(), b.len() as u32, o.as_mut_ptr(), 32) } == 0).then_some(o) }
/// Ky ca so ban: khong lay bo cai cu (ky that) gan nhan ban moi duoc
fn bam(ban: &str, b: &[u8]) -> Option<[u8; 32]> { sha(format!("TDE-Tools {ban} {}", hex(&sha(b)?)).as_bytes()) }

struct K(BCRYPT_KEY_HANDLE);
impl Drop for K { fn drop(&mut self) { unsafe { BCryptDestroyKey(self.0); } } }
/// 64 byte: khoa cong khai (X, Y); 96 byte: khoa rieng (X, Y, d)
fn nap(k: &[u8]) -> Option<K> {
    let (ma, loai) = match k.len() { 64 => (BCRYPT_ECDSA_PUBLIC_P256_MAGIC, BCRYPT_ECCPUBLIC_BLOB), 96 => (BCRYPT_ECDSA_PRIVATE_P256_MAGIC, BCRYPT_ECCPRIVATE_BLOB), _ => return None };
    let b = [&ma.to_le_bytes()[..], &32u32.to_le_bytes(), k].concat(); let mut h = null_mut(); (unsafe { BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, null_mut(), loai, &mut h, b.as_ptr(), b.len() as u32, 0) } == 0).then(|| K(h))
}
/// Chu ky ky (hex) co phai cua mot trong cac khoa, cho dung ban va dung noi dung nay
pub fn dung(khoa: &[Khoa], ban: &str, b: &[u8], ky: &str) -> bool {
    let (Some(s), Some(m)) = (tu_hex(ky).filter(|s| s.len() == 64), bam(ban, b)) else { return false };
    khoa.iter().filter_map(|k| nap(k)).any(|k| unsafe { BCryptVerifySignature(k.0, null(), m.as_ptr(), 32, s.as_ptr(), 64, 0) } == 0)
}

// ---------------------------------------------------------------- viec cua tac gia
/// Tao mot cap khoa, ghi khoa rieng ra file. Tra ve khoa cong khai de dan vao khuon/khoa-cong.txt
pub fn tao_khoa(ra: &Path) -> Result<String, Loi> {
    let ra = std::path::absolute(ra).map_err(|e| e.to_string())?; if ra.exists() { return Err(format!("{} đã có, không ghi đè khoá cũ", ra.display()).into()); }
    if ra.ancestors().any(|g| g.join(".git").exists()) { return Err("Không để khoá riêng trong kho Git. Hãy chọn thư mục khác.".into()); }
    let mut b = Xoa(vec![0u8; 256]); let mut n = 0; let mut h = null_mut();
    unsafe {
        if BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut h, 256, 0) != 0 { return Err("Windows không tạo được khoá".into()); } let k = K(h);
        if BCryptFinalizeKeyPair(k.0, 0) != 0 || BCryptExportKey(k.0, null_mut(), BCRYPT_ECCPRIVATE_BLOB, b.0.as_mut_ptr(), b.0.len() as u32, &mut n, 0) != 0 || n != 104 { return Err("Windows không xuất được khoá".into()); }
    }
    fs::write(&ra, format!("# Khoa RIENG ky ban cap nhat TDE Tools. Ai co file nay deu phat hanh duoc ban gia: khong gui cho ai, khong dua len mang. Mat file nay thi khong ky duoc ban moi, nen cat them mot ban o USB.\r\n{}\r\n", hex(&b.0[8..104]))).map_err(|e| format!("không ghi được {}: {e}", ra.display()))?;
    Ok(hex(&b.0[8..72]))
}
/// Ky bo cai, ghi <bo cai>.ky nam canh. cong: khoa cong khai ma may nguoi dung nhan
pub fn ky_file(khoa: &Path, exe: &Path, ban: &str, cong: &[Khoa]) -> Result<PathBuf, Loi> {
    let sai = || Loi::from(format!("{} không phải file khoá riêng", khoa.display()));
    let raw = Xoa(taicho::doc_rieng(khoa)?);
    let k = { let t = std::str::from_utf8(&raw.0).map_err(|_| sai())?; t.lines().filter(|l| !l.starts_with('#')).find_map(|l| tu_hex(l).filter(|k| k.len() == 96)).map(Xoa) }.ok_or_else(sai)?;
    if !cong.iter().any(|c| c[..] == k.0[..64]) { return Err(format!("Khoá này không có trong khuon/khoa-cong.txt lúc build, máy người dùng sẽ không nhận. Hãy thêm dòng sau rồi build lại:\n{}", hex(&k.0[..64])).into()); }
    let b = fs::read(exe).map_err(|e| format!("không đọc được {}: {e}", exe.display()))?; let (m, h) = (bam(ban, &b).ok_or("không tính được mã SHA-256")?, nap(&k.0).ok_or_else(sai)?); let (mut s, mut n) = ([0u8; 64], 0);
    if unsafe { BCryptSignHash(h.0, null(), m.as_ptr(), 32, s.as_mut_ptr(), 64, &mut n, 0) } != 0 || !dung(cong, ban, &b, &hex(&s)) { return Err("Windows không ký được file này".into()); }
    let mut r = exe.as_os_str().to_owned(); r.push(".ky"); let r = PathBuf::from(r); fs::write(&r, hex(&s)).map_err(|e| format!("không ghi được {}: {e}", r.display()))?; Ok(r)
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn chu_ky_net() {
        // khoa va chu ky do .NET tao: dinh dang khong duoc doi, doi la may dang dung khong nhan ban moi
        let k = doc_khoa("# ghi chu\r\n\r\n5caf560f6ed180017d4348d71a56b95f81a5d1ec1b50e8cb89fd5061db8ff88e33eed3d27d5bae6f13dde45b1a58229c24ae48fd11daaa3d5fc2ba6e8c459eed\r\nabc\n"); assert_eq!(k.len(), 1);
        let s = "321ff3460c191596b97c9a500e4074399a161afd0737ed2d8604311200eb83636853e590d921c716068b5571a3a3c08ca1e914c847dba50ae4c65a17c7b8772d"; assert!(dung(&k, "2099.1.2", b"MZthu", s) && dung(&[[1; 64], k[0]], "2099.1.2", b"MZthu", &format!("{s}\r\n")));
        assert!(!dung(&k, "2099.1.3", b"MZthu", s), "gan nhan ban khac"); assert!(!dung(&k, "2099.1.2", b"MZthv", s), "doi noi dung"); assert!(!dung(&[], "2099.1.2", b"MZthu", s) && !dung(&[[1; 64]], "2099.1.2", b"MZthu", s), "khoa khac");
        for x in ["", "zz", &s[2..], &format!("{s}00"), &"0".repeat(128), &s.replace('3', "4"), "<html>ă</html>"] { assert!(!dung(&k, "2099.1.2", b"MZthu", x), "{x}") }
    }
    #[test] fn tao_roi_ky() {
        let g = std::env::temp_dir().join(format!("mtn_ky_{}", std::process::id())); fs::create_dir_all(g.join("kho/.git")).unwrap(); let (f, exe) = (g.join("khoa.txt"), g.join("a.exe")); fs::write(&exe, b"MZ abc").unwrap();
        let c = doc_khoa(&tao_khoa(&f).unwrap()); assert_eq!(c.len(), 1); let r = ky_file(&f, &exe, "2099.1.2", &c).unwrap(); assert_eq!(r, g.join("a.exe.ky")); let s = fs::read_to_string(&r).unwrap(); assert!(dung(&c, "2099.1.2", b"MZ abc", &s) && !dung(&c, "2099.1.2", b"MZ abd", &s));
        // bo cai tu ky chinh no: file dang chay van phai doc duoc
        let toi = g.join("toi.exe"); fs::write(&toi, b"MZ").unwrap(); { use std::os::windows::fs::OpenOptionsExt; let _h = fs::OpenOptions::new().read(true).share_mode(1 | 4).open(&toi).unwrap(); ky_file(&f, &toi, "2099.1.2", &c).unwrap(); }
        // khong de len khoa cu, khong de khoa trong kho ma, khong ky bang khoa ma may nguoi dung khong nhan
        let cu = fs::read(&f).unwrap(); assert!(tao_khoa(&f).is_err()); assert_eq!(fs::read(&f).unwrap(), cu); assert!(tao_khoa(&g.join("kho/khoa.txt")).unwrap_err().chu.contains("Git")); assert!(!g.join("kho/khoa.txt").exists());
        fs::remove_file(&r).unwrap(); assert!(ky_file(&f, &exe, "2099.1.2", &[[1; 64]]).is_err() && ky_file(&f, &exe, "2099.1.2", &[]).is_err() && ky_file(&exe, &exe, "2099.1.2", &c).is_err() && !r.exists());
        assert_ne!(doc_khoa(&tao_khoa(&g.join("khac.txt")).unwrap()), c); fs::remove_dir_all(&g).unwrap();
    }
    /// Khoa dong trong chuong trinh phai doc duoc het, go nham mot dong la may nguoi dung khong cap nhat duoc nua
    #[test] fn khoa_trong_chuong_trinh() { let t = include_str!("../khuon/khoa-cong.txt"); let v = khoa(); assert_eq!(v.len(), t.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).count()); assert!(v.iter().all(|k| nap(k).is_some())); assert!(!v.is_empty(), "phải có khoá công khai, nếu không bản cập nhật sẽ không được ký kiểm tra"); }
}
