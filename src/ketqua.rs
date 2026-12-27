//! Tien trinh lam file noi voi cua so bang tung dong co ma (TDE_MA=1). Cau chu chi de nguoi doc: sua cau chu khong lam cua so hieu sai ket qua.
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, LazyLock, Mutex};

/// Cua so dat bien nay khi goi; go lenh tay thi in chu thuong. Tien trinh con cua tien trinh con cung thua huong
pub const BIEN: &str = "TDE_MA";
static MA: LazyLock<bool> = LazyLock::new(|| std::env::var_os(BIEN).is_some());
/// --json: luc lam khong in gi, xong het moi in mot doi tuong
static JSON: AtomicBool = AtomicBool::new(false);
/// Moi dieu da noi ve file dang lam
static NGHE: Mutex<Vec<Tin>> = Mutex::new(vec![]);
pub fn dat_json() { JSON.store(true, SeqCst) }
pub fn la_json() -> bool { JSON.load(SeqCst) }
/// Lay het nhung dieu da noi tu lan lay truoc
pub fn lay() -> KetQua { KetQua(std::mem::take(&mut crate::giu(&NGHE))) }
const DAU: char = '\u{1}';

/// Viec da lam voi nguon de
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Viec { Ghi, Doi, Xoa, Giu }
/// Vi sao file xong ma van can nguoi dung xem. Xep theo thu tu bao truoc
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Can { CongThuc, Nguon, Form, Tran }
#[derive(Clone, PartialEq, Debug)]
pub enum Tin { /// dang lam gi, chi hien tam
    Tien(String), /// tien do cong thuc trong file (xong/tong), chi hien tam
    TienDo { xong: usize, tong: usize }, /// cau ket, hien o cot trang thai
    Chinh(String), KhongGi(String), Dong(String), /// cho nguoi dung phai xem lai
    Xem(String), Loi(String), SaoLuu(String), Nguon(Viec, String), /// "4 câu: 1 TN, ..."
    Form(String), Can(Can), /// duong dan file Word moi; so trang va duong dan ban PDF
    Ra(String), Pdf(usize, String), /// so cong thuc trong file, so vua sua, so ky tu
    Tong(usize), Sua(usize), KyTu(usize) }

const VIEC: [(&str, Viec); 4] = [("ghi", Viec::Ghi), ("doi", Viec::Doi), ("xoa", Viec::Xoa), ("giu", Viec::Giu)];
const CAN: [(&str, Can); 4] = [("congthuc", Can::CongThuc), ("nguon", Can::Nguon), ("form", Can::Form), ("tran", Can::Tran)];
impl Tin {
    /// Mot dong co ma
    fn viet(&self) -> String {
        let (k, s) = match self {
            Tin::Tien(s) => ("tien", s.clone()), Tin::TienDo { xong, tong } => ("tiendo", format!("{xong} {tong}")), Tin::Chinh(s) => ("chinh", s.clone()), Tin::KhongGi(s) => ("khonggi", s.clone()), Tin::Dong(s) => ("dong", s.clone()), Tin::Xem(s) => ("xem", s.clone()), Tin::Loi(s) => ("loi", s.clone()), Tin::SaoLuu(s) => ("saoluu", s.clone()), Tin::Form(s) => ("cau", s.clone()), Tin::Ra(s) => ("ra", s.clone()), Tin::Pdf(n, s) => ("pdf", format!("{n} {s}")),
            Tin::Nguon(v, s) => (VIEC.iter().find(|x| x.1 == *v).unwrap().0, s.clone()), Tin::Can(c) => ("can", CAN.iter().find(|x| x.1 == *c).unwrap().0.into()),
            Tin::Tong(n) => ("tong", n.to_string()), Tin::Sua(n) => ("sua", n.to_string()), Tin::KyTu(n) => ("kytu", n.to_string()) };
        format!("{DAU}{k} {}", s.replace(['\r', '\n'], " "))
    }
    /// Dong khong co ma (chuong trinh khac in chen vao) la dong thuong
    pub fn doc(d: &str) -> Tin {
        let thuong = || Tin::Dong(d.trim().trim_start_matches(DAU).into()); let Some((k, s)) = d.trim_end_matches(['\r', '\n']).strip_prefix(DAU).and_then(|x| x.split_once(' ')) else { return thuong() }; let (t, so) = (s.to_string(), |f: fn(usize) -> Tin| s.parse().map_or_else(|_| thuong(), f));
        match k {
            "tien" => Tin::Tien(t), "chinh" => Tin::Chinh(t), "khonggi" => Tin::KhongGi(t), "dong" => Tin::Dong(t), "xem" => Tin::Xem(t), "loi" => Tin::Loi(t), "saoluu" => Tin::SaoLuu(t), "cau" => Tin::Form(t), "ra" => Tin::Ra(t), "tiendo" => s.split_once(' ').and_then(|(a, b)| Some(Tin::TienDo { xong: a.parse().ok()?, tong: b.parse().ok()? })).unwrap_or_else(thuong), "pdf" => s.split_once(' ').and_then(|(n, p)| Some(Tin::Pdf(n.parse().ok()?, p.into()))).unwrap_or_else(thuong),
            "tong" => so(Tin::Tong), "sua" => so(Tin::Sua), "kytu" => so(Tin::KyTu), "can" => CAN.iter().find(|x| x.0 == s).map_or_else(thuong, |x| Tin::Can(x.1)), _ => VIEC.iter().find(|x| x.0 == k).map_or_else(thuong, |x| Tin::Nguon(x.1, t)) }
    }
    /// Cau cho nguoi doc; None: tin chi danh cho chuong trinh
    fn chu(&self) -> Option<String> {
        Some(match self { Tin::Tien(s) | Tin::Chinh(s) | Tin::KhongGi(s) | Tin::Dong(s) | Tin::Xem(s) | Tin::Nguon(_, s) => s.clone(), Tin::Loi(s) => format!("LỖI: {s}"), Tin::SaoLuu(s) => format!("Sao lưu: {s}"), Tin::Form(s) => format!("Đã format {s}."), Tin::Ra(s) => format!("File mới: {s}"), Tin::Pdf(n, s) => format!("PDF {n} trang: {s}"), Tin::TienDo { .. } | Tin::Can(_) | Tin::Tong(_) | Tin::Sua(_) | Tin::KyTu(_) => return None })
    }
}
pub fn noi(t: Tin) {
    if !matches!(t, Tin::Tien(_) | Tin::TienDo { .. }) { crate::giu(&NGHE).push(t.clone()) }
    if la_json() { return; }
    if *MA { println!("{}", t.viet()) }
    else if let Some(s) = t.chu() { println!("  {}{s}", if ["- ", "* ", "... "].iter().any(|k| s.starts_with(k)) { "  " } else { "" }) }
}
/// Tiến độ công thức trong file (xong/tong): gõ lệnh tay thì hiện đè lên dòng cũ, xong gọi `het_tien_do`
pub fn tien_do_so(xong: usize, tong: usize) {
    if la_json() { return; }
    if *MA { println!("{}", Tin::TienDo { xong, tong }.viet()); }
    else { use std::io::Write; print!("\r  Đang vẽ công thức: {xong}/{tong}   "); let _ = std::io::stdout().flush(); }
}
pub fn het_tien_do() { if !*MA && !la_json() { println!() } }

/// Moi dieu da nghe ve mot file
#[derive(Clone, Default, Debug, PartialEq)]
pub struct KetQua(pub Vec<Tin>);
impl KetQua {
    pub fn viet(&self) -> String { self.0.iter().map(|t| t.viet() + "\n").collect() }
    pub fn doc(s: &str) -> Self { KetQua(s.lines().filter(|l| !l.trim().is_empty()).map(Tin::doc).collect()) }
    /// Noi dung hien trong o chi tiet
    pub fn chu(&self) -> String { self.0.iter().filter(|t| !matches!(t, Tin::Tien(_) | Tin::TienDo { .. } | Tin::SaoLuu(_))).filter_map(Tin::chu).map(|s| s + "\n").collect() }
    pub fn xem(&self) -> Vec<&str> { self.0.iter().filter_map(|t| if let Tin::Xem(s) = t { Some(s.as_str()) } else { None }).collect() }
    pub fn nguon(&self) -> Vec<(Viec, &str)> { self.0.iter().filter_map(|t| if let Tin::Nguon(v, s) = t { Some((*v, s.trim_end_matches('.'))) } else { None }).collect() }
    /// Da dung toi nguon trong file chua
    pub fn da_doi_nguon(&self) -> Option<Viec> { self.nguon().into_iter().map(|x| x.0).rfind(|v| *v != Viec::Giu) }
    pub fn khong_gi(&self) -> bool { self.0.iter().any(|t| matches!(t, Tin::KhongGi(_))) }
    /// File Word vua ghi ra
    pub fn ra(&self) -> Option<&str> { self.0.iter().rev().find_map(|t| if let Tin::Ra(s) = t { Some(s.as_str()) } else { None }) }
    /// Cho chuong trinh khac doc (--json). ma: 0 xong, 1 xong nhung can xem, 2 hong
    pub fn json(&self, f: &str, ma: i32) -> serde_json::Value {
        let mut o = serde_json::json!({ "file": f, "ma": ma, "trang_thai": match ma { 0 if self.khong_gi() => "khong_gi", 0 => "xong", 1 => "can_xem", _ => "loi" }, "can": self.0.iter().filter_map(|t| if let Tin::Can(c) = t { CAN.iter().find(|x| x.1 == *c).map(|x| x.0) } else { None }).collect::<Vec<_>>(), "xem": self.xem() });
        for t in &self.0 { match t { Tin::Ra(s) => o["ra"] = s.as_str().into(), Tin::Pdf(n, s) => { o["pdf"] = s.as_str().into(); o["so_trang"] = (*n).into() } Tin::SaoLuu(s) => o["sao_luu"] = s.as_str().into(), Tin::Loi(s) => o["loi"] = s.as_str().into(), Tin::Form(s) => o["cau"] = s.as_str().into(), Tin::Tong(n) => o["tong"] = (*n).into(), Tin::Sua(n) => o["sua"] = (*n).into(), _ => {} } }
        o
    }
    pub fn co_sao_luu(&self) -> bool { self.0.iter().any(|t| matches!(t, Tin::SaoLuu(_))) }
    pub fn form(&self) -> Option<&str> { self.0.iter().find_map(|t| if let Tin::Form(s) = t { Some(s.as_str()) } else { None }) }
    pub fn tong(&self) -> Option<usize> { self.0.iter().find_map(|t| if let Tin::Tong(n) = t { Some(*n) } else { None }) }
    pub fn sua(&self) -> Option<usize> { self.0.iter().find_map(|t| if let Tin::Sua(n) = t { Some(*n) } else { None }) }
    pub fn ky_tu(&self) -> Option<usize> { self.0.iter().find_map(|t| if let Tin::KyTu(n) = t { Some(*n) } else { None }) }
    /// Chu o cot trang thai theo ma thoat: 0 xong, 1 xong nhung can xem, con lai la hong
    pub fn cot(&self, ma: Option<i32>) -> String {
        match ma {
            Some(0) => self.0.iter().rev().find_map(|t| match t { Tin::Chinh(s) => Some(s.clone()), Tin::Nguon(v, s) if *v != Viec::Giu => Some(s.clone()), _ => None }).unwrap_or_else(|| if self.khong_gi() { "Xong, không có gì phải sửa" } else { "Xong" }.into()),
            Some(1) => match self.0.iter().filter_map(|t| if let Tin::Can(c) = t { Some(*c) } else { None }).min_by(|a, b| a.partial_cmp(b).unwrap()) { Some(Can::CongThuc) => "Xong, còn công thức cần sửa tay (bấm để xem)", Some(Can::Nguon) => "Xong, chưa ghi được nguồn (bấm để xem)", Some(Can::Form) => "Xong, có câu cần xem lại (bấm để xem)", Some(Can::Tran) => "Xong, có công thức bị tràn lề (bấm để xem)", None => "Xong, có chỗ cần xem lại (bấm để xem)" }.into(),
            _ => if let Some(s) = self.0.iter().rev().find_map(|t| if let Tin::Loi(_) = t { t.chu() } else { None }) { s } else { match self.da_doi_nguon() { Some(Viec::Doi) => "LỖI: đã đổi nguồn, nhưng chưa sửa được công thức", Some(Viec::Xoa) => "LỖI: đã xoá nguồn, nhưng chưa sửa được công thức", Some(_) => "LỖI: đã ghi nguồn, nhưng chưa sửa được công thức", None => "LỖI: bị dừng giữa chừng, file của bạn chưa bị thay đổi" }.into() },
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn di_ve() {
        let s = || "Đề số 1: $x$ = 2".to_string(); let mut v = vec![Tin::Tien(s()), Tin::TienDo { xong: 3, tong: 10 }, Tin::Chinh(s()), Tin::KhongGi(s()), Tin::Dong(s()), Tin::Xem("- a".into()), Tin::Loi(s()), Tin::SaoLuu("D:\\Đề\\a b.docx".into()), Tin::Form(s()), Tin::Ra("D:\\Đề\\a b.docx".into()), Tin::Pdf(4, "D:\\Đề\\a b.pdf".into()), Tin::Tong(12), Tin::Sua(0), Tin::KyTu(1234567)]; v.extend(VIEC.map(|x| Tin::Nguon(x.1, s()))); v.extend(CAN.map(|x| Tin::Can(x.1)));
        let k = KetQua(v); assert_eq!(KetQua::doc(&k.viet()), k); assert_eq!(k.viet().lines().count(), k.0.len()); assert_eq!(Tin::doc(&Tin::Loi("một\r\nhai".into()).viet()), Tin::Loi("một  hai".into()));
        assert_eq!(Tin::doc("  chữ lạ\r\n"), Tin::Dong("chữ lạ".into())); for x in ["\u{1}la gi do", "\u{1}sua nhieu", "\u{1}can gi", "\u{1}pdf a b", "\u{1}tiendo a b", "\u{1}"] { assert!(matches!(Tin::doc(x), Tin::Dong(_)), "{x:?}") }
    }
    #[test] fn tien_do_khong_vao_ket_qua() {
        let _ = lay(); noi(Tin::TienDo { xong: 1, tong: 2 }); let k = lay();
        assert!(!k.0.iter().any(|t| matches!(t, Tin::TienDo { .. } | Tin::Tien(_))));
        let k = KetQua(vec![Tin::TienDo { xong: 1, tong: 2 }, Tin::Chinh("xong".into())]);
        assert_eq!((k.chu(), k.json("a.docx", 0)["trang_thai"].as_str()), ("xong\n".to_string(), Some("xong")));
        assert_eq!(Tin::doc(&Tin::TienDo { xong: 1, tong: 2 }.viet()), Tin::TienDo { xong: 1, tong: 2 });
    }
    #[test] fn json_cho_may_doc() {
        let k = |v: &[Tin], ma| KetQua(v.to_vec()).json("a.docx", ma); let s = |x: &str| x.to_string();
        let o = k(&[Tin::Tong(5), Tin::Sua(4), Tin::Ra(s("b.docx")), Tin::Pdf(3, s("b.pdf")), Tin::Can(Can::Tran), Tin::Xem(s("* Gần chữ \"x\""))], 1);
        assert_eq!(o, serde_json::json!({ "file": "a.docx", "ma": 1, "trang_thai": "can_xem", "can": ["tran"], "xem": ["* Gần chữ \"x\""], "tong": 5, "sua": 4, "ra": "b.docx", "pdf": "b.pdf", "so_trang": 3 }));
        assert_eq!([k(&[], 0), k(&[Tin::KhongGi(s("x"))], 0), k(&[Tin::KhongGi(s("x"))], 2)].map(|o| o["trang_thai"].as_str().unwrap().to_string()), ["xong", "khong_gi", "loi"]); assert_eq!(k(&[Tin::Loi(s("hỏng"))], 2)["loi"], "hỏng");
    }
    #[test] fn cot_trang_thai() {
        let c = |v: &[Tin], ma: i32| KetQua(v.to_vec()).cot(Some(ma)); let (n, t) = (|v: Viec| Tin::Nguon(v, "nguồn".into()), |s: &str| s.to_string()); let (sua, khong) = (Tin::Chinh(t("sửa")), Tin::KhongGi(t("x")));
        assert_eq!([c(&[n(Viec::Ghi), sua.clone()], 0), c(&[sua, n(Viec::Doi)], 0), c(&[n(Viec::Ghi), khong.clone()], 0), c(&[n(Viec::Giu), khong], 0), c(&[n(Viec::Giu)], 0)], ["sửa", "nguồn", "nguồn", "Xong, không có gì phải sửa", "Xong"]);
        assert!(c(&[Tin::Can(Can::Tran), Tin::Can(Can::Form), Tin::Can(Can::CongThuc)], 1).contains("sửa tay")); assert!(c(&[Tin::Can(Can::Tran), Tin::Can(Can::Nguon)], 1).contains("nguồn")); assert!(c(&[Tin::Can(Can::Form)], 1).contains("câu cần xem")); assert!(c(&[Tin::Can(Can::Tran)], 1).contains("tràn lề"));
        // dung giua chung sau khi da dung toi nguon: phai noi that la file da doi
        for (v, s) in [(vec![n(Viec::Ghi)], "LỖI: đã ghi nguồn,"), (vec![n(Viec::Doi)], "LỖI: đã đổi nguồn,"), (vec![n(Viec::Xoa)], "LỖI: đã xoá nguồn,"), (vec![n(Viec::Giu)], "LỖI: bị dừng giữa chừng, file của bạn chưa bị thay đổi"), (vec![n(Viec::Ghi), Tin::Loi(t("a"))], "LỖI: a")] { assert!(c(&v, 2).starts_with(s) && KetQua(v.clone()).cot(None) == c(&v, 2), "{v:?}") }
    }
}
