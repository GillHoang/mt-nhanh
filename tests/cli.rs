//! Kiểm thử tích hợp qua entry point công khai: chạy chính binary mt-nhanh, không cần MathType/Word.
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, Output, Stdio}, sync::atomic::{AtomicUsize, Ordering}};

static DEM: AtomicUsize = AtomicUsize::new(0);

struct ThuMuc(PathBuf);
impl ThuMuc {
    fn moi(ten: &str) -> Self {
        let g = std::env::temp_dir().join(format!("mtn_cli_{ten}_{}_{}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&g);
        fs::create_dir_all(&g).unwrap();
        ThuMuc(g)
    }
    fn p(&self, ten: &str) -> PathBuf { self.0.join(ten) }
}
impl Drop for ThuMuc { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn docx(chu: &str) -> Vec<u8> {
    let xml = format!(r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t xml:space="preserve">{chu}</w:t></w:r></w:p></w:body></w:document>"#);
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    let opt = zip::write::SimpleFileOptions::default();
    z.start_file("[Content_Types].xml", opt).unwrap();
    z.write_all(br#"<Types><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
    z.start_file("word/document.xml", opt).unwrap();
    z.write_all(xml.as_bytes()).unwrap();
    z.finish().unwrap().into_inner()
}

fn chay(args: &[&str], local: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mt-nhanh"))
        .args(args)
        .env("LOCALAPPDATA", local)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn chu(o: &Output) -> String { (String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr)).to_string() }

#[test]
fn ban_va_tham_so_thieu_gia_tri() {
    let g = ThuMuc::moi("thamso");
    let o = chay(&["--ban"], &g.p("local"));
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), env!("CARGO_PKG_VERSION"));

    for (args, dau) in [
        (vec!["--sua", "--ra", "--pdf", "a.docx"], "thiếu giá trị sau --ra"),
        (vec!["--sua", "a.docx", "--nguon"], "thiếu giá trị sau --nguon"),
        (vec!["--sua", "--doi-nguon", "--nguon", "A", "a.docx"], "thiếu giá trị sau --doi-nguon"),
    ] {
        let o = chay(&args, &g.p("local"));
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", chu(&o));
        assert!(chu(&o).contains(dau), "{args:?}: {}", chu(&o));
    }

    let o = chay(&["--sua", "--ra", "--pdf", "a.docx", "--json"], &g.p("local"));
    assert_eq!(o.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["ma"], 2);
    assert!(v["loi"].as_str().unwrap().contains("thiếu giá trị sau --ra"));
}

#[test]
fn kiem_xem_truoc_ra_va_json() {
    let g = ThuMuc::moi("docx");
    let sach = g.p("sach.docx"); let ban = docx("Chỉ có chữ"); fs::write(&sach, &ban).unwrap();
    let banh = g.p("banh.docx"); fs::write(&banh, docx(r"Tính $\khongco{x}$ rồi")).unwrap();

    let o = chay(&["--kiem", sach.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(0), "{}", chu(&o));
    assert_eq!(fs::read(&sach).unwrap(), ban, "kiem khong được sửa file");

    let o = chay(&["--kiem", banh.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(1), "{}", chu(&o));

    let o = chay(&["--xem-truoc", "--json", sach.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(0), "{}", chu(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!((v["ma"].as_i64(), v["kieu"].as_str()), (Some(0), Some("nhanh")));

    let o = chay(&["--xem-truoc", "--json", banh.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(1), "{}", chu(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["ma"], 1);
    assert!(!v["canh"].as_array().unwrap().is_empty());

    let o = chay(&["--xem-truoc", "--json", g.p("khong-co.docx").to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(2), "{}", chu(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["ma"], 2);
    assert!(v["loi"].as_str().is_some());

    let ra = g.p("ra.docx");
    let o = chay(&[sach.to_str().unwrap(), "--ra", ra.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(0), "{}", chu(&o));
    assert_eq!(fs::read(&ra).unwrap(), ban);
    assert_eq!(fs::read(&sach).unwrap(), ban);
    assert!(!g.p("sach_MathType.docx").exists());
}

#[test]
fn hoan_tac_va_chan_doan() {
    let g = ThuMuc::moi("hoantac");
    let f = g.p("a.docx"); let goc = docx("Bản gốc"); let moi = docx("Bản hiện tại");
    fs::write(&f, &moi).unwrap();
    let bk = g.p("Sao lưu MathType"); fs::create_dir_all(&bk).unwrap();
    let ban = bk.join("a (2026-01-01 08h00m00).docx"); fs::write(&ban, &goc).unwrap();

    let o = chay(&["--hoan-tac", f.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(0), "{}", chu(&o));
    assert!(chu(&o).contains("Đã hoàn tác"));
    assert_eq!(fs::read(&f).unwrap(), goc);
    assert!(fs::read_dir(&bk).unwrap().count() >= 2, "phải sao lưu bản đang có trước khi khôi phục");

    let cd = g.p("chan-doan.txt"); fs::write(&cd, b"cu").unwrap();
    let o = chay(&["--chan-doan", cd.to_str().unwrap()], &g.p("local"));
    assert_eq!(o.status.code(), Some(0), "{}", chu(&o));
    let nd = fs::read_to_string(&cd).unwrap();
    assert!(nd.contains(&format!("TDE Tools v{}", env!("CARGO_PKG_VERSION"))) && nd.contains("chẩn đoán lỗi"));
}
