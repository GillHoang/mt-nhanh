//! Lệnh `--doctor`: kiểm tra nhanh vì sao không gõ được tiếng Việt trong cửa sổ MathType.
//! Không sửa gì trừ việc thử khởi động `--go-viet` khi Word đang mở mà tiến trình ẩn chưa chạy.
use crate::{goviet, nhatky, nut, paths, viet};
use std::{fs, path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, LPARAM}, System::Threading::*, UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible}};

fn exe_cai() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\MT Nhanh\MT-Nhanh.exe")) }
fn pid_bang_ten(ten: &str) -> Vec<u32> {
    use windows_sys::Win32::{Foundation::CloseHandle as Dong, System::Diagnostics::ToolHelp::*};
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); if s == INVALID_HANDLE_VALUE { return vec![]; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed(); e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32; let mut co = Process32FirstW(s, &mut e); let mut v = vec![];
        while co != 0 { if String::from_utf16_lossy(&e.szExeFile).split('\0').next().unwrap_or("").eq_ignore_ascii_case(ten) { v.push(e.th32ProcessID); } co = Process32NextW(s, &mut e); }
        Dong(s); v
    }
}
fn duong_pid(p: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p); if h.is_null() { return None; }
        let mut b = [0u16; 1024]; let mut n = b.len() as u32; let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, b.as_mut_ptr(), &mut n) != 0; CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
}
struct Ctx<'a> { pids: &'a [u32], lop: Vec<String> }
unsafe extern "system" fn xem_cua_so(h: HWND, l: LPARAM) -> i32 {
    let c = &mut *(l as *mut Ctx);
    if IsWindowVisible(h) == 0 { return 1; }
    let mut p = 0; GetWindowThreadProcessId(h, &mut p);
    if c.pids.contains(&p) { let mut b = [0u16; 128]; let n = GetClassNameW(h, b.as_mut_ptr(), 128); let s = String::from_utf16_lossy(&b[..n.max(0) as usize]); if !s.is_empty() && !c.lop.contains(&s) { c.lop.push(s); } }
    1
}
fn lop_cua_so(pids: &[u32]) -> Vec<String> { let mut c = Ctx { pids, lop: vec![] }; unsafe { EnumWindows(Some(xem_cua_so), &mut c as *mut _ as LPARAM); } c.lop }
fn lop_truoc() -> String { unsafe { let h = GetForegroundWindow(); let mut b = [0u16; 128]; let n = GetClassNameW(h, b.as_mut_ptr(), 128); String::from_utf16_lossy(&b[..n.max(0) as usize]) } }
fn font_files() -> Vec<String> {
    let Some(g) = std::env::var_os("LOCALAPPDATA").map(|x| PathBuf::from(x).join(r"Microsoft\Windows\Fonts")) else { return vec![] };
    let mut v: Vec<String> = fs::read_dir(g).into_iter().flatten().flatten().filter_map(|x| { let t = x.file_name().to_string_lossy().into_owned(); t.starts_with("MTNhanh").then_some(t) }).collect(); v.sort(); v
}
fn thu_go_viet(exe: &Path) -> Result<u32, Option<i32>> {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new(exe).arg("--go-viet").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|_| None)?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(1500) {
        if let Some(p) = goviet::dang_chay_pid() { return Ok(p); }
        if let Ok(Some(st)) = c.try_wait() { return Err(st.code()); }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = c.kill(); let _ = c.wait(); Err(None)
}
fn dong(d: &mut Vec<String>, ok: bool, s: String) { d.push(format!("[{}] {s}", if ok { "OK" } else { "LỖI" })); }

fn kiem_nut(d: &mut Vec<String>, exe: Option<&Path>) -> bool {
    let mut loi = false;
    match nut::cho_cai() {
        Ok(g) => {
            let f = g.join(nut::TEN);
            if f.is_file() {
                let khop = exe.is_some_and(|e| nut::giong(&f, e)); if !khop { loi = true; }
                let nn = fs::metadata(&f).map_or(0, |m| m.len());
                dong(d, khop, format!("File nút Word: {} ({} byte) - {}", f.display(), nn, if khop { "khớp exe hiện tại" } else { "KHÔNG khớp exe hiện tại; đóng Word rồi mở TDE Tools một lần để tạo lại" }));
            } else { loi = true; d.push(format!("[LỖI] Thiếu file nút Word: {}; đóng Word rồi mở TDE Tools một lần để tạo lại", f.display())); }
        }
        Err(e) => { loi = true; d.push(format!("[LỖI] Không tìm thấy thư mục nút Word: {e}")); }
    }
    let bo = nut::dem_disabled(); if bo > 0 { loi = true; }
    dong(d, bo == 0, format!("Word DisabledItems chứa MT Nhanh.dotm: {bo}"));
    loi
}
fn kiem_font_moc(d: &mut Vec<String>) -> bool {
    let mut loi = false;
    let (cf, cm) = (viet::co_font(), viet::co_mong()); if !(cf && cm) { loi = true; }
    dong(d, cf && cm, format!("Font tiếng Việt cho MathType: chữ thường {}, chữ mạnh {}; tệp: {}", if cf { "có" } else { "KHÔNG" }, if cm { "có" } else { "KHÔNG" }, font_files().join(", ")));
    match goviet::kiem_hook() {
        Ok(()) => d.push("[OK] Có thể đặt móc bàn phím toàn cục (thử đặt rồi gỡ ngay)".into()),
        Err(ma) => { loi = true; d.push(format!("[LỖI] Không đặt được móc bàn phím thử nghiệm (mã {ma}): kiểm tra phần mềm diệt virus/quyền chạy")); }
    }
    loi
}
fn kiem_mathtype(d: &mut Vec<String>) -> bool {
    let mt = pid_bang_ten("MathType.exe");
    if mt.is_empty() { d.push("[CẢNH BÁO] MathType chưa chạy: mở MathType rồi chạy lại doctor để kiểm tra lớp cửa sổ".into()); return false; }
    let lop = lop_cua_so(&mt);
    if lop.is_empty() { d.push(format!("[THÔNG TIN] MathType đang chạy nền ({} tiến trình) nhưng chưa có cửa sổ hiển thị; mở cửa sổ MathType rồi chạy lại doctor", mt.len())); return false; }
    let dung = lop.iter().any(|x| x == "EQNWINCLASS"); if !dung { dong(d, false, format!("Cửa sổ MathType ({} tiến trình): lớp {:?} - không thấy lớp EQNWINCLASS nên gõ Việt không nhận ra MathType", mt.len(), lop)); return true; }
    dong(d, true, format!("Cửa sổ MathType ({} tiến trình): lớp {:?}", mt.len(), lop)); false
}
fn kiem_goviet(d: &mut Vec<String>, exe: Option<&Path>, word: bool) -> bool {
    let fg = lop_truoc(); d.push(format!("[THÔNG TIN] Cửa sổ đang ở trước: {}", if fg.is_empty() { "(không rõ)" } else { &fg }));
    if let Some(pid) = goviet::dang_chay_pid() {
        let duong = duong_pid(pid); let khop = duong.as_deref().is_some_and(|p| exe.is_some_and(|e| p.eq_ignore_ascii_case(&e.to_string_lossy())));
        d.push(format!("[OK] Tiến trình ẩn TDEGoViet đang chạy: PID {pid}, {}", duong.unwrap_or_else(|| "không đọc được đường dẫn".into())));
        if !khop { d.push("[CẢNH BÁO] TDEGoViet đang chạy từ bản cũ/đường dẫn khác bản cài hiện tại".into()); return true; }
        return false;
    }
    d.push("[CẢNH BÁO] Không thấy cửa sổ ẩn TDEGoViet (móc gõ Việt chưa chạy)".into());
    if !word { d.push("[THÔNG TIN] Word chưa mở nên chưa thử tự khởi động --go-viet; hãy mở Word + MathType rồi chạy lại doctor".into()); return true; }
    let chon = exe.map(Path::to_path_buf).or_else(|| std::env::current_exe().ok());
    let Some(e) = chon else { return true };
    match thu_go_viet(&e) {
        Ok(pid) => { d.push(format!("[OK] Đã chạy thử {} --go-viet: cửa sổ ẩn đã lên (PID {pid}) - lỗi nằm ở Word không gọi macro onLoad/template cũ; giờ thử gõ lại trong MathType", e.display())); true }
        Err(ma) => { d.push(format!("[LỖI] Chạy thử {} --go-viet thất bại{}; xem dòng nhật ký bên dưới", e.display(), ma.map_or_else(|| " (không thấy tiến trình/cửa sổ)".into(), |x| format!(" (mã thoát {x})")))); true }
    }
}
fn them_nhat_ky(d: &mut Vec<String>) {
    let log = nhatky::doc_cuoi(400);
    let mut v: Vec<&str> = log.lines().filter(|l| ["gõ Việt", "nút Word", "font tiếng Việt", "dotm"].iter().any(|k| l.contains(k))).collect();
    v = v.iter().rev().take(10).copied().collect::<Vec<_>>(); v.reverse();
    if !v.is_empty() { d.push("--- Nhật ký liên quan (cuối) ---".into()); for l in v { d.push(format!("  {l}")); } }
}

/// Chạy bộ kiểm tra, in ra màn hình và lưu `%LOCALAPPDATA%\MTNhanh\doctor.txt`
pub fn chay() -> i32 {
    let mut d = vec![]; let mut co_van_de = false;
    let env = crate::chandoan::Env::that("doctor".into(), crate::vi_tri_sap());
    d.push("TDE TOOLS - KIỂM TRA GÕ TIẾNG VIỆT TRONG MATHTYPE".into());
    d.push(format!("Phiên bản: {} | {} | Word: {} | MathType: {}", crate::caidat::BAN, env.windows, env.word, env.mathtype));
    let exe = exe_cai();
    if let Some(e) = &exe { let co = e.is_file(); co_van_de |= !co; dong(&mut d, co, format!("Bản cài: {}", e.display())); }
    else { co_van_de = true; d.push("[LỖI] Không thấy LOCALAPPDATA để xác định TDE Tools đã cài".into()); }
    co_van_de |= kiem_nut(&mut d, exe.as_deref());
    let word = nut::word_dang_chay(); d.push(format!("[THÔNG TIN] Word đang chạy: {}", if word { "có" } else { "không" }));
    co_van_de |= kiem_font_moc(&mut d);
    co_van_de |= kiem_mathtype(&mut d);
    co_van_de |= kiem_goviet(&mut d, exe.as_deref(), word);
    them_nhat_ky(&mut d);
    if let Some(g) = paths::du_lieu() {
        let _ = fs::create_dir_all(&g); let p = g.join("doctor.txt");
        if fs::write(&p, format!("{}\n", d.join("\n"))).is_ok() { d.push(format!("Đã lưu kết quả: {}", p.display())); }
    }
    d.push(if co_van_de { "KẾT LUẬN: Có vấn đề cần xử lý theo các dòng LỖI/CẢNH BÁO ở trên (file đã lưu để gửi kèm)." } else { "KẾT LUẬN: Các bước kiểm tra đều đạt." }.into());
    for l in &d { println!("{l}"); }
    i32::from(co_van_de)
}
