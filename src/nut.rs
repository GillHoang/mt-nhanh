//! Tao file tien ich Word (.dotm) co nut "Chuan Euclid 12": tu dung du an VBA theo MS-OVBA, khong can mo Word hay noi bao mat macro.
use std::{io::{Cursor, Write}, path::{Path, PathBuf}};
type B = Vec<u8>;
pub const TEN: &str = "MT Nhanh.dotm";

pub fn cho_cai() -> Result<PathBuf, String> { Ok(PathBuf::from(std::env::var_os("APPDATA").ok_or("không thấy APPDATA")?).join(r"Microsoft\Word\STARTUP")) }

/// Nen kieu MS-OVBA 2.4.1
fn nen(d: &[u8]) -> B {
    let mut o = vec![1u8];
    for k in d.chunks(4096) {
        let (mut c, mut i): (B, usize) = (vec![], 0);
        while i < k.len() {
            let co = c.len(); c.push(0);
            for bit in 0..8 {
                if i >= k.len() { break; }
                let sb = (4..12).find(|&b| (1usize << b) >= i).unwrap_or(12).max(4); let dai = (0xffffusize >> sb) + 3;
                let (mut tot, mut xa) = (0, 0); for j in (0..i).rev() { let mut n = 0; while n < dai && i + n < k.len() && k[j + n] == k[i + n] { n += 1 } if n > tot { tot = n; xa = i - j } }
                if tot >= 3 { c[co] |= 1 << bit; c.extend((((xa - 1) << (16 - sb) | (tot - 3)) as u16).to_le_bytes()); i += tot } else { c.push(k[i]); i += 1 }
            }
        }
        o.extend(((c.len() + 2 - 3) as u16 | 0xb000).to_le_bytes()); o.extend(c);
    }
    o
}
/// Ma hoa truong bao ve cua PROJECT (2.4.3.2), o day la "khong khoa"
fn ma(id: &str, d: &[u8]) -> String {
    let (hat, k) = (0x4eu8, id.bytes().fold(0u8, u8::wrapping_add)); let mut o = vec![hat, hat ^ 2, hat ^ k]; let (mut u1, mut e1, mut e2) = (k, o[2], o[1]);
    let mut day = vec![7u8; ((hat & 6) / 2) as usize]; day.extend((d.len() as u32).to_le_bytes()); day.extend(d);
    for x in day { let y = x ^ e2.wrapping_add(u1); o.push(y); e2 = e1; e1 = y; u1 = x }
    o.iter().map(|x| format!("{x:02X}")).collect()
}
fn u16s(s: &str) -> B { s.encode_utf16().flat_map(u16::to_le_bytes).collect() }

fn du_an(exe: &str) -> Result<B, String> {
    // ma nguon chi giu ASCII: chu co dau trong ngoac kep doi thanh U("\uXXXX")
    let bas = include_str!("../khuon/nut.vba").replace("\r\n", "\n"); let mut ng = String::new();
    let ascii = |s: &str| s.encode_utf16().map(|c| if c < 128 { (c as u8 as char).to_string() } else { format!("|{c:04X}") }).collect::<String>();
    for d in bas.lines() {
        let d = d.replace("@EXE@", exe);
        let d: String = if d.is_ascii() { d } else { d.split('"').enumerate().map(|(i, x)| if i % 2 == 1 && !x.is_ascii() { format!("U(\"{}\")", ascii(x)) } else if i % 2 == 1 { format!("\"{x}\"") } else { x.into() }).collect() };
        ng += &d; ng += "\r\n";
    }
    let tl = "Attribute VB_Name = \"ThisDocument\"\r\nAttribute VB_Base = \"0{00020906-0000-0000-C000-000000000046}\"\r\nAttribute VB_GlobalNameSpace = False\r\nAttribute VB_Creatable = False\r\nAttribute VB_PredeclaredId = True\r\nAttribute VB_Exposed = True\r\nAttribute VB_TemplateDerived = False\r\nAttribute VB_Customizable = True\r\n";
    let mut d: B = vec![];
    { let mut r = |id: u16, x: &[u8]| { d.extend(id.to_le_bytes()); d.extend((x.len() as u32).to_le_bytes()); d.extend(x) };
      let n4 = |x: u32| x.to_le_bytes();
      r(1, &n4(3)); r(2, &n4(0x409)); r(0x14, &n4(0x409)); r(3, &1252u16.to_le_bytes()); r(4, b"MTNhanhWord"); r(5, b""); r(0x40, b""); r(6, b""); r(0x3d, b""); r(7, &n4(0)); r(8, &n4(0)); }
    d.extend([9, 0, 4, 0, 0, 0, 1, 0, 0, 0, 1, 0]);
    { let mut r = |id: u16, x: &[u8]| { d.extend(id.to_le_bytes()); d.extend((x.len() as u32).to_le_bytes()); d.extend(x) };
      r(0xc, b""); r(0x3c, b""); r(0x16, b"stdole"); r(0x3e, &u16s("stdole"));
      let l = br"*\G{00020430-0000-0000-C000-000000000046}#2.0#0#C:\Windows\System32\stdole2.tlb#OLE Automation"; let mut x = (l.len() as u32).to_le_bytes().to_vec(); x.extend(l); x.extend([0; 6]); r(0xd, &x);
      r(0xf, &2u16.to_le_bytes()); r(0x13, &[255, 255]);
      for (t, k) in [("ThisDocument", 0x22u16), ("MTNhanh", 0x21)] { r(0x19, t.as_bytes()); r(0x47, &u16s(t)); r(0x1a, t.as_bytes()); r(0x32, &u16s(t)); r(0x1c, b""); r(0x48, b""); r(0x31, &[0; 4]); r(0x1e, &[0; 4]); r(0x2c, &[255, 255]); r(k, b""); r(0x2b, b""); }
      r(0x10, b""); }
    let id = "{5B0A7E4C-3D21-4F6B-9C58-7A1E2D90C412}";
    let pj = format!("ID=\"{id}\"\r\nDocument=ThisDocument/&H00000000\r\nModule=MTNhanh\r\nName=\"MTNhanhWord\"\r\nHelpContextID=\"0\"\r\nVersionCompatible32=\"393222000\"\r\nCMG=\"{}\"\r\nDPB=\"{}\"\r\nGC=\"{}\"\r\n\r\n[Host Extender Info]\r\n&H00000001={{3832D640-CF90-11CF-8E43-00A0C911005A}};VBE;&H00000000\r\n\r\n[Workspace]\r\nThisDocument=0, 0, 0, 0, C\r\nMTNhanh=0, 0, 0, 0, C\r\n", ma(id, &[0; 4]), ma(id, &[0]), ma(id, &[255]));
    let mut wm: B = vec![]; for t in ["ThisDocument", "MTNhanh"] { wm.extend(t.as_bytes()); wm.push(0); wm.extend(u16s(t)); wm.extend([0, 0]) } wm.extend([0, 0]);
    let e = |e: std::io::Error| e.to_string(); let mut f = cfb::CompoundFile::create_with_version(cfb::Version::V3, Cursor::new(vec![])).map_err(e)?; f.create_storage("/VBA").map_err(e)?;
    for (t, x) in [("/VBA/dir", nen(&d)), ("/VBA/_VBA_PROJECT", vec![0xcc, 0x61, 0xff, 0xff, 0, 0, 0]), ("/VBA/ThisDocument", nen(tl.as_bytes())), ("/VBA/MTNhanh", nen(ng.as_bytes())), ("/PROJECT", pj.into_bytes()), ("/PROJECTwm", wm)] { f.create_stream(t).map_err(e)?.write_all(&x).map_err(e)? }
    f.flush().map_err(e)?; Ok(f.into_inner().into_inner())
}

/// Phien ban noi dung nut: chi tang khi nut.vba / customUI / logo thay doi thuc su
const PHIEN_BAN_NUT: &str = "2";
/// Dau van tay cua nut, nam trong ghi chu cua customUI14.xml. Khong bam vao ma nguon nut.rs (chi sua cach ghi file khong can tao lai .dotm)
fn dau(exe: &Path) -> String { let mut h = crc32fast::Hasher::new(); for b in [PHIEN_BAN_NUT.as_bytes(), include_bytes!("../khuon/nut.vba"), include_bytes!("../khuon/nut.png"), exe.to_string_lossy().as_bytes()] { h.update(b) } format!("<!-- mtn {:08x} -->", h.finalize()) }
/// File nut dang cai co dung la nut nay khong
pub fn giong(f: &Path, exe: &Path) -> bool {
    let doc = || -> Option<String> { let mut z = zip::ZipArchive::new(Cursor::new(std::fs::read(f).ok()?)).ok()?; let mut s = String::new(); std::io::Read::read_to_string(&mut z.by_name("customUI/customUI14.xml").ok()?, &mut s).ok()?; Some(s) };
    doc().is_some_and(|s| s.contains(&dau(exe)))
}

/// Word dang mo (process winword.exe) thi khong dung vao file .dotm dang duoc Word giu
pub fn word_dang_chay() -> bool {
    use windows_sys::Win32::{Foundation::{CloseHandle, INVALID_HANDLE_VALUE}, System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS}};
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if s == INVALID_HANDLE_VALUE { return false; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed(); e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32; let mut co = Process32FirstW(s, &mut e); let mut co_word = false;
        while co != 0 { if String::from_utf16_lossy(&e.szExeFile).split('\0').next().unwrap_or("").eq_ignore_ascii_case("winword.exe") { co_word = true; break; } co = Process32NextW(s, &mut e); }
        CloseHandle(s); co_word
    }
}
/// Dem/xoa muc Word danh dau vo hieu hoa (DisabledItems) chi cho file MT Nhanh.dotm
fn quet_disabled(xoa: bool) -> usize {
    use windows_sys::Win32::System::Registry::*;
    let mut tong = 0;
    unsafe {
        let mut goc: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, crate::taicho::w(r"Software\Microsoft\Office").as_ptr(), 0, KEY_READ | KEY_WRITE, &mut goc) != 0 { return 0; }
        let mut i = 0u32;
        loop {
            let mut ten = [0u16; 64]; let mut n = ten.len() as u32;
            if RegEnumKeyExW(goc, i, ten.as_mut_ptr(), &mut n, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 { break; }
            i += 1;
            let ver = String::from_utf16_lossy(&ten[..n as usize]);
            let duong = format!(r"{ver}\Word\Resiliency\DisabledItems");
            let mut k: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(goc, crate::taicho::w(&duong).as_ptr(), 0, KEY_READ | KEY_WRITE, &mut k) != 0 { continue; }
            let mut j = 0u32;
            loop {
                let mut vn = [0u16; 256]; let mut vn_len = vn.len() as u32; let (mut kieu, mut dl) = (0u32, 0u32);
                if RegEnumValueW(k, j, vn.as_mut_ptr(), &mut vn_len, std::ptr::null_mut(), &mut kieu, std::ptr::null_mut(), &mut dl) != 0 { break; }
                let ten_gia = crate::taicho::w(&String::from_utf16_lossy(&vn[..vn_len as usize]));
                let mut data = vec![0u8; dl as usize + 2]; let mut dl2 = dl;
                let doc = RegQueryValueExW(k, ten_gia.as_ptr(), std::ptr::null(), &mut kieu, data.as_mut_ptr(), &mut dl2) == 0;
                let chu = if doc { String::from_utf16_lossy(&data[..dl2 as usize / 2 * 2].chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect::<Vec<_>>()).to_lowercase() } else { String::new() };
                if chu.contains("mt nhanh.dotm") {
                    if !xoa { tong += 1; }
                    else if RegDeleteValueW(k, ten_gia.as_ptr()) == 0 { tong += 1; continue; }
                }
                j += 1;
            }
            RegCloseKey(k);
        }
        RegCloseKey(goc);
    }
    tong
}
pub fn xoa_disabled() -> usize { quet_disabled(true) }
pub fn dem_disabled() -> usize { quet_disabled(false) }
/// Tu tao lai nut Word khi mo TDE Tools ban cai (khong can cap nhat): sua .dotm thieu/cu khi Word da dong
pub fn sua_neu_can() {
    let Ok(exe) = std::env::current_exe() else { return };
    let trong_may_cai = exe.file_name().is_some_and(|x| x.eq_ignore_ascii_case("MT-Nhanh.exe")) && exe.parent().and_then(Path::file_name).is_some_and(|x| x.eq_ignore_ascii_case("MT Nhanh"));
    if !trong_may_cai { return; }
    let _ = xoa_disabled();
    let Ok(dir) = cho_cai() else { return };
    let f = dir.join(TEN);
    if giong(&f, &exe) { return; }
    if word_dang_chay() { crate::nhatky::ghi("nút Word cần tạo lại nhưng Word đang mở, để lần sau"); return; }
    match tao(&f, &exe) {
        Ok(()) => crate::nhatky::ghi("tự tạo lại nút Word khi mở TDE Tools"),
        Err(e) => crate::nhatky::ghi(&format!("tự tạo lại nút Word lỗi: {e}")),
    }
}
pub fn tao(ra: &Path, exe: &Path) -> Result<(), crate::loi::Loi> {
    let vba = du_an(&exe.to_string_lossy())?;
    const X: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n"; const R: &str = "http://schemas.openxmlformats.org";
    let rel = |s: String| format!("{X}<Relationships xmlns=\"{R}/package/2006/relationships\">{s}</Relationships>").into_bytes();
    let phan: Vec<(&str, B)> = vec![
        ("[Content_Types].xml", format!("{X}<Types xmlns=\"{R}/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"bin\" ContentType=\"application/vnd.ms-office.vbaProject\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.ms-word.template.macroEnabledTemplate.main+xml\"/></Types>").into_bytes()),
        ("_rels/.rels", rel(format!("<Relationship Id=\"rId1\" Type=\"{R}/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.microsoft.com/office/2007/relationships/ui/extensibility\" Target=\"customUI/customUI14.xml\"/>"))),
        ("word/document.xml", format!("{X}<w:document xmlns:w=\"{R}/wordprocessingml/2006/main\"><w:body><w:p/></w:body></w:document>").into_bytes()),
        ("word/_rels/document.xml.rels", rel("<Relationship Id=\"rId1\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/>".into())),
        ("word/vbaProject.bin", vba),
        ("customUI/logo.png", include_bytes!("../khuon/nut.png").to_vec()),
        ("customUI/_rels/customUI14.xml.rels", rel(format!("<Relationship Id=\"logo\" Type=\"{R}/officeDocument/2006/relationships/image\" Target=\"logo.png\"/>"))),
        ("customUI/customUI14.xml", format!("{X}<customUI xmlns=\"http://schemas.microsoft.com/office/2009/07/customui\" onLoad=\"MTNhanh_Nap\"><ribbon><tabs><tab idMso=\"TabHome\"><group id=\"mtnNhom\" label=\"Tâm Đức\"><button id=\"mtnNut\" size=\"large\" image=\"logo\" label=\"Chuẩn Euclid 12\" screentip=\"Mọi công thức về MathType Euclid 12\" supertip=\"Lưu, đóng, sao lưu, sửa rồi mở lại file đang mở. TeX, Equation và công thức cũ đều thành MathType Euclid 12.\" onAction=\"MTNhanh_Bam\"/><button id=\"mtnTheo\" size=\"large\" imageMso=\"FontColorPicker\" label=\"Theo màu, cỡ chữ\" screentip=\"Công thức theo màu và cỡ chữ của Word\" supertip=\"Bôi đen chữ và công thức, đổi màu hoặc cỡ chữ như bình thường, rồi bấm nút này: công thức sẽ đổi theo. Áp dụng cho cả file.\" onAction=\"MTNhanh_Theo\"/><menu id=\"mtnForm\" size=\"large\" itemSize=\"large\" imageMso=\"FormatPainter\" label=\"Format\" screentip=\"Xếp cả file theo một trong ba format của Tâm Đức\" supertip=\"Gõ thẻ sau số câu: Câu 1: [TN] ..., [DS], [TLN], [TL]. Chọn loại format: mọi câu vào đúng form, công thức thành MathType Euclid 12. Cuối file có sẵn khung đáp án để copy. File đã Format rồi vẫn đổi sang loại khác được.\">{}</menu><button id=\"mtnNguon\" size=\"large\" imageMso=\"CitationInsert\" label=\"Đánh dấu nguồn\" screentip=\"Ghi, đổi, xoá nguồn đề ở đầu mỗi câu\" supertip=\"Câu 1. (GK2 25-26 THPT Duy Tân) ... Tên nguồn được điền sẵn theo tên file, sửa lại được. Chọn một nguồn đang có trong file để đổi hoặc xoá đúng những câu mang nguồn đó.\" onAction=\"MTNhanh_DanhDauNguon\"/></group></tab></tabs></ribbon>{}</customUI>", crate::form::Mau::HET.iter().map(|m| format!("<button id=\"mtnForm{}\" tag=\"{}\" imageMso=\"FormatPainter\" label=\"{}\" description=\"{}\" onAction=\"MTNhanh_Form\"/>", *m as usize, m.ma(), m.ten(), ["Sách, chuyên đề: thanh đen, chữ Câu màu đỏ", "Form_Tam_Duc: khổ rộng, Câu 1: có gạch chân", "Đề ôn: thanh phần có hình, mỗi phần một trang, đếm câu lại từ 1"][*m as usize])).collect::<String>(), dau(exe)).into_bytes()),
    ];
    let e = |e: zip::result::ZipError| e.to_string(); let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
    for (t, b) in phan { z.start_file(t, zip::write::SimpleFileOptions::default()).map_err(e)?; z.write_all(&b).map_err(|e| e.to_string())? }
    let b = z.finish().map_err(e)?.into_inner();
    match crate::taicho::ghi_thay_mem(ra, &b) {
        Ok(true) => Ok(()),
        Ok(false) => { crate::nhatky::ghi(&format!("nút Word đang được dùng, giữ bản cũ: {}", ra.display())); Ok(()) }
        Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) => Err(crate::loi::Loi::moi(crate::loi::Ma::DangMo, "Word đang mở. Hãy đóng hết Word rồi thử lại.\n\nNếu không thấy cửa sổ Word nào thì có Word chạy ngầm: hãy khởi động lại máy rồi cài lại.")),
        Err(e) => Err(format!("không ghi được {}: {e}", ra.display()).into()),
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use std::io::Read;
    /// Giai nen MS-OVBA 2.4.1 de kiem tra nguoc
    fn giai_nen(d: &[u8]) -> Vec<u8> {
        assert_eq!(d[0], 1); let mut o = vec![]; let mut p = 1;
        while p < d.len() {
            let h = u16::from_le_bytes([d[p], d[p + 1]]); assert_eq!(h & 0x7000, 0x3000); let n = (h & 0x0fff) as usize + 3;
            let c = &d[p + 2..p + n]; p += n; let (mut q, mut chunk) = (0, vec![]);
            while q < c.len() {
                let flag = c[q]; q += 1;
                for bit in 0..8 {
                    if q >= c.len() { break; }
                    if flag & (1 << bit) == 0 { chunk.push(c[q]); q += 1; }
                    else {
                        let tok = u16::from_le_bytes([c[q], c[q + 1]]); q += 2;
                        let sb = (4..12).find(|&b| (1usize << b) >= chunk.len()).unwrap_or(12).max(4);
                        let xa = ((tok >> (16 - sb)) as usize) + 1; let dai = ((tok & ((1u16 << (16 - sb)) - 1)) as usize) + 3;
                        for _ in 0..dai { let x = chunk[chunk.len() - xa]; chunk.push(x); }
                    }
                }
            }
            o.extend(chunk);
        }
        o
    }
    #[test] fn nen_va_giai_nen() {
        let mau = |n: usize| -> Vec<u8> { let (mut v, mut x) = (vec![], 0x12345678u32); while v.len() < n { x = x.wrapping_mul(1664525).wrapping_add(1013904223); let c = b'a' + ((x >> 24) as u8 % 26); v.extend(std::iter::repeat_n(c, 3)); v.extend(b"abc"); } v.truncate(n); v };
        for n in [0, 1, 2, 10, 100, 4095, 4096, 4097, 9000] { let d = mau(n); assert_eq!(giai_nen(&nen(&d)), d, "n={n}"); }
        assert_eq!(giai_nen(&nen(&vec![b'a'; 10000])), vec![b'a'; 10000]);
    }
    #[test] fn ma_va_du_an() {
        let a = ma("{id}", &[0; 4]); let b = ma("{id}", &[0]); assert_ne!(a, b); assert_eq!(a, ma("{id}", &[0; 4])); assert!(a.len().is_multiple_of(2) && a.chars().all(|c| c.is_ascii_hexdigit()));
        let exe = r"C:\Program Files\TDE Tools\MT-Nhanh.exe"; let vba = du_an(exe).unwrap();
        let mut cf = cfb::CompoundFile::open(Cursor::new(&vba)).unwrap();
        let mut z = vec![]; cf.open_stream("/VBA/MTNhanh").unwrap().read_to_end(&mut z).unwrap();
        let src = String::from_utf8(giai_nen(&z)).unwrap();
        assert!(src.starts_with("Option Explicit\r\n")); assert!(src.contains("MTNhanh_Bam")); assert!(src.contains(exe), "EXE() phải được điền đường dẫn");
        let mut p = String::new(); cf.open_stream("/PROJECT").unwrap().read_to_string(&mut p).unwrap(); assert!(p.contains("Module=MTNhanh") && p.contains("ID="));
    }
    #[test] fn tao_va_giong_nut() {
        let g = std::env::temp_dir().join(format!("mtn_nut_{}", std::process::id())); let _ = std::fs::remove_dir_all(&g); std::fs::create_dir_all(&g).unwrap();
        let exe = g.join("MT-Nhanh.exe"); let ra = g.join("nut.dotm"); tao(&ra, &exe).unwrap();
        assert!(giong(&ra, &exe)); assert!(!giong(&ra, &g.join("khac.exe")));
        let mut z = zip::ZipArchive::new(Cursor::new(std::fs::read(&ra).unwrap())).unwrap();
        for t in ["word/vbaProject.bin", "customUI/customUI14.xml", "customUI/logo.png", "[Content_Types].xml"] { assert!(z.by_name(t).is_ok(), "{t}"); }
        let mut s = String::new(); z.by_name("customUI/customUI14.xml").unwrap().read_to_string(&mut s).unwrap(); assert!(s.contains("MTNhanh_Nap") && s.contains("MTNhanh_Bam") && s.contains("mtn "));
        std::fs::remove_dir_all(&g).unwrap();
    }
    #[test] fn tao_nut_khi_word_giu_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let g = std::env::temp_dir().join(format!("mtn_nutkhoa_{}", std::process::id())); let _ = std::fs::remove_dir_all(&g); std::fs::create_dir_all(&g).unwrap();
        let exe = g.join("MT-Nhanh.exe"); let ra = g.join("nut.dotm"); std::fs::write(&ra, b"cu").unwrap();
        { let _h = std::fs::OpenOptions::new().read(true).share_mode(1).open(&ra).unwrap(); tao(&ra, &exe).unwrap(); assert_eq!(std::fs::read(&ra).unwrap(), b"cu"); }
        tao(&ra, &exe).unwrap(); assert!(giong(&ra, &exe));
        std::fs::remove_dir_all(&g).unwrap();
    }
}
