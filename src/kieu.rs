//! Mau, co chu va be rong dong ma Word dang dung o tung cho: doc tu dinh dang truc tiep, kieu (style) roi mac dinh cua file.
use crate::{ngoac::Mau, xml::Cay};
use std::collections::HashMap;

#[derive(Default, Clone)]
struct Mot { cha: Option<String>, mau: Option<Mau>, co: Option<f64>, trai: Option<f64>, phai: Option<f64> }
#[derive(Default)]
pub struct Kieu { ds: HashMap<String, Mot>, md: Option<String>, goc: Mot }

fn so(c: &Cay, i: Option<usize>, k: &[&str]) -> Option<f64> { let i = i?; k.iter().find_map(|k| c.tt(i, k)).and_then(|x| x.parse().ok()) }
fn doc(c: &Cay, rpr: Option<usize>, ppr: Option<usize>) -> Mot {
    let mut m = Mot::default();
    if let Some(r) = rpr {
        m.mau = c.con(r, "w:color").and_then(|x| c.tt(x, "w:val")).map(|v| { let h = |k: usize| v.get(k..k + 2).and_then(|x| u8::from_str_radix(x, 16).ok()); match (v.len(), h(0), h(2), h(4)) { (6, Some(a), Some(b), Some(d)) if a | b | d != 0 => Some([a, b, d]), _ => None } });
        m.co = so(c, c.con(r, "w:sz"), &["w:val"]).map(|x| x / 2.0).filter(|x| (4.0..=96.0).contains(x));
    }
    if let Some(p) = ppr { let d = c.con(p, "w:ind"); m.trai = so(c, d, &["w:left", "w:start"]).map(|x| x / 20.0); m.phai = so(c, d, &["w:right", "w:end"]).map(|x| x / 20.0) }
    m
}
impl Kieu {
    pub fn doc(s: &str) -> Self {
        let mut o = Kieu::default(); let Ok(c) = Cay::doc(s) else { return o };
        for i in 1..c.n.len() {
            match c.ten(i) {
                "w:rPrDefault" => { let m = doc(&c, c.con(i, "w:rPr"), None); o.goc.mau = m.mau; o.goc.co = m.co }
                "w:pPrDefault" => { let m = doc(&c, None, c.con(i, "w:pPr")); o.goc.trai = m.trai; o.goc.phai = m.phai }
                "w:style" => {
                    let Some(id) = c.tt(i, "w:styleId") else { continue }; let mut m = doc(&c, c.con(i, "w:rPr"), c.con(i, "w:pPr")); m.cha = c.con(i, "w:basedOn").and_then(|x| c.tt(x, "w:val"));
                    if c.tt(i, "w:type").as_deref() == Some("paragraph") && c.tt(i, "w:default").is_some_and(|x| x == "1" || x == "true") { o.md = Some(id.clone()) }
                    o.ds.insert(id, m);
                }
                _ => {}
            }
        }
        o
    }
    fn tim<T>(&self, id: Option<String>, f: impl Fn(&Mot) -> Option<T>) -> Option<T> { let mut id = id; for _ in 0..20 { let m = self.ds.get(id.as_ref()?)?; if let Some(x) = f(m) { return Some(x); } id = m.cha.clone() } None }
    fn cua<T>(&self, c: &Cay, rpr: Option<usize>, p: Option<usize>, f: impl Fn(&Mot) -> Option<T> + Copy) -> Option<T> {
        let rs = rpr.and_then(|r| c.con(r, "w:rStyle")).and_then(|x| c.tt(x, "w:val"));
        self.tim(rs, f).or_else(|| self.tim(p.and_then(|p| c.con(p, "w:pPr")).and_then(|q| c.con(q, "w:pStyle")).and_then(|x| c.tt(x, "w:val")).or(self.md.clone()), f)).or_else(|| f(&self.goc))
    }
    /// Mau va co chu cua cong thuc nam trong run co rPr nay. la_chu: run la chu Word that. Run cong thuc khong ghi co thi lay co chu nhieu nhat trong doan
    pub fn mau_co(&self, c: &Cay, rpr: Option<usize>, p: Option<usize>, la_chu: bool) -> (Mau, f64) {
        let t = doc(c, rpr, None); let mau = t.mau.or_else(|| self.cua(c, rpr, p, |m| m.mau)).flatten();
        let co = t.co.or_else(|| {
            if la_chu { return None; }
            let mut d: HashMap<i32, usize> = HashMap::new();
            for r in c.chau(p?).into_iter().filter(|&x| c.ten(x) == "w:r") {
                let n: usize = c.n[r].con.iter().filter(|&&x| c.ten(x) == "w:t").map(|&x| c.s[c.n[x].mo_het..c.n[x].dong].chars().filter(|k| !k.is_whitespace()).count()).sum(); if n == 0 { continue; }
                let q = c.con(r, "w:rPr"); if let Some(s) = doc(c, q, None).co.or_else(|| self.cua(c, q, p, |m| m.co)) { *d.entry((s * 2.0) as i32).or_default() += n }
            }
            d.into_iter().max_by_key(|x| (x.1, x.0)).map(|x| x.0 as f64 / 2.0)
        }).or_else(|| self.cua(c, rpr, p, |m| m.co)).unwrap_or(10.0);
        (mau, co)
    }
    /// Cac nut khai bao trang giay, theo thu tu trong file
    pub fn cac_muc(c: &Cay) -> Vec<usize> { (1..c.n.len()).filter(|&x| c.ten(x) == "w:sectPr" && c.to_tien(x, "w:sectPrChange").is_none()).collect() }
    /// Be rong dong (pt) o cho cua doi tuong i. None: khong chac (khung chu, dau trang...)
    pub fn rong_dong(&self, c: &Cay, i: usize, muc: &[usize]) -> Option<f64> {
        if c.to_tien(i, "w:txbxContent").is_some() { return None; }
        let p = c.to_tien(i, "w:p")?; let pt = |x: Option<f64>| x.map(|x| x / 20.0);
        let mut w = if let Some(t) = c.to_tien(i, "w:tc") {
            let k = c.con(t, "w:tcPr").and_then(|q| c.con(q, "w:tcW"))?; if c.tt(k, "w:type").is_some_and(|x| x != "dxa") { return None; }
            let le = c.to_tien(t, "w:tbl").and_then(|b| c.con(b, "w:tblPr")).and_then(|q| c.con(q, "w:tblCellMar")); let m = |a: &str, b: &str| pt(le.and_then(|l| so(c, c.con(l, a).or(c.con(l, b)), &["w:w"]))).unwrap_or(5.4);
            pt(so(c, Some(k), &["w:w"])).filter(|x| *x > 0.0)? - m("w:left", "w:start") - m("w:right", "w:end")
        } else {
            let s = *muc.get(muc.partition_point(|&x| x <= i))?;
            let (g, l) = (c.con(s, "w:pgSz"), c.con(s, "w:pgMar")); let w = pt(so(c, g, &["w:w"]))? - pt(so(c, l, &["w:left"]))? - pt(so(c, l, &["w:right"]))? - pt(so(c, l, &["w:gutter"])).unwrap_or(0.0);
            let k = c.con(s, "w:cols"); let n = so(c, k, &["w:num"]).unwrap_or(1.0).max(1.0); if k.is_some_and(|k| c.con(k, "w:col").is_some()) && n > 1.0 { return None; }
            (w - (n - 1.0) * pt(so(c, k, &["w:space"])).unwrap_or(36.0)) / n
        };
        let t = doc(c, None, c.con(p, "w:pPr")); w -= t.trai.or_else(|| self.cua(c, None, Some(p), |m| m.trai)).unwrap_or(0.0).max(0.0) + t.phai.or_else(|| self.cua(c, None, Some(p), |m| m.phai)).unwrap_or(0.0).max(0.0);
        (w > 20.0).then_some(w)
    }
}
/// width / height (pt) trong style cua v:shape
pub fn do_dai(s: &str, k: &str) -> Option<f64> {
    let v = s.split(';').find_map(|x| x.split_once(':').filter(|y| y.0.trim() == k).map(|y| y.1.trim().to_string()))?; let n = v.trim_end_matches(|c: char| c.is_ascii_alphabetic()); let d = &v[n.len()..];
    Some(n.parse::<f64>().ok()? * match d { "pt" | "" => 1.0, "in" => 72.0, "cm" => 28.3465, "mm" => 2.83465, "px" => 0.75, _ => return None })
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test] fn do_dai_va_style() {
        assert_eq!((do_dai("width:2in;height:3cm", "width"), do_dai("height: 30mm;", "height"), do_dai("width:10px", "width"), do_dai("width:12pt", "x")), (Some(144.0), Some(85.0395), Some(7.5), None));
        let s = r#"<w:styles xmlns:w="w"><w:docDefaults><w:rPrDefault><w:rPr><w:color w:val="FF0000"/><w:sz w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type="paragraph" w:styleId="A" w:default="1"><w:rPr><w:color w:val="00FF00"/></w:rPr></w:style><w:style w:type="character" w:styleId="B"><w:basedOn w:val="A"/><w:rPr><w:sz w:val="20"/></w:rPr></w:style></w:styles>"#;
        let k = Kieu::doc(s); let c = Cay::doc(r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:rPr><w:rStyle w:val="B"/></w:rPr><w:t>x</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="12000"/><w:pgMar w:left="1000" w:right="1000"/></w:sectPr></w:body></w:document>"#).unwrap();
        let p = c.con(1, "w:body").and_then(|b| c.con(b, "w:p")).unwrap(); let r = c.con(p, "w:r").unwrap(); let rpr = c.con(r, "w:rPr");
        assert_eq!(k.mau_co(&c, rpr, Some(p), true), (Some([0, 255, 0]), 10.0));
        assert_eq!(k.mau_co(&c, None, None, true), (Some([0, 255, 0]), 12.0));
        let muc = Kieu::cac_muc(&c); let w = k.rong_dong(&c, r, &muc).unwrap(); assert!((w - 500.0).abs() < 0.01, "{w}");
        assert!(Kieu::doc("không phải xml").mau_co(&c, None, None, true).1 == 10.0);
    }
}
