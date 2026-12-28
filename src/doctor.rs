//! Lệnh `--doctor`: kiểm tra nhanh vì sao không gõ được tiếng Việt trong cửa sổ MathType.
//! Không sửa gì trừ việc thử khởi động `--go-viet` khi Word đang mở mà tiến trình ẩn chưa chạy.
use crate::{goviet, nhatky, nut, paths, viet};
use std::{fs, path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, LPARAM}, Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY}, System::Threading::*, UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible}};

fn exe_cai() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\MT Nhanh\MT-Nhanh.exe")) }
fn elev_pid(p: u32) -> Option<bool> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p); if h.is_null() { return None; }
        let mut tok = std::ptr::null_mut(); if OpenProcessToken(h, TOKEN_QUERY, &mut tok) == 0 { CloseHandle(h); return None; }
        let mut e = TOKEN_ELEVATION::default(); let mut n = 0u32;
        let ok = GetTokenInformation(tok, TokenElevation, &mut e as *mut _ as *mut _, std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut n) != 0;
        CloseHandle(tok); CloseHandle(h); ok.then_some(e.TokenIsElevated != 0)
    }
}
fn bo_go() -> Vec<(String, u32)> {
    let mut v = vec![];
    for ten in ["UnikeyNT.exe", "Unikey.exe", "Unikey64.exe", "EVKey.exe", "VietKey.exe", "vietkey.exe"] { for p in pid_bang_ten(ten) { v.push((ten.to_string(), p)); } }
    v
}
fn kiem_quyen(d: &mut Vec<String>, gov: Option<u32>) -> bool {
    let cur = elev_pid(std::process::id());
    let mut ds = vec![("TDE Tools".to_string(), cur)];
    if let Some(p) = gov { ds.push(("TDEGoViet".into(), elev_pid(p))); }
    if let Some(p) = pid_bang_ten("winword.exe").first() { ds.push(("Word".into(), elev_pid(*p))); }
    if let Some(p) = pid_bang_ten("MathType.exe").first() { ds.push(("MathType".into(), elev_pid(*p))); }
    let mo = |x: Option<bool>| match x { Some(true) => "quản trị", Some(false) => "thường", None => "không rõ" };
    d.push(format!("[THÔNG TIN] Quyền tiến trình: {}", ds.iter().map(|(n, e)| format!("{n} {}", mo(*e))).collect::<Vec<_>>().join(", ")));
    let lech: Vec<_> = ds.iter().filter(|(n, e)| n != "TDE Tools" && e.is_some() && cur.is_some() && *e != cur).collect();
    let mut loi = false;
    if !lech.is_empty() { loi = true; d.push(format!("[LỖI] Lệch quyền quản trị giữa TDE Tools ({}) và {}: Windows chặn gửi phím/clipboard; hãy chạy Word/MathType/TDE Tools cùng quyền", mo(cur), lech.iter().map(|(n, e)| format!("{n} {}", mo(*e))).collect::<Vec<_>>().join(", "))); }
    let bo = bo_go();
    if bo.is_empty() { d.push("[CẢNH BÁO] Không thấy Unikey/EVKey/VietKey đang chạy; kiểm tra bộ gõ tiếng Việt (bỏ qua nếu dùng bộ gõ khác)".into()); }
    else { d.push(format!("[OK] Bộ gõ đang chạy: {}", bo.iter().map(|(n, p)| format!("{n} (PID {p})")).collect::<Vec<_>>().join(", "))); }
    loi
}
fn trang_thai_go_viet(d: &mut Vec<String>, pid: u32) -> bool {
    let Some(g) = paths::du_lieu() else { return false };
    let Ok(t) = fs::read_to_string(g.join("go-viet.txt")) else { d.push("[CẢNH BÁO] Chưa có go-viet.txt (bản cũ hoặc tiến trình chưa kịp ghi trạng thái)".into()); return false; };
    if !t.lines().any(|l| l == format!("pid={pid}")) { d.push("[CẢNH BÁO] File go-viet.txt không khớp PID TDEGoViet đang chạy (file cũ)".into()); return false; }
    d.push("--- Trạng thái TDEGoViet ---".into()); for l in t.lines() { d.push(format!("  {l}")); }
    let lay = |k: &str| t.lines().find_map(|l| l.strip_prefix(&format!("{k}="))).unwrap_or("");
    let so = |k: &str| lay(k).parse::<u32>().unwrap_or(0);
    let mut loi = false;
    if lay("moc_da_bat") != "1" { loi = true; d.push("[LỖI] TDEGoViet chưa từng bật được móc bàn phím (moc_da_bat khác 1): xem moc_loi/nhật ký".into()); }
    if so("moc_loi") != 0 { loi = true; d.push(format!("[LỖI] TDEGoViet không đặt được móc phím (mã {})", so("moc_loi"))); }
    if so("phim_trong_mt") == 0 { d.push("[THÔNG TIN] TDEGoViet chưa nhận phím nào khi MathType ở trước: hãy click vào MathType, gõ thử vài chữ rồi chạy lại doctor".into()); }
    else if so("vk_packet") == 0 { loi = true; d.push("[LỖI] Có phím vào MathType nhưng không thấy VK_PACKET của bộ gõ tiếng Việt: kiểm tra Unikey/EVKey đang bật tiếng Việt/Unicode hoặc bộ gõ khác".into()); }
    else if so("ky_tu_viet") == 0 { loi = true; d.push("[CẢNH BÁO] Có VK_PACKET nhưng không nhận ra ký tự tiếng Việt nào (bộ gõ đang tắt tiếng Việt hoặc gửi kiểu khác)".into()); }
    else if so("dan_loi") > 0 { loi = true; d.push(format!("[LỖI] Có {} lần dán ký tự Việt thất bại (dan_loi): kiểm tra clipboard/quyền/MathType bận", so("dan_loi"))); }
    else if so("dan_ok") > 0 { d.push("[OK] TDEGoViet đã dán thành công ký tự Việt; nếu MathType vẫn không hiện đúng, gửi file này để xem tiếp".into()); }
    loi
}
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
    let gov_pid = goviet::dang_chay_pid();
    co_van_de |= kiem_quyen(&mut d, gov_pid);
    if let Some(pid) = gov_pid { co_van_de |= trang_thai_go_viet(&mut d, pid); }
    them_nhat_ky(&mut d);
    if let Some(g) = paths::du_lieu() {
        let _ = fs::create_dir_all(&g); let p = g.join("doctor.txt");
        if fs::write(&p, format!("{}\n", d.join("\n"))).is_ok() { d.push(format!("Đã lưu kết quả: {}", p.display())); }
    }
    d.push(if co_van_de { "KẾT LUẬN: Có vấn đề cần xử lý theo các dòng LỖI/CẢNH BÁO ở trên (file đã lưu để gửi kèm)." } else { "KẾT LUẬN: Các bước kiểm tra đều đạt." }.into());
    for l in &d { println!("{l}"); }
    i32::from(co_van_de)
}
