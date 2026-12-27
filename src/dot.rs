//! Ve trong tien trinh con. MT6.dll co the sap khi gap cong thuc la va keo sap ca tien trinh goi no: de tien trinh con chiu, me con song de tim ra
//! cong thuc nao gay sap, bo rieng no va lam tiep phan con lai.
//! Hai ben noi voi nhau qua mot file tam, con ghi tung dong ngay truoc va sau moi lan goi MathType nen sap luc nao cung biet dang ve gi.
use crate::loi::{Loi, Ma};
use std::{collections::{HashMap, HashSet}, fs, io::Write, path::Path};

/// Ly do ghi cho cong thuc gay sap (loinoi doi thanh cau de hieu)
pub const SAP: &str = "làm MathType bị sập";
/// Cong thuc chac chan ve duoc, ve truoc de biet MathType con khoe: sap ngay o day thi loi khong nam o cong thuc nao ca
const THU: &str = "thu";
const DUNG_YEN: usize = 2;

/// Ten ngan cua mot cong thuc trong file tam
pub fn ma(m: &[u8]) -> String { use std::hash::{DefaultHasher, Hash, Hasher}; let mut h = DefaultHasher::new(); m.hash(&mut h); format!("{:016x}", h.finish()) }

/// Me dan con: ve rieng tung cai trong rieng (co mat luc sap), bo qua nhung cai trong bo
#[derive(Clone, Default, Debug)]
pub struct Dan { pub rieng: HashSet<String>, pub bo: HashSet<String> }
impl Dan {
    pub fn viet(&self) -> String { self.rieng.iter().map(|x| format!("N {x}\n")).chain(self.bo.iter().map(|x| format!("B {x}\n"))).collect() }
    fn doc(s: &str) -> Dan { let mut d = Dan::default(); for l in s.lines() { match l.split_once(' ') { Some(("N", x)) => { d.rieng.insert(x.into()); } Some(("B", x)) => { d.bo.insert(x.into()); } _ => {} } } d }
}

/// So cua tien trinh con. Ghi thang xuong file, khong dem: sap ngay sau do van con
pub struct So(fs::File);
impl So {
    pub fn mo(p: &Path) -> Result<(So, Dan), Loi> { let e = |e: std::io::Error| Loi::from(format!("không mở được file tạm: {e}")); let d = Dan::doc(&fs::read_to_string(p).map_err(e)?); Ok((So(fs::OpenOptions::new().append(true).open(p).map_err(e)?), d)) }
    fn ghi(&mut self, s: String) { let _ = self.0.write_all(s.as_bytes()); }
    pub fn bat_dau<'a>(&mut self, v: impl Iterator<Item = &'a [u8]>) { let s = v.map(|m| format!(" {}", ma(m))).collect::<String>(); self.ghi(format!("V{s}\n")) }
    pub fn xong(&mut self) { self.ghi("X\n".into()) }
    pub fn thu(&mut self) { self.ghi(format!("V {THU}\n")) }
    pub fn thu_xong(&mut self) { self.ghi("X\nT\n".into()) }
    pub fn loi(&mut self, m: &[u8], chu: &str) { self.ghi(format!("L {} {}\n", ma(m), chu.replace(['\r', '\n'], " "))) }
    pub fn hong(&mut self, e: &Loi) { self.ghi(format!("H {:?} {}\n", e.ma, e.chu.replace(['\r', '\n'], " "))) }
}

/// Dieu tien trinh con ke lai
#[derive(Default, Debug)]
pub struct Ket { /// (ma cong thuc, ly do) MathType tu choi
    loi: Vec<(String, String)>, /// loi cua ca dot
    hong: Option<Loi>, /// dang ve gi luc dung lai
    pub dang: Vec<String>, da_thu: bool }
impl Ket {
    pub fn doc(s: &str) -> Ket {
        let mut k = Ket::default();
        for l in s.lines() { let (a, b) = l.split_once(' ').unwrap_or((l, "")); match a {
            "V" => k.dang = b.split(' ').map(ToString::to_string).collect(), "X" => k.dang.clear(), "T" => k.da_thu = true,
            "L" => if let Some((m, c)) = b.split_once(' ') { k.loi.push((m.into(), c.into())) },
            "H" => if let Some((m, c)) = b.split_once(' ') { let ma = [Ma::ChuaCaiMt, Ma::MtBan, Ma::MtKhongLen, Ma::QuaPhien, Ma::Sap, Ma::KhongMo, Ma::FileHong].into_iter().find(|x| format!("{x:?}") == m).unwrap_or(Ma::Khac); k.hong = Some(Loi::moi(ma, c)) },
            _ => {} } }
        k
    }
}

/// Goi tien trinh con den khi khong con gi de ve. chua: ma nhung cong thuc chua co trong bo nho; chay: (thoat binh thuong, dieu con ke lai).
/// Tra ve (ma, ly do) nhung cong thuc phai bo
pub fn dieu_phoi(mut chua: impl FnMut() -> Vec<String>, mut chay: impl FnMut(&Dan) -> Result<(bool, Ket), Loi>) -> Result<HashMap<String, String>, Loi> {
    let (mut rieng, mut bo, mut yen) = (HashSet::new(), HashMap::new(), 0);
    loop {
        let con = chua().into_iter().filter(|x| !bo.contains_key(x)).count(); if con == 0 { return Ok(bo); }
        let truoc = (con, rieng.len()); let (thoat, k) = chay(&Dan { rieng: rieng.clone(), bo: bo.keys().cloned().collect() })?;
        if let Some(e) = k.hong { return Err(e); }
        bo.extend(k.loi);
        if !thoat { match &k.dang[..] {
            // MathType vua ve duoc cong thuc thu ma sap dung o day, lai dang ve co mot minh no
            [x] if k.da_thu && x != THU => { bo.insert(x.clone(), SAP.into()); }
            v => rieng.extend(v.iter().filter(|x| *x != THU).cloned()) } }
        // khong ve them duoc gi, cung khong biet them gi
        yen = if (chua().into_iter().filter(|x| !bo.contains_key(x)).count(), rieng.len()) == truoc { yen + 1 } else { 0 };
        if yen >= DUNG_YEN { return Err("MathType dừng giữa chừng, còn nhiều công thức chưa vẽ được. Hãy đóng hết Word và MathType rồi chạy lại".into()); }
    }
}

/// Chay tien trinh con toi khi xong. Me bi tat ngang thi con tat theo; MathType do con mo ra thi khong, vi nguoi dung co the dang dung no
pub fn chay_con(c: &mut std::process::Command) -> Result<Option<i32>, Loi> {
    use std::os::windows::io::AsRawHandle; use windows_sys::Win32::{Foundation::CloseHandle, System::JobObjects::*};
    struct Nhom(*mut std::ffi::c_void); impl Drop for Nhom { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
    let mut p = c.spawn().map_err(|e| e.to_string())?;
    let _nhom = unsafe {
        let j = Nhom(CreateJobObjectW(std::ptr::null(), std::ptr::null())); let mut g: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed(); g.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
        if SetInformationJobObject(j.0, JobObjectExtendedLimitInformation, &g as *const _ as _, std::mem::size_of_val(&g) as u32) != 0 { AssignProcessToJobObject(j.0, p.as_raw_handle()); } j };
    Ok(p.wait().map_err(|e| e.to_string())?.code())
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::cell::RefCell;
    /// MathType gia: ve gop tung nhom 4, gap cong thuc trong xau thi sap, trong che thi tu choi. (ket qua, da ve, so lan sap)
    fn chay(n: usize, xau: &[usize], che: &[usize], hong_san: bool) -> (Result<HashMap<String, String>, Loi>, HashSet<String>, usize) {
        let ten = |i: usize| ma(&[i as u8]); let (xong, sap) = (RefCell::new(HashSet::new()), RefCell::new(0)); let co = |v: &[usize], x: &str| v.iter().any(|&i| ten(i) == x);
        let f = std::env::temp_dir().join(format!("mtn_dot_thu_{}_{n}_{}_{}.txt", std::process::id(), xau.len(), che.len()));
        let r = dieu_phoi(|| (0..n).map(ten).filter(|x| !xong.borrow().contains(x)).collect(), |d| {
            fs::write(&f, d.viet()).unwrap(); let (mut s, d) = So::mo(&f).unwrap(); let ket = |tot: bool| Ok((tot, Ket::doc(&fs::read_to_string(&f).unwrap())));
            let con: Vec<usize> = (0..n).filter(|&i| !xong.borrow().contains(&ten(i)) && !d.bo.contains(&ten(i))).collect(); let (le, gop): (Vec<usize>, Vec<usize>) = con.into_iter().partition(|&i| d.rieng.contains(&ten(i)));
            if !d.rieng.is_empty() { s.thu(); if hong_san { return ket(false); } s.thu_xong() }
            for g in gop.chunks(4).chain(le.chunks(1)) {
                let b: Vec<[u8; 1]> = g.iter().map(|&i| [i as u8]).collect(); s.bat_dau(b.iter().map(|x| &x[..]));
                if hong_san || g.iter().any(|&i| co(xau, &ten(i))) { *sap.borrow_mut() += 1; return ket(false); }
                for (&i, m) in g.iter().zip(&b) { if co(che, &ten(i)) { s.loi(m, "từ chối (mã -3)") } else { xong.borrow_mut().insert(ten(i)); } } s.xong();
            }
            ket(true)
        }); let _ = fs::remove_file(&f); (r, xong.into_inner(), sap.into_inner())
    }
    #[test] fn khong_sap_thi_mot_dot() { let (r, x, s) = chay(10, &[], &[], false); assert_eq!((r.unwrap().len(), x.len(), s), (0, 10, 0)); }
    #[test] fn chi_bo_dung_cong_thuc_gay_sap() {
        let (r, x, s) = chay(20, &[2, 3, 17], &[5], false); let r = r.unwrap(); let k = |i: usize| r.get(&ma(&[i as u8])).map(|x| x.as_str());
        assert_eq!(r.len(), 4); for i in [2, 3, 17] { assert_eq!(k(i), Some(SAP), "{i}") } assert_eq!(k(5), Some("từ chối (mã -3)")); assert_eq!(x.len(), 16); assert!(s <= 5, "{s}");
    }
    #[test] fn ca_file_deu_gay_sap() { let (r, x, _) = chay(6, &[0, 1, 2, 3, 4, 5], &[], false); assert_eq!((r.unwrap().len(), x.len()), (6, 0)); }
    /// MathType hong han thi bao, khong do loi cho tung cong thuc
    #[test] fn mathtype_hong_han() { let (r, _, s) = chay(200, &[], &[], true); assert!(r.unwrap_err().chu.contains("MathType dừng giữa chừng")); assert!(s < 5, "{s}"); }
    #[test] fn loi_ca_dot_giu_dung_ma() {
        for ma in [Ma::ChuaCaiMt, Ma::MtBan, Ma::MtKhongLen, Ma::QuaPhien] { let mut lan = 0; let e = dieu_phoi(|| vec!["a".into()], |_| { lan += 1; Ok((false, Ket::doc(&format!("V a\nX\nH {ma:?} câu báo\n")))) }).unwrap_err(); assert_eq!((e, lan), (Loi::moi(ma, "câu báo"), 1)); }
    }
}
