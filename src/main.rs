//! TDE Tools: dua file Word vao, moi loai cong thuc (TeX, Equation cua Word, cong thuc cu, MathType font khac) ra MathType Euclid 12.
#![windows_subsystem = "windows"]
// FFI trong word.rs/caidat.rs/mt.rs dung kieu va vtable COM/VARIANT 64-bit: chi dung tren Windows x86_64
#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
compile_error!("TDE Tools chỉ hỗ trợ Windows x86_64");
mod bang; mod bangviet; mod caidat; mod capnhat; mod chandoan; mod cuaso; mod doctor; mod docx; mod dot; mod font; mod form; mod goi; mod goviet; mod hodo; mod nguon; mod chuky; mod ketqua; mod kieu; mod kyhieu; mod lo; mod loi; mod loinoi; mod mt; mod mtef; mod ngoac; mod nhatky; mod nut; mod paths; mod taicho; mod text; mod ve; mod viet; mod word; mod xemtruoc; mod xml;
use ketqua::{noi, Can, Tin, Viec};
use loi::{Loi, Ma};
use std::{path::{Path, PathBuf}, time::Instant};

const NHOM: usize = 40;              // so cong thuc gop vao mot lan goi MathType
fn dot_ve() -> usize { std::env::var("MT_DOT").ok().and_then(|x| x.parse().ok()).unwrap_or(3000) }            // MathType tu ngat sau chung 16.000 cong thuc: moi tien trinh chi ve mot dot

/// Chay f; f sap thi thanh loi co cho sap, khong keo sap ca file
pub fn an_toan<T, E: From<Loi>>(f: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(Loi::moi(Ma::Sap, format!("lỗi trong chương trình ({}), hãy gửi file này để sửa", giu(&SAP))).into()))
}
/// Khoa ma khong so nhan khac da sap luc dang giu: du lieu cua cua so van dung duoc
pub fn giu<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
static SAP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// Vị trí lỗi sập gần nhất (file:dòng) để đưa vào chẩn đoán
pub fn vi_tri_sap() -> String { giu(&SAP).clone() }

/// File ket qua do chinh chuong trinh ghi ra canh file goc. _Format, _Nguon co the la ten nguoi dung dat nen phai thay file goc moi tinh
fn tu_tao(p: &Path) -> bool {
    let t = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    t.ends_with("_mathtype.docx") || ["_format.docx", "_nguon.docx"].iter().any(|d| t.strip_suffix(d).is_some_and(|g| p.with_file_name(format!("{g}.docx")).is_file()))
}
/// Thu muc/junction/symlink: khong duyet vao de tranh vong lap vo han
fn lien_ket(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    p.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink() || m.file_attributes() & 0x400 != 0)
}
fn gom(p: &Path, o: &mut Vec<PathBuf>) {
    if p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect(); v.sort(); for x in v {
        if x.is_dir() { if !lien_ket(&x) && x.file_name().is_none_or(|t| t.to_string_lossy() != taicho::THU_MUC) { gom(&x, o) } }
        else if x.is_file() && !tu_tao(&x) { gom(&x, o) }
    } return; }
    let t = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    if t.ends_with(".docx") && !t.starts_with("~$") { o.push(p.into()) }
}

/// Mốc tiến độ trong một đợt --dot: (bắt đầu, kết thúc đợt, tổng). Bắt đầu tính cả công thức đã có trong cache/đã loại
fn moc_tien_do(can: usize, moi: usize, dot: usize) -> (usize, usize, usize) {
    let bat_dau = can.saturating_sub(moi); (bat_dau, bat_dau + moi.min(dot), can)
}
fn bao_tien_do(xong: usize, tong: usize) { ketqua::tien_do_so(xong, tong); }
fn ve_cac_nhom<'a>(may: &mt::May, ph: &mut lo::Phong, kho: &mut mt::Kho, so: &mut dot::So, mut hang: Vec<&[(&'a [u8], (Vec<u8>, u8))]>, le: &mut Vec<&'a [u8]>, (xong, goi, het, tong): (&mut usize, &mut usize, usize, usize)) {
    while let Some(g) = hang.pop() {
        if g.len() == 1 { le.push(g[0].0); continue; }
        let ds: Vec<_> = g.iter().map(|x| x.1.clone()).collect(); *goi += 1; so.bat_dau(g.iter().map(|x| x.0));
        let kq = an_toan::<_, Loi>(|| Ok(lo::ve(may, ph, &ds))).unwrap_or(None); so.xong();
        match kq {
            Some(v) => { for (x, a) in g.iter().zip(v) { kho.them(x.0, a) } *xong += g.len(); if *xong <= het { bao_tien_do(*xong, tong) } }
            None => { let (a, b) = g.split_at(g.len() / 2); hang.push(b); hang.push(a) }
        }
    }
}
/// Tien trinh con: ve mot dot cong thuc chua co trong bo nho, ghi vao so dang ve gi va cong thuc nao MathType tu choi
fn ve(can: &[&[u8]], kho: &mut mt::Kho, so: &mut dot::So, dan: &dot::Dan) -> Result<(), Loi> {
    let moi: Vec<&[u8]> = can.iter().copied().filter(|m| kho.lay(m).is_none() && (dan.bo.is_empty() || !dan.bo.contains(&dot::ma(m)))).collect();
    if moi.is_empty() { return Ok(()); }
    let may = mt::May::mo()?; let t = Instant::now();
    let dot = dot_ve(); let (bat_dau, het, tong) = moc_tien_do(can.len(), moi.len(), dot); let n = moi.len().min(dot);
    if !dan.rieng.is_empty() { so.thu(); may.ve(&mtef::tu_tex("x")?)?; so.thu_xong() }
    let (mut xong, mut goi) = (bat_dau, 0);
    let mut ph = lo::Phong::moi(); let (mut gop, mut le) = (vec![], vec![]);
    let ng = |m: &[u8]| ngoac::sua(m).unwrap_or_else(|| m.to_vec());
    let (rieng, chung): (Vec<&[u8]>, Vec<&[u8]>) = moi[..n].iter().partition(|m| !dan.rieng.is_empty() && dan.rieng.contains(&dot::ma(m)));
    for m in chung { match lo::than(&ng(m)) { Some(b) => gop.push((m, b)), None => le.push(m) } }
    let hang: Vec<&[(&[u8], (Vec<u8>, u8))]> = gop.chunks(NHOM).rev().collect();
    ve_cac_nhom(&may, &mut ph, kho, so, hang, &mut le, (&mut xong, &mut goi, het, tong));
    le.extend(rieng); let sole = le.len();          // cong thuc dang nghi de cuoi: cong thuc lanh duoc ve truoc
    for m in le {
        so.bat_dau([m].into_iter()); let kq = an_toan(|| may.ve(&ng(m)).and_then(|a| match font::sua(&a.mtef).0 { Some(x) => may.ve(&ng(&x)), None => match ngoac::sua(&a.mtef) { Some(x) => may.ve(&x), None => Ok(a) } })); goi += 1; so.xong();
        match kq { Ok(a) => kho.them(m, a), Err(e) if e.ma == Ma::QuaPhien => return Err(e), Err(e) => so.loi(m, &e.chu) }
        xong += 1; if xong % 10 == 0 || xong == het { bao_tien_do(xong, tong) }
    }
    ketqua::het_tien_do(); if loinoi::ky_thuat() { noi(Tin::Dong(format!("Gọi MathType {goi} lần ({sole} công thức vẽ lẻ), {:.1} giây", t.elapsed().as_secs_f64()))) } Ok(())
}

/// Lenh kiem cho nguoi phat trien: ve gop roi so tung cong thuc voi ban ve le
fn soat(f: &Path) -> Result<(), Loi> {
    let d = docx::TaiLieu::doc(f, false)?; let may = mt::May::mo()?; let mut ph = lo::Phong::moi(); let v: Vec<_> = d.can_ve().into_iter().filter_map(|m| lo::than(m).map(|b| (m, b))).collect(); let tong = d.can_ve().len();
    let (mut t1, mut t2, mut ok, mut khac, mut hong) = (0.0, 0.0, 0, 0, 0); let mut lech = std::collections::BTreeMap::new();
    for g in v.chunks(NHOM) {
        let ds: Vec<_> = g.iter().map(|x| x.1.clone()).collect(); let t = Instant::now(); let r = lo::ve(&may, &mut ph, &ds); t1 += t.elapsed().as_secs_f64();
        let Some(r) = r else { hong += 1; continue };
        for (x, a) in g.iter().zip(&r) {
            let t = Instant::now(); let b = may.ve(x.0)?; t2 += t.elapsed().as_secs_f64();
            if lo::giong(a, &b) { ok += 1 } else { khac += 1; if khac < 6 { println!("KHÁC: {:?} / {:?}\n  {:02x?}", a.dims, b.dims, x.1.0); } }
            if (a.dims[1] - b.dims[1]).abs() > 32 && std::env::var_os("MT_XEM").is_some() { println!("{:?} {:?} {:02x?}", a.dims, b.dims, &x.1.0[..x.1.0.len().min(50)]) }
            *lech.entry([a.dims[0] - b.dims[0], a.dims[1] - b.dims[1], a.dims[2] - b.dims[2]]).or_insert(0) += 1;
        }
        if t2 > 45.0 { break; }
    }
    println!("gộp được {}/{tong}; giống {ok}, khác {khac}, nhóm hỏng {hong}; gộp {t1:.2}s, lẻ {t2:.2}s\nlệch khung (1/32 pt) rộng, cao, chân: {lech:?}", v.len()); Ok(())
}

fn tim_thay(tong: usize, s: String) { noi(Tin::Dong(format!("Tìm thấy {tong} công thức: {s}."))); noi(Tin::Tong(tong)) }
fn sua_xong(n: usize, t: Instant) { noi(Tin::Chinh(format!("Đã sửa xong {n} công thức ({:.0} giây).", t.elapsed().as_secs_f64().ceil()))); noi(Tin::Sua(n)) }
/// Cong thuc da dung font tu truoc, chi co anh lam Word mat ngoac khi xuat PDF
fn bao_pdf(n: usize) { if n > 0 { noi(Tin::Dong(format!("Trong đó {n} công thức cũ được sửa ảnh để xuất PDF không mất ngoặc."))) } }
/// Bang TeX da doi va bang con phai xem lai; true: khong con bang nao hong
fn bao_bang(q: &docx::Dem) -> bool {
    if q.bang > 0 { noi(Tin::Dong(format!("Đã đổi {} bảng TeX thành bảng Word.", q.bang))) }
    if !q.bang_loi.is_empty() { noi(Tin::Xem(format!("Còn {} bảng TeX chưa đổi được, vẫn giữ nguyên như cũ:", q.bang_loi.len()))); for x in q.bang_loi.iter().take(30) { noi(Tin::Xem(format!("- {x}"))) } }
    q.bang_loi.is_empty()
}
fn ky_tu(n: usize) { noi(Tin::Dong(format!("Số ký tự: {} (không tính công thức).", loinoi::so(n)))); noi(Tin::KyTu(n)) }
fn ban_cu() -> String { format!("Bản cũ vẫn còn, nằm trong thư mục \"{}\" cạnh file này.", taicho::THU_MUC) }
/// Bao mot nhom viec nguoi dung phai xem lai, toi da 30 muc
fn can_xem(c: Can, tua: String, v: &[String], dau: &str, nua: Option<&str>) { noi(Tin::Can(c)); noi(Tin::Xem(tua)); for x in v.iter().take(30) { noi(Tin::Xem(format!("{dau}{x}"))) } if let Some(s) = nua.filter(|_| v.len() > 30) { noi(Tin::Dong(s.into())) } }
fn bao_tran(v: &[(String, f64, f64)], nua: Option<&str>) { can_xem(Can::Tran, format!("Có {} công thức dài hơn dòng, bị tràn lề. Hãy tách làm hai hoặc xuống dòng:", v.len()), &v.iter().map(|(g, w, d)| format!("{}: dài {:.1} cm, dòng chỉ {:.1} cm", if g.is_empty() { "Đầu file".into() } else { format!("Gần chữ \"{g}\"") }, w / 28.3465, d / 28.3465)).collect::<Vec<_>>(), "* ", nua) }

/// Tach "--format [sach|tam-duc|de-on]" khoi cac tham so. Khong ghi loai thi la sach, nhu cac ban truoc
fn lay_mau(a: &mut Vec<String>) -> Result<Option<form::Mau>, String> {
    let Some(i) = a.iter().position(|x| x == "--format") else { return Ok(None) }; a.remove(i); let Some(x) = a.get(i) else { return Ok(Some(form::Mau::default())) };
    if let Some(m) = form::Mau::doc(x) { a.remove(i); return Ok(Some(m)); }
    if x.starts_with("--") || x.to_lowercase().ends_with(".docx") || Path::new(x).exists() { return Ok(Some(form::Mau::default())); }
    Err(format!("không có format {x}. Chọn một trong ba: {}", form::Mau::HET.map(|m| format!("{} ({})", m.ma(), m.ten())).join(", ")))
}
/// Phần chuẩn bị dùng chung cho `lam_form` và xem trước đầy đủ: đổi công thức sang MathType rồi xếp thử,
/// không ghi file đích, không sao lưu, không thay file gốc và không gọi `noi`.
pub(crate) struct ChuanBi { pub bytes: Vec<u8>, pub bao: form::Bao, pub kn: nguon::Bao, pub ten: Option<String>, pub ro: bool, pub loi: Vec<String> }
pub(crate) fn chuan_bi_form(f: &Path, d: &docx::TaiLieu, mau: form::Mau, ng: &Option<(String, nguon::Che)>) -> Result<ChuanBi, Loi> { chuan_bi_form_voi(f, d, mau, ng, true) }
/// Như `chuan_bi_form` nhưng xem trước: không ghi nhật ký khi MathType sập
pub(crate) fn chuan_bi_form_xem(f: &Path, d: &docx::TaiLieu, mau: form::Mau, ng: &Option<(String, nguon::Che)>) -> Result<ChuanBi, Loi> { chuan_bi_form_voi(f, d, mau, ng, false) }
fn chuan_bi_form_voi(f: &Path, d: &docx::TaiLieu, mau: form::Mau, ng: &Option<(String, nguon::Che)>, ghi_log: bool) -> Result<ChuanBi, Loi> {
    let ma = std::process::id(); let mut loi = d.dem.loi.clone();
    let nguon = if d.tong() + d.dem.bang + d.dem.so == 0 { std::borrow::Cow::Borrowed(d.goc()) } else {
        let (kho, l, _) = ve_het_voi(f, d, false, ghi_log)?; loi.extend(l);
        let tam = std::env::temp_dir().join(format!("mtn_form_{ma}.docx")); let _don = Don(Some(tam.clone()));
        d.ghi(|m| kho.lay(m), &tam)?; std::borrow::Cow::Owned(std::fs::read(&tam).map_err(|e| e.to_string())?)
    };
    let (ten, ro) = ten_nguon(f, ng); let (moi, kn) = nguon::ghi(nguon.as_ref(), ten.as_deref(), &che(ng))?;
    let (bytes, bao) = form::dung(moi.as_deref().unwrap_or(nguon.as_ref()), mau)?;
    Ok(ChuanBi { bytes, bao, kn, ten, ro, loi })
}
/// Format ca file theo mot trong ba format cua trung tam: doi cong thuc sang MathType truoc (can be rong that de xep phuong an), roi dung lai tung cau
fn lam_form(f: &Path, ra: Option<&Path>, tai_cho: bool, mau: form::Mau, ng: &Option<(String, nguon::Che)>) -> Result<bool, Loi> {
    let t = Instant::now(); if tai_cho { taicho::doc_rieng(f)?; } let d = docx::TaiLieu::doc(f, false)?; let ma = std::process::id();
    let pdf = d.dem.mat_ngoac; tim_thay(d.tong() + d.dem.san + d.dem.loi.len(), format!("{} cần sửa, {} đã đúng sẵn", d.tong() + pdf + d.dem.loi.len(), d.dem.san - pdf));
    noi(Tin::Tien(format!("Đang xếp câu theo format {}...", mau.ten())));
    let ChuanBi { bytes: b, bao, kn, ten, ro, loi } = chuan_bi_form(f, &d, mau, ng)?;
    let ra = if tai_cho { f.with_file_name(format!("~mtn{ma}.tmp")) } else { ra.map_or_else(|| f.with_file_name(format!("{}_Format.docx", f.file_stem().unwrap().to_string_lossy())), |x| x.into()) }; if taicho::trung(&ra, f) { return Err("không ghi đè file gốc".into()); }
    let _don = Don(tai_cho.then(|| ra.clone())); taicho::ghi_ra(&ra, &b)?;
    let s = docx::TaiLieu::doc(&ra, false)?.dem; if tai_cho { let sl = taicho::thay(f, &ra, d.goc())?; noi(Tin::SaoLuu(sl.display().to_string())); }
    sua_xong((d.tong() + pdf + d.dem.loi.len()).saturating_sub(loi.len()), t); bao_pdf(pdf);
    noi(Tin::Form(format!("{} câu: {} TN, {} ĐS, {} TLN, {} TL", bao.dem.iter().sum::<usize>(), bao.dem[0], bao.dem[1], bao.dem[2], bao.dem[3]))); noi(Tin::Dong(format!("Format đã dùng: {}.", mau.ten())));
    noi(if tai_cho { Tin::Dong(ban_cu()) } else { Tin::Ra(ra.display().to_string()) });
    ky_tu(s.chu); let bang = bao_bang(&d.dem);
    if ng.is_some() || kn.moi + kn.thay > 0 { bao_nguon(ten.as_deref(), &kn, f, ro, &che(ng)) }
    if bao.phan > 0 { noi(Tin::Dong(format!("Đã sửa {} tiêu đề phần cho khớp số câu thật.", bao.phan))) }
    if bao.doan > 0 { noi(Tin::Xem(format!("Có {} câu không ghi thẻ, chương trình tự đoán loại. Đoán sai thì thêm [TN], [DS], [TLN] hoặc [TL] rồi bấm lại.", bao.doan))) }
    if !bao.canh.is_empty() { can_xem(Can::Form, format!("Có {} chỗ format cần xem lại:", bao.canh.len()), &bao.canh, "- ", None) }
    if !loi.is_empty() { can_xem(Can::CongThuc, format!("Còn {} công thức chưa sửa được, vẫn giữ nguyên như cũ:", loi.len()), &loinoi::gom(&loi), "- ", None) }
    if !s.tran.is_empty() { bao_tran(&s.tran, None) }
    Ok(loi.is_empty() && bao.canh.is_empty() && s.tran.is_empty() && ro && bang)
}
pub(crate) fn che(ng: &Option<(String, nguon::Che)>) -> nguon::Che { ng.as_ref().map_or(nguon::Che::Moi, |x| x.1.clone()) }
/// Ten nguon se ghi; "auto" thi lay theo ten file. false: ten file khong giong nguon de nen khong ghi
pub(crate) fn ten_nguon(f: &Path, ng: &Option<(String, nguon::Che)>) -> (Option<String>, bool) {
    match ng { None => (None, true), Some((t, _)) if t == "auto" => { let s = nguon::tu_ten(&f.file_stem().unwrap_or_default().to_string_lossy()); if nguon::ro(&s) { (Some(s), true) } else { (None, false) } } Some((t, _)) => (Some(t.clone()), true) }
}
fn bao_nguon(ten: Option<&str>, k: &nguon::Bao, f: &Path, ro: bool, che: &nguon::Che) {
    if let nguon::Che::Cu(x) = che { let cu = k.ke.iter().find(|y| nguon::khoa(&y.0) == *x).map_or(x.as_str(), |y| &y.0); let ten = nguon::sach(ten.unwrap_or("")); if ten.is_empty() { noi(Tin::Nguon(Viec::Xoa, format!("Đã xoá nguồn ({cu}) ở {} câu.", k.thay))) } else { noi(Tin::Nguon(Viec::Doi, format!("Đã đổi nguồn ({cu}) thành ({ten}) ở {} câu.", k.thay))) } if k.giu > 0 { noi(Tin::Nguon(Viec::Giu, format!("Giữ nguyên {} câu có nguồn khác.", k.giu))) } return; }
    if ten == Some("") { noi(Tin::Nguon(Viec::Xoa, format!("Đã xoá nguồn của {} câu.", k.thay))) } else if k.moi + k.thay > 0 { noi(Tin::Nguon(Viec::Ghi, format!("Đã ghi nguồn cho {} câu{}.", k.moi + k.thay, ten.map_or(String::new(), |t| format!(": ({})", nguon::sach(t)))))) }
    if k.giu > 0 { noi(Tin::Nguon(Viec::Giu, format!("Giữ nguyên {} câu đã có nguồn.", k.giu))) }
    if !ro && k.the == 0 { can_xem(Can::Nguon, format!("Có tên file \"{}\" không giống nguồn đề nên chưa ghi nguồn. Hãy đổi tên file, ví dụ GK2 25-26 THPT Duy Tân, hoặc gõ dòng [NGUỒN] GK2 25-26 THPT Duy Tân ở đầu file.", f.file_stem().unwrap_or_default().to_string_lossy()), &[], "", None) }
}
/// Chi ghi nguon vao dau cau, khong dung den cong thuc va dinh dang. con_sua: sau do con sua cong thuc, nen file khong co cau nao thi chi nhac chu khong dung
fn lam_nguon(f: &Path, ra: Option<&Path>, tai_cho: bool, ng: &Option<(String, nguon::Che)>, con_sua: bool) -> Result<bool, Loi> {
    let goc = if tai_cho { taicho::doc_rieng(f)? } else { std::fs::read(f).map_err(|e| Loi::moi(Ma::KhongMo, format!("không đọc được file: {e}")))? }; let (ten, ro) = ten_nguon(f, ng); let (b, k) = nguon::ghi(&goc, ten.as_deref(), &che(ng))?;
    let hong = match che(ng) { _ if ro && k.moi + k.thay + k.giu == 0 && ten.as_deref() != Some("") => Some("không thấy câu nào. Mỗi câu phải bắt đầu bằng \"Câu 1:\"".to_string()), nguon::Che::Cu(x) if k.thay == 0 => Some(format!("không có câu nào mang nguồn ({x})")), _ => None };
    if let Some(x) = hong { if con_sua { can_xem(Can::Nguon, format!("Có nguồn chưa ghi được: {x}"), &[], "", None); return Ok(false); } return Err(x.into()); }
    if let Some(b) = b {
        let r = if tai_cho { f.with_file_name(format!("~mtn{}.tmp", std::process::id())) } else { ra.map_or_else(|| f.with_file_name(format!("{}_Nguon.docx", f.file_stem().unwrap().to_string_lossy())), |x| x.into()) }; if taicho::trung(&r, f) { return Err("không ghi đè file gốc".into()); }
        let _don = Don(tai_cho.then(|| r.clone())); taicho::ghi_ra(&r, &b)?;
        noi(if tai_cho { Tin::SaoLuu(taicho::thay(f, &r, &goc)?.display().to_string()) } else { Tin::Ra(r.display().to_string()) });
    } else if !tai_cho {
        // khong co gi doi ma nguoi goi da chi cho ghi thi van phai co file o do
        if let Some(r) = ra { if taicho::trung(r, f) { return Err("không ghi đè file gốc".into()); } chep_ra(&goc, Some(r))?; }
    }
    bao_nguon(ten.as_deref(), &k, f, ro, &che(ng)); if tai_cho && k.moi + k.thay > 0 { noi(Tin::Dong(ban_cu())) } Ok(ro)
}
/// Ve moi cong thuc con thieu trong tien trinh con, het dot nay toi dot khac (MathType tu ngat khi ve qua nhieu).
/// Tra ve (bo nho, loi co ten tung cong thuc, so doi tuong nhung bi bo lai)
fn ve_het(f: &Path, d: &docx::TaiLieu, theo: bool) -> Result<(mt::Kho, Vec<String>, usize), Loi> { ve_het_voi(f, d, theo, true) }
fn ve_het_voi(f: &Path, d: &docx::TaiLieu, theo: bool, ghi_log: bool) -> Result<(mt::Kho, Vec<String>, usize), Loi> {
    let can: Vec<(String, &[u8])> = d.can_ve().into_iter().map(|m| (dot::ma(m), m)).collect(); let tam = std::env::temp_dir().join(format!("mtn_dot_{}.txt", std::process::id())); let _don = Don(Some(tam.clone())); let mut kho = None;
    let vua_chay = std::cell::Cell::new(false);       // chi nap lai bo nho sau khi tien trinh con vua ghi them cong thuc moi
    let bo = dot::dieu_phoi(|| { if kho.is_none() || vua_chay.replace(false) { kho = Some(mt::Kho::mo()); } let k = kho.as_ref().unwrap(); can.iter().filter(|x| k.lay(x.1).is_none()).map(|x| x.0.clone()).collect() }, |dan| {
        vua_chay.set(true);
        std::fs::write(&tam, dan.viet()).map_err(|e| format!("không ghi được file tạm: {e}"))?;
        let r = dot::chay_con(std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?).stdout(if ketqua::la_json() { std::process::Stdio::null() } else { std::process::Stdio::inherit() }).arg("--dot").arg(&tam).args(theo.then_some("--theo")).arg(f))?;
        let k = dot::Ket::doc(&std::fs::read_to_string(&tam).map_err(|e| format!("không đọc được file tạm: {e}"))?); let thoat = matches!(r, Some(0 | 2));
        if !thoat && ghi_log { nhatky::ghi(&format!("MathType sập khi vẽ {} công thức, mã {:#x}", k.dang.len(), r.unwrap_or(-1))) }
        Ok((thoat, k)) })?;
    let (mut loi, mut ole) = (vec![], 0); for (m, x) in &can { if let Some(l) = bo.get(m) { for (t, o) in d.ten(x) { loi.push(format!("{t}: {l}")); ole += o as usize } } }
    Ok((kho.unwrap(), loi, ole))
}
/// Tien trinh con cua ve_het: loi ca dot ghi vao so cho me bao, khong tu noi gi
fn dot_con(tam: &Path, f: &Path, theo: bool) -> i32 {
    #[link(name = "kernel32")] extern "system" { fn SetErrorMode(m: u32) -> u32; } unsafe { SetErrorMode(3); }          // sap thi thoat luon, khong hien hop thoai cua Windows
    let Ok((mut so, dan)) = dot::So::mo(tam) else { return 2 };
    match an_toan(|| { let d = docx::TaiLieu::doc(f, theo)?; ve(&d.can_ve(), &mut mt::Kho::mo(), &mut so, &dan) }) { Ok(()) => 0, Err(e) => { so.hong(&e); 2 } }
}

/// Xoa file tam khi ra khoi ham, ke ca luc loi
struct Don(Option<PathBuf>);
impl Drop for Don { fn drop(&mut self) { if let Some(p) = &self.0 { let _ = std::fs::remove_file(p); } } }

/// Khong co gi phai sua ma nguoi goi da chi cho ghi: van phai co file o do
fn chep_ra(goc: &[u8], ra: Option<&Path>) -> Result<(), Loi> { if let Some(r) = ra { taicho::ghi_ra(r, goc)?; noi(Tin::Ra(r.display().to_string())) } Ok(()) }
/// Chi xem, khong ghi gi: con cho nao chua dung chuan MathType Euclid 12 khong
fn lam_kiem(f: &Path) -> Result<bool, Loi> {
    let d = docx::TaiLieu::doc(f, false)?; let q = &d.dem; let mut v: Vec<String> = [(q.tex, "công thức TeX $...$ chưa đổi"), (q.eq, "Equation của Word chưa đổi"), (q.cu, "công thức kiểu cũ chưa đổi"), (q.mt, "công thức MathType khác font Euclid"), (q.mat_ngoac, "công thức có ảnh cũ, xuất PDF sẽ mất ngoặc"), (q.bang, "bảng TeX chưa đổi")].iter().filter(|x| x.0 > 0).map(|x| format!("{} {}", x.0, x.1)).collect(); v.extend(loinoi::gom(&q.loi));
    noi(Tin::Dong(format!("{} công thức đã đúng MathType Euclid 12.", q.san - q.mat_ngoac))); noi(Tin::Tong(d.tong() + q.san + q.loi.len())); if !v.is_empty() { can_xem(Can::CongThuc, "Chưa sạch, cần sửa:".into(), &v, "- ", None) }
    let bang = q.bang_loi.is_empty();
    if !bang { bao_bang(&docx::Dem { bang_loi: q.bang_loi.clone(), ..Default::default() }); }
    if !q.tran.is_empty() { bao_tran(&q.tran, None) }
    Ok(v.is_empty() && bang && q.tran.is_empty())
}

fn lam(f: &Path, ra: Option<&Path>, tai_cho: bool, theo: bool) -> Result<bool, Loi> {
    let t = Instant::now(); let xem = |k: &str| if std::env::var_os("MT_XEM").is_some() { noi(Tin::Dong(format!("[{k}] {:.2}s", t.elapsed().as_secs_f64()))) };
    if tai_cho { taicho::doc_rieng(f)?; }        // file con mo thi bao ngay, khoi ton cong ve
    if let Some(r) = ra.filter(|_| !tai_cho) { if taicho::trung(r, f) { return Err("không ghi đè file gốc".into()); } taicho::thu_ra(r)?; }
    let d = docx::TaiLieu::doc(f, theo)?; let mut tran = d.dem.tran.clone(); let mut chu = d.dem.chu; xem("doc"); let can = d.can_ve(); let q = &d.dem;
    if loinoi::ky_thuat() { let kho = mt::Kho::mo(); let chua = can.iter().filter(|m| kho.lay(m).is_none()).count(); noi(Tin::Dong(format!("TeX {} | Equation Word {} | công thức cũ {} | MathType khác font {} | đã đúng Euclid 12: {}", q.tex, q.eq, q.cu, q.mt, q.san))); noi(Tin::Dong(format!("{} công thức khác nhau, {} phải vẽ mới", can.len(), chua))) }
    let mut loi = q.loi.clone(); let mut con_lech = false;
    let pdf = q.mat_ngoac; if d.tong() + pdf + q.bang + q.so == 0 { if q.san + loi.len() == 0 { noi(Tin::KhongGi("Không có gì phải sửa: file này không có công thức nào.".into())); noi(Tin::Tong(0)) } else if loi.is_empty() { noi(Tin::KhongGi(format!("Không có gì phải sửa: cả {} công thức đã đúng {}.", q.san, if theo { "màu và cỡ chữ" } else { "sẵn" }))); noi(Tin::Tong(q.san)) } else { tim_thay(q.san + loi.len(), format!("{} đã đúng sẵn, {} chưa sửa được", q.san, loi.len())) } chep_ra(d.goc(), ra.filter(|_| !tai_cho))?; }
    else {
        tim_thay(d.tong() + q.san + loi.len(), format!("{} cần sửa, {} đã đúng sẵn", d.tong() + pdf + loi.len(), q.san - pdf));
        let (kho, l, ole_hong) = ve_het(f, &d, theo)?; loi.extend(l);
        let ra = if tai_cho { f.with_file_name(format!("~mtn{}.tmp", std::process::id())) } else { ra.map_or_else(|| f.with_file_name(format!("{}_MathType.docx", f.file_stem().unwrap().to_string_lossy())), |x| x.into()) };
        let _don = Don(tai_cho.then(|| ra.clone()));
        if taicho::trung(&ra, f) { return Err("không ghi đè file gốc".into()); }
        xem("ve"); d.ghi(|m| kho.lay(m), &ra)?; xem("ghi");
        // kiem lai chinh file vua ghi: khai bao font lan font that cua tung ky tu
        let s = docx::TaiLieu::doc(&ra, theo)?.dem; tran = s.tran.clone(); chu = s.chu; let lech = (s.mt + s.cu).saturating_sub(ole_hong);          // cong thuc hong da co ten trong loi
        let la: Vec<char> = can.iter().filter_map(|m| kho.lay(m)).flat_map(|a| font::sua(&a.mtef).1).collect();
        if !la.is_empty() { noi(Tin::Xem(format!("Có {} ký tự font Euclid không có nên giữ font cũ: {}", la.len(), la.iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<String>()))) }
        if lech > 0 { can_xem(Can::CongThuc, format!("Còn {lech} công thức chưa đổi được font."), &[], "", None) }
        if tai_cho { let sl = taicho::thay(f, &ra, d.goc())?; noi(Tin::SaoLuu(sl.display().to_string())); }
        sua_xong((s.san + pdf).saturating_sub(q.san), t); bao_pdf(pdf);
        noi(if tai_cho { Tin::Dong(ban_cu()) } else { Tin::Ra(ra.display().to_string()) });
        con_lech = lech > 0;
    }
    ky_tu(chu); let bang = bao_bang(q);
    if !loi.is_empty() { can_xem(Can::CongThuc, format!("Còn {} công thức chưa sửa được, vẫn giữ nguyên như cũ:", loi.len()), &loinoi::gom(&loi), "- ", Some("... và một số công thức nữa")) }
    if !tran.is_empty() { bao_tran(&tran, Some("... và một số chỗ nữa")) }
    Ok(loi.is_empty() && !con_lech && tran.is_empty() && bang)
}

fn lay_tuy_chon(a: &mut Vec<String>, k: &str) -> Result<Option<String>, String> {
    let Some(i) = a.iter().position(|x| x == k) else { return Ok(None) };
    a.remove(i);
    let Some(v) = (i < a.len()).then(|| a.remove(i)) else { return Err(format!("thiếu giá trị sau {k}")); };
    if v.starts_with("--") { return Err(format!("thiếu giá trị sau {k} (gặp {v})")); }
    Ok(Some(v))
}
fn in_giup() {
    println!("TDE TOOLS\n  mt-nhanh                          mở cửa sổ\n  mt-nhanh --sua file.docx          sửa thẳng vào file, có sao lưu\n  mt-nhanh --sua --theo file.docx   công thức theo màu và cỡ chữ của Word\n  mt-nhanh --sua --format sach file.docx     xếp cả file theo format Soạn sách\n  mt-nhanh --sua --format tam-duc file.docx  theo Form Tâm Đức\n  mt-nhanh --sua --format de-on file.docx    theo format Đề ôn (đổi qua lại giữa ba loại được)\n  mt-nhanh --sua --chi-nguon --nguon \"GK2 25-26 THPT Duy Tân\" file.docx  ghi nguồn vào đầu mỗi câu (auto: theo tên file; --thay-nguon: thay nguồn cũ; --doi-nguon \"nguồn cũ\": chỉ đổi đúng nguồn đó; tên trống: xoá)\n  mt-nhanh --moi file.docx          ghi thành file_MathType.docx\n  mt-nhanh file.docx --ra moi.docx  ghi thành file khác\n  mt-nhanh --kiem file.docx         chỉ kiểm, không sửa: còn công thức nào chưa đúng chuẩn không\n  mt-nhanh --xem-truoc file.docx    xem trước nhanh, không ghi file (0 sạch, 1 có cảnh báo, 2 lỗi mở file)\n  mt-nhanh --xem-truoc --format sach file.docx  xem trước đầy đủ theo format (có gọi MathType)\n  mt-nhanh --hoan-tac file.docx     khôi phục bản sao lưu gần nhất (--ban file để chọn bản khác)\n  mt-nhanh --chan-doan [file.txt]   xuất thông tin chẩn đoán lỗi (không ghi file thì in ra màn hình; có file thì ghi đè)\n  mt-nhanh --doctor                 kiểm tra vì sao không gõ được tiếng Việt trong MathType (lưu doctor.txt)\nThêm vào lệnh nào cũng được:\n  --pdf    xuất luôn PDF cạnh file Word (Word chạy ngầm, bản PDF cũ cùng tên được đổi tên thành ... (cũ).pdf)\n  --json   in kết quả thành một đối tượng JSON cho chương trình khác đọc\nMã thoát: 0 xong, 1 xong nhưng có chỗ cần xem lại, 2 không làm được. Xem số bản: mt-nhanh --ban");
}
/// Cac lenh he thong chay thang, khong mo file Word
fn lenh_he_thong(a: &[String]) -> Option<i32> {
    let im = a.iter().any(|x| x == "--im");
    match a[0].as_str() {
        "--go-viet" => Some(goviet::chay()),
        "--thu-mt" => Some(!mt::May::thu() as i32),
        "--ket-qua" => { cuaso::ket_qua(a.get(1).and_then(|x| x.parse().ok()).unwrap_or(0)); Some(0) }
        "--doctor" => Some(doctor::chay()),
        "--ban" | "--version" => { println!("{}", caidat::BAN); Some(0) }
        "--cai" => Some(caidat::cai(im, !a.iter().any(|x| x == "--khong-viet"))),
        "--cap-nhat" => Some(caidat::cap_nhat()),
        "--cai-font" => { if let Err(e) = viet::cai() { println!("LỖI: {e}"); Some(2) } else { println!("Đã cài font tiếng Việt"); Some(0) } }
        "--go-font" => { viet::go(); println!("Đã gỡ font tiếng Việt"); Some(0) }
        "--go-cai" => Some(caidat::go(im)),
        _ => None,
    }
}
/// Tách đối số --hoan-tac: file cần hoàn tác và tuỳ chọn --ban <file>
fn tham_so_hoan_tac(a: &[String]) -> Result<(PathBuf, Option<PathBuf>), String> {
    let (mut f, mut ban) = (None, None); let mut i = 0;
    while i < a.len() {
        let x = &a[i];
        if x == "--ban" {
            if ban.is_some() { return Err("--ban chỉ dùng một lần".into()); }
            let Some(v) = a.get(i + 1) else { return Err("thiếu đường dẫn bản sao lưu sau --ban".into()); };
            ban = Some(PathBuf::from(v)); i += 2; continue;
        }
        if x.starts_with("--") { return Err(format!("không dùng chung {x} với --hoan-tac")); }
        if f.is_some() { return Err("--hoan-tac chỉ làm một file mỗi lần".into()); }
        f = Some(PathBuf::from(x)); i += 1;
    }
    Ok((f.ok_or("thiếu tên file .docx cần hoàn tác")?, ban))
}
fn hoan_tac_cli(a: &[String]) -> i32 {
    match tham_so_hoan_tac(a) {
        Err(e) => { println!("LỖI: {e}"); 2 }
        Ok((f, ban)) => {
            let ten = f.file_name().unwrap_or_default().to_string_lossy().to_string();
            match an_toan(|| taicho::hoan_tac(&f, ban.as_deref())) {
                Ok(ban) => { nhatky::ghi(&format!("hoàn tác {ten}: xong (bản {})", ban.file_name().unwrap_or_default().to_string_lossy())); println!("Đã hoàn tác {} từ bản sao lưu {}.", f.display(), ban.file_name().unwrap_or_default().to_string_lossy()); 0 }
                Err(e) => { nhatky::ghi(&format!("hoàn tác {ten}: lỗi {}", e.ma.ten())); println!("LỖI: {}", loinoi::ca_file_hoan_tac(&e)); 2 }
            }
        }
    }
}
/// Đối số --chan-doan: không có là in ra màn hình, có là đường dẫn file cần ghi
fn dich_chan_doan(a: &[String]) -> Result<Option<PathBuf>, String> {
    if a.len() > 1 { return Err("--chan-doan chỉ nhận tối đa một đường dẫn file".into()); }
    match a.first() {
        None => Ok(None),
        Some(x) if x.starts_with("--") => Err(format!("không dùng chung {x} với --chan-doan")),
        Some(x) => Ok(Some(PathBuf::from(x))),
    }
}
fn chan_doan_cli(a: &[String]) -> i32 {
    let dich = match dich_chan_doan(a) { Ok(x) => x, Err(e) => { println!("LỖI: {e}"); return 2; } };
    let r = crate::an_toan(|| -> Result<String, Loi> {
        let env = chandoan::Env::that("không mở cửa sổ (chạy dòng lệnh)".into(), vi_tri_sap());
        Ok(chandoan::noi_dung(&env, &nhatky::doc_cuoi(150), None))
    });
    let nd = match r { Ok(x) => x, Err(e) => { println!("LỖI: {}", loinoi::ca_file(&e)); return 2; } };
    match dich {
        None => { println!("{nd}"); 0 }
        Some(p) => match chandoan::ghi_ra(&p, &nd) { Ok(()) => { println!("Đã xuất file chẩn đoán: {}", p.display()); 0 } Err(e) => { println!("LỖI: {e}"); 2 } }
    }
}
/// Cac lenh cua tac gia va lenh phu tro
fn lenh_tac_gia(a: &[String]) -> Option<i32> {
    match a[0].as_str() {
        "--hoan-tac" => Some(hoan_tac_cli(&a[1..])),
        "--chan-doan" => Some(chan_doan_cli(&a[1..])),
        "--word" => Some(cuaso::tu_word(a.get(1).map(PathBuf::from).unwrap_or_default(), a.iter().any(|x| x == "--theo"), lay_mau(&mut a.to_vec()).ok().flatten(), a.iter().any(|x| x == "--nguon"), a.iter().any(|x| x == "--sau"))),
        "--hoi-nguon" => Some(cuaso::hoi_nguon(Path::new(a.get(1).map_or("", |x| x)))),
        "--tao-nut" => {
            let Some(ra) = a.get(1) else { println!("LỖI: thiếu chỗ ghi file nút: --tao-nut nut.dotm"); return Some(2); };
            if let Err(e) = nut::tao(Path::new(ra), &a.get(2).map(PathBuf::from).unwrap_or(std::env::current_exe().unwrap())) { println!("LỖI: {e}"); return Some(2); }
            Some(0)
        }
        // hai lenh cua tac gia: --tao-khoa <file khoa rieng>; <bo cai>.exe --ky <file khoa rieng> (tu ky chinh no)
        "--tao-khoa" | "--ky" => {
            let r = match a.get(1).map(Path::new) { None => Err("thiếu đường dẫn file khoá riêng".into()), Some(f) if a[0] == "--ky" => std::env::current_exe().map_err(|e| e.to_string().into()).and_then(|e| chuky::ky_file(f, &e, caidat::BAN, &chuky::khoa())).map(|r| format!("Đã ký bản {}: {}\nĐính kèm cả hai file vào bản phát hành trên GitHub.", caidat::BAN, r.display())), Some(f) => chuky::tao_khoa(f).map(|c| format!("Khoá riêng: {}\nThêm dòng sau vào khuon/khoa-cong.txt rồi build:\n{c}", f.display())) };
            match r { Ok(s) => { println!("{s}"); Some(0) } Err(e) => { println!("LỖI: {}", loinoi::ca_file(&e)); Some(2) } }
        }
        "--dot" if a.len() > 2 => Some(dot_con(Path::new(&a[1]), Path::new(a.last().unwrap()), a.iter().any(|x| x == "--theo"))),
        "--soat" => { if let Some(f) = a.get(1) { if let Err(e) = soat(Path::new(f)) { println!("{e}") } } Some(0) }
        _ => None,
    }
}
struct ThamSo { form: Option<form::Mau>, giup: bool, sua: bool, theo: bool, json: bool, kiem: bool, pdf: bool, chi: bool, xem_truoc: bool, ng: Option<(String, nguon::Che)>, ra: Option<PathBuf>, ds: Vec<PathBuf> }
struct TuyChon { doi: Option<String>, nguon: Option<String>, ra: Option<PathBuf> }
/// Doc cac tuy chon co gia tri truoc khi go co: de bat thieu gia tri nhu "--ra --pdf"
fn doc_tuy_chon(a: &mut Vec<String>, sai: &mut Option<String>) -> TuyChon {
    let mut doc = |k: &str| match lay_tuy_chon(a, k) { Ok(x) => x, Err(e) => { if sai.is_none() { *sai = Some(e); } None } };
    TuyChon { doi: doc("--doi-nguon"), nguon: doc("--nguon"), ra: doc("--ra").map(PathBuf::from) }
}
fn gom_tham_so(a: &[String], sai: &mut Option<String>) -> Vec<PathBuf> {
    if sai.is_none() { if let Some(x) = a.iter().find(|x| x.starts_with("--")) { *sai = Some(format!("không có lệnh {x}. Gõ mt-nhanh --giup để xem các lệnh")); } }
    let mut ds = vec![];
    for x in a.iter().filter(|x| !x.starts_with("--")) { let n = ds.len(); gom(Path::new(x), &mut ds); if ds.len() == n && sai.is_none() { *sai = Some(format!("không thấy file .docx nào ở {x}")) } }
    ds
}
fn kiem_tuy_chon(t: &ThamSo, moi: bool) -> Option<String> {
    if t.ds.len() > 1 && t.ra.is_some() { return Some("--ra chỉ dùng cho một file".into()); }
    if t.sua && t.ra.is_some() { return Some("--ra ghi ra file mới, --sua sửa thẳng vào file gốc: chỉ dùng một trong hai".into()); }
    if t.xem_truoc && (t.sua || moi || t.kiem || t.pdf || t.ra.is_some()) { return Some("--xem-truoc chỉ xem trước, không ghi file: không dùng chung với --sua, --moi, --kiem, --pdf hoặc --ra".into()); }
    if t.xem_truoc && t.form.is_some() && t.theo { return Some("--xem-truoc --format không dùng --theo: xem trước theo format luôn dùng cỡ chữ của form".into()); }
    if t.xem_truoc && t.chi { return Some("--xem-truoc không dùng --chi-nguon; dùng --nguon hoặc --doi-nguon để xem trước nguồn".into()); }
    if t.json && !t.giup && t.ds.is_empty() { return Some("chưa ghi tên file .docx".into()); }
    None
}
fn tham_so(a: &mut Vec<String>) -> Result<ThamSo, String> {
    let (form, mut sai_mau) = match lay_mau(a) { Ok(m) => (m, None), Err(e) => (None, Some(e)) };
    let tc = doc_tuy_chon(a, &mut sai_mau);
    let mut co = |k: &str| a.iter().position(|x| x == k).map(|i| a.remove(i)).is_some();
    let giup = co("--giup"); let sua = co("--sua"); let moi = co("--moi"); let theo = co("--theo"); let json = co("--json"); let kiem = co("--kiem"); let pdf = co("--pdf"); let xem_truoc = co("--xem-truoc");
    if json { ketqua::dat_json() }
    let chi = co("--chi-nguon"); let thay = co("--thay-nguon");
    let mut kieu = if thay { nguon::Che::Het } else { nguon::Che::Moi };
    if let Some(x) = &tc.doi { kieu = if x.as_str() == "*" { nguon::Che::Co } else { nguon::Che::Cu(nguon::khoa(x)) }; }
    let t = ThamSo { form, giup, sua, theo, json, kiem, pdf, chi, xem_truoc, ng: tc.nguon.map(|t| (t, kieu)), ra: tc.ra, ds: vec![] };
    let t = ThamSo { ds: gom_tham_so(a, &mut sai_mau), ..t };
    if let Some(s) = sai_mau.or_else(|| kiem_tuy_chon(&t, moi)) { return Err(s); }
    Ok(t)
}
type KqFile = (PathBuf, ketqua::KetQua, i32, Option<Ma>);
fn hong(f: &Path, e: Loi) -> (i32, Option<Ma>) { nhatky::ghi(&format!("{}: {e}", f.file_name().unwrap_or_default().to_string_lossy())); noi(Tin::Loi(loinoi::ca_file(&e))); (2, Some(e.ma)) }
fn lam_mot_file(f: &Path, t: &ThamSo) -> KqFile {
    if !t.sua && !t.json { println!("{}", f.display()) }
    let (m, l) = match an_toan(|| if t.kiem { lam_kiem(f) } else if let Some(m) = t.form { lam_form(f, t.ra.as_deref(), t.sua, m, &t.ng) } else if t.chi || (t.ng.is_some() && !t.sua) { lam_nguon(f, t.ra.as_deref(), t.sua, &t.ng, false) } else if t.ng.is_some() { let a = lam_nguon(f, None, true, &t.ng, true)?; Ok(lam(f, None, true, t.theo)? && a) } else { lam(f, t.ra.as_deref(), t.sua, t.theo) }) { Ok(x) => (!x as i32, None), Err(e) => hong(f, e) };
    (f.to_path_buf(), ketqua::lay(), m, l)
}
fn xuat_pdf(kq: &mut [KqFile]) {
    let ds: Vec<usize> = (0..kq.len()).filter(|&i| kq[i].2 < 2).collect(); let v: Vec<_> = ds.iter().map(|&i| { let f = kq[i].1.ra().map_or(kq[i].0.clone(), PathBuf::from); let p = f.with_extension("pdf"); (f, p) }).collect();
    for ((&i, (f, p)), r) in ds.iter().zip(&v).zip(if v.is_empty() { vec![] } else { word::xuat(&v) }) { match r { Ok(n) => noi(Tin::Pdf(n, p.display().to_string())), Err(e) => (kq[i].2, kq[i].3) = hong(f, e) } kq[i].1.0.extend(ketqua::lay().0) }
}
fn lam_xem_truoc(t: &ThamSo) -> i32 {
    ketqua::dat_json();
    let ds: Vec<xemtruoc::Kq> = t.ds.iter().map(|f| xemtruoc::xem_an_toan(f, t.theo, t.form, &t.ng)).collect();
    let ma = ds.iter().map(|x| x.ma).max().unwrap_or(0);
    if t.json { if ds.len() == 1 { println!("{}", ds[0].json()); } else { println!("{}", serde_json::Value::Array(ds.iter().map(xemtruoc::Kq::json).collect())); } }
    else { for x in &ds { print!("{}", xemtruoc::chu_json(&x.json())); } }
    ma
}
fn chay(mut a: Vec<String>) -> i32 {
    if a.is_empty() && std::env::current_exe().ok().and_then(|p| p.file_name().map(|x| { let x = x.to_string_lossy().to_lowercase(); x.starts_with("tde-tools-setup") || x.starts_with("mt-nhanh-setup") })) == Some(true) { return caidat::cai(false, true); }
    // khong co lenh nao: mo cua so (keo file vao bieu tuong cung vay)
    let lenh = caidat::la_lenh();
    if a.is_empty() && lenh { caidat::mo_cua_so(); return 0; }
    if !lenh && !a.iter().any(|x| x.starts_with("--")) { cuaso::mo(a.into_iter().map(PathBuf::from).collect()); return 0; }
    unsafe { use windows_sys::Win32::System::Console::*; if GetStdHandle(STD_OUTPUT_HANDLE).is_null() { AttachConsole(ATTACH_PARENT_PROCESS); } SetConsoleOutputCP(65001); }
    if let Some(ma) = lenh_he_thong(&a).or_else(|| lenh_tac_gia(&a)) { return ma; }
    let co_json = a.iter().any(|x| x == "--json");
    let t = match tham_so(&mut a) { Ok(t) => t, Err(s) => { if co_json { println!("{}", serde_json::json!({ "ban": caidat::BAN, "ma": 2, "loi": s, "file": [] })) } else { println!("LỖI: {s}") } return 2; } };
    if t.ds.is_empty() { in_giup(); return if t.giup { 0 } else { 2 }; }
    let cache = std::fs::metadata(mt::duong_kho().join(mt::TEN_KHO)).map_or(0, |m| m.len());
    nhatky::su_kien("info", "main", "me", &format!("bắt đầu {} file v{}, MathType {}, cache {} byte", t.ds.len(), caidat::BAN, mt::thu_muc().display(), cache));
    if t.xem_truoc { return lam_xem_truoc(&t); }
    // hong mot file thi van lam cac file con lai
    let mut kq: Vec<KqFile> = t.ds.iter().map(|f| lam_mot_file(f, &t)).collect();
    if t.pdf { xuat_pdf(&mut kq); }
    let ma = kq.iter().map(|x| x.2).max().unwrap_or(0);
    if t.json { let v: Vec<_> = kq.iter().map(|(f, k, m, l)| { let mut o = k.json(&f.display().to_string(), *m); if let Some(l) = l { o["ma_loi"] = l.ten().into() } o }).collect(); println!("{}", serde_json::json!({ "ban": caidat::BAN, "ma": ma, "file": v })) }
    ma
}
/// Khong don cache cu trong cac tien trinh con ngan hoac lenh chi doc (dot, xem truoc, go viet, chan doan...): chi GUI va lenh sua moi don
fn can_don_cache(a: &[String]) -> bool {
    let nhanh = ["--dot", "--xem-truoc", "--go-viet", "--ban", "--version", "--chan-doan", "--doctor", "--hoan-tac", "--tao-khoa", "--ky", "--thu-mt", "--ket-qua", "--giup"];
    !a.iter().any(|x| nhanh.contains(&x.as_str()))
}
fn main() {
    // chi ghi cho sap: loi nhan di kem co the chua chu cua de
    std::panic::set_hook(Box::new(|i| if let Some(l) = i.location() { let cho = format!("{}:{}", l.file(), l.line()); nhatky::ghi(&format!("sập ở {cho}")); *giu(&SAP) = cho }));
    let a: Vec<String> = std::env::args_os().skip(1).map(|x| x.to_string_lossy().into_owned()).collect();
    if can_don_cache(&a) { mt::Kho::don_cu(); }
    std::process::exit(chay(a));
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::io::Write;
    #[test] fn chon_format() {
        let lam = |t: &str| { let mut a: Vec<String> = t.split(' ').map(String::from).collect(); let m = lay_mau(&mut a); (m, a.join(" ")) }; use form::Mau::*;
        assert_eq!(lam("--sua --format de-on a.docx"), (Ok(Some(DeOn)), "--sua a.docx".into())); assert_eq!(lam("a.docx --format Tam-Duc"), (Ok(Some(TamDuc)), "a.docx".into())); assert_eq!(lam("--format a.docx"), (Ok(Some(Sach)), "a.docx".into())); assert_eq!(lam("a.docx --format"), (Ok(Some(Sach)), "a.docx".into())); assert_eq!(lam("--format --sua a.docx"), (Ok(Some(Sach)), "--sua a.docx".into()));
        assert_eq!(lam("--sua a.docx"), (Ok(None), "--sua a.docx".into())); assert!(lam("--format sachh a.docx").0.unwrap_err().contains("tam-duc"), "gõ sai tên thì không được lẳng lặng dùng loại khác");
    }
    #[test] fn tham_so_hoan_tac_va_chan_doan() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(tham_so_hoan_tac(&s(&["a.docx"])), Ok((PathBuf::from("a.docx"), None)));
        assert_eq!(tham_so_hoan_tac(&s(&["a.docx", "--ban", "b (2026-01-01 00h00m00).docx"])), Ok((PathBuf::from("a.docx"), Some(PathBuf::from("b (2026-01-01 00h00m00).docx")))));
        assert!(tham_so_hoan_tac(&s(&["a.docx", "--sua"])).unwrap_err().contains("không dùng chung"));
        assert!(tham_so_hoan_tac(&s(&["a.docx", "--ban"])).unwrap_err().contains("thiếu đường dẫn"));
        assert!(tham_so_hoan_tac(&s(&["a.docx", "b.docx"])).unwrap_err().contains("một file"));
        assert!(tham_so_hoan_tac(&s(&[])).unwrap_err().contains("thiếu tên file"));
        assert_eq!(dich_chan_doan(&s(&[])), Ok(None));
        assert_eq!(dich_chan_doan(&s(&["chan-doan.txt"])), Ok(Some(PathBuf::from("chan-doan.txt"))));
        assert!(dich_chan_doan(&s(&["a", "b"])).is_err()); assert!(dich_chan_doan(&s(&["--json"])).is_err());
    }
    #[test] fn khong_don_cache_o_tien_trinh_con() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(can_don_cache(&s(&[])) && can_don_cache(&s(&["--sua", "a.docx"])) && can_don_cache(&s(&["--word", "a.docx"])));
        assert!(!can_don_cache(&s(&["--dot", "a.txt", "b.docx"])) && !can_don_cache(&s(&["--xem-truoc", "a.docx"])) && !can_don_cache(&s(&["--go-viet"])) && !can_don_cache(&s(&["--ban"])) && !can_don_cache(&s(&["--chan-doan"])));
    }
    #[test] fn thieu_gia_tri_tuy_chon() {
        let ds: [(&[&str], &str); 5] = [(&["--sua", "a.docx", "--nguon"], "--nguon"), (&["--sua", "--nguon", "--ra", "x", "a.docx"], "--nguon"), (&["--sua", "--doi-nguon", "--nguon", "A", "a.docx"], "--doi-nguon"), (&["--sua", "a.docx", "--ra"], "--ra"), (&["--sua", "--ra", "--pdf", "a.docx"], "--ra")];
        for (args, ten) in ds {
            let mut a: Vec<String> = args.iter().map(|x| x.to_string()).collect();
            let e = match tham_so(&mut a) { Err(e) => e, Ok(_) => panic!("{args:?}: phải báo lỗi") };
            assert!(e.contains("thiếu giá trị sau") && e.contains(ten), "{args:?}: {e}");
        }
        let mut a: Vec<String> = ["--sua", "--nguon", "", "a.docx"].iter().map(|x| x.to_string()).collect();
        assert_eq!(tham_so(&mut a).unwrap().ng.unwrap().0, "");
    }
    #[test] fn moc_tien_do_cong_don() {
        assert_eq!(moc_tien_do(5000, 5000, 3000), (0, 3000, 5000));
        assert_eq!(moc_tien_do(5000, 2000, 3000), (3000, 5000, 5000));
        assert_eq!(moc_tien_do(100, 20, 3000), (80, 100, 100));
        assert_eq!(moc_tien_do(0, 0, 3000), (0, 0, 0));
    }
    #[test] fn tham_so_xem_truoc() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let mut a = s(&["--xem-truoc", "--json", "--format", "de-on", "a.docx"]); let t = tham_so(&mut a).unwrap();
        assert!(t.xem_truoc && t.json && !t.theo && t.form == Some(form::Mau::DeOn) && !t.sua && t.ds == [PathBuf::from("a.docx")]);
        let mut a = s(&["--xem-truoc", "--theo", "a.docx"]); assert!(tham_so(&mut a).unwrap().theo);
        for x in ["--xem-truoc --sua a.docx", "--xem-truoc --ra b.docx a.docx", "--xem-truoc --pdf a.docx", "--xem-truoc --kiem a.docx", "--xem-truoc --moi a.docx"] {
            let mut a = s(&x.split(' ').collect::<Vec<_>>()); let e = match tham_so(&mut a) { Err(e) => e, Ok(_) => panic!("{x}: phải báo lỗi") }; assert!(e.contains("không dùng chung"), "{x}: {e}");
        }
        for (x, dau) in [("--xem-truoc --format de-on --theo a.docx", "không dùng --theo"), ("--xem-truoc --chi-nguon --nguon X a.docx", "không dùng --chi-nguon")] {
            let mut a = s(&x.split(' ').collect::<Vec<_>>()); let e = match tham_so(&mut a) { Err(e) => e, Ok(_) => panic!("{x}: phải báo lỗi") }; assert!(e.contains(dau), "{x}: {e}");
        }
        let mut a = s(&["--xem-truoc", "--nguon", "GK2 25-26 A", "--doi-nguon", "cu", "a.docx"]); let t = tham_so(&mut a).unwrap(); assert!(t.xem_truoc && t.ng.is_some());
    }
    #[test] fn khoa_sau_khi_sap() { static K: std::sync::Mutex<u8> = std::sync::Mutex::new(5); let _ = std::thread::spawn(|| { let _g = K.lock(); panic!("co y") }).join(); assert_eq!(*giu(&K), 5); }
    #[test] fn gom_bo_file_tu_tao() {
        let g = std::env::temp_dir().join(format!("mtn_gom_{}", std::process::id())); let _ = std::fs::remove_dir_all(&g); std::fs::create_dir_all(&g).unwrap();
        for t in ["a.docx", "a_Format.docx", "A_nguon.docx", "a_MathType.docx", "De_Nguon.docx", "~$a.docx", "b.doc"] { std::fs::write(g.join(t), b"x").unwrap() }
        // thu muc con duoc duyet that; thu muc sao luu thi khong
        let con = g.join("zcon"); std::fs::create_dir_all(&con).unwrap(); std::fs::write(con.join("c.docx"), b"x").unwrap();
        let bk = g.join(taicho::THU_MUC); std::fs::create_dir_all(&bk).unwrap(); std::fs::write(bk.join("d.docx"), b"x").unwrap();
        let mut o = vec![]; gom(&g, &mut o); let ten = |o: &[PathBuf]| o.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(ten(&o), ["De_Nguon.docx", "a.docx", "c.docx"]);          // khong co file goc "De.docx" thi day la file cua nguoi dung
        let mut o = vec![]; gom(&g.join("a_Format.docx"), &mut o); assert_eq!(ten(&o), ["a_Format.docx"]);          // chi ro mot file thi van lam
        std::fs::remove_dir_all(&g).unwrap();
    }
    /// File .docx nho nhat voi mot doan chu
    fn docx_nho(ten: &str, chu: &str) -> PathBuf {
        let g = std::env::temp_dir().join(format!("mtn_{ten}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&g); std::fs::create_dir_all(&g).unwrap(); let f = g.join("Đề 1.docx"); let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(format!("<w:document><w:body><w:p><w:r><w:t>{chu}</w:t></w:r></w:p></w:body></w:document>").as_bytes()).unwrap(); std::fs::write(&f, z.finish().unwrap().into_inner()).unwrap(); f
    }
    /// Nguoi goi da chi ro cho ghi thi luc nao cung phai co file o do, thay ca ban cu cung ten
    #[test] fn ra_luon_co_file() {
        let f = docx_nho("ra", "Chỉ có chữ"); let ra = f.with_file_name("moi.docx"); std::fs::write(&ra, b"ban cu").unwrap(); let goc = std::fs::read(&f).unwrap();
        assert_eq!(lam(&f, Some(&ra), false, false), Ok(true)); assert_eq!(std::fs::read(&ra).unwrap(), goc);
        assert!(lam(&f, Some(&f), false, false).is_err()); assert_eq!(std::fs::read(&f).unwrap(), goc);
        assert_eq!(lam(&f, None, false, false), Ok(true)); assert!(!f.with_file_name("Đề 1_MathType.docx").exists());          // khong chi ro thi khoi tao ban thua
        std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test] fn kiem_khong_sua_gi() {
        for (chu, sach) in [("Chỉ có chữ", true), ("Tính $x^2$ rồi", false), (r"Tính $\khongco{x}$ rồi", false)] {
            let f = docx_nho("kiem", chu); let b = std::fs::read(&f).unwrap(); ketqua::lay(); assert_eq!(lam_kiem(&f), Ok(sach), "{chu}");
            assert_eq!(std::fs::read(&f).unwrap(), b); assert_eq!(std::fs::read_dir(f.parent().unwrap()).unwrap().count(), 1); std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
        }
    }
    #[test] fn cho_ghi_dang_mo() {
        use std::os::windows::fs::OpenOptionsExt; let f = docx_nho("mo", "Chỉ có chữ"); let ra = f.with_file_name("moi.docx"); std::fs::write(&ra, b"cu").unwrap(); { let _h = std::fs::OpenOptions::new().read(true).share_mode(1).open(&ra).unwrap(); assert_eq!(lam(&f, Some(&ra), false, false).unwrap_err().ma, Ma::RaDangMo); }
        assert_eq!(std::fs::read(&ra).unwrap(), b"cu"); std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    /// --ra luon phai co file ket qua, ke ca khi chi ghi nguon ma khong co gi doi
    #[test] fn nguon_ra_luon_co_file() {
        let f = docx_nho("nguonra", "Câu 1: (GK2 25-26 A) Cho x"); let ra = f.with_file_name("out.docx"); let goc = std::fs::read(&f).unwrap();
        let ng = Some(("N".to_string(), nguon::Che::Moi));
        assert_eq!(lam_nguon(&f, Some(&ra), false, &ng, false), Ok(true)); assert_eq!(std::fs::read(&ra).unwrap(), goc);
        assert!(lam_nguon(&f, Some(&f), false, &ng, false).is_err());
        let ra2 = f.with_file_name("out2.docx"); assert_eq!(lam_nguon(&f, None, false, &ng, false), Ok(true)); assert!(!ra2.exists());
        std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
    }
    #[test] fn nguon_khi_khong_co_cau() {
        let f = std::env::temp_dir().join(format!("mtn_nguon_{}.docx", std::process::id())); let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); z.start_file("word/document.xml", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all("<w:document><w:body><w:p><w:r><w:t>Bảng $x^2$</w:t></w:r></w:p></w:body></w:document>".as_bytes()).unwrap(); let b = z.finish().unwrap().into_inner(); std::fs::write(&f, &b).unwrap();
        for che in [nguon::Che::Moi, nguon::Che::Cu("a".into())] { let ng = Some(("N".to_string(), che)); assert_eq!(lam_nguon(&f, None, true, &ng, true), Ok(false)); assert!(lam_nguon(&f, None, true, &ng, false).is_err()); }
        assert_eq!(std::fs::read(&f).unwrap(), b); std::fs::remove_file(&f).unwrap();
    }
}
