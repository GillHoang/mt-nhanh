//! Hop thoai thong bao dung chung: tach khoi `cuaso` de bo cai/updater khong phai import UI chinh.
use crate::{paths::{TAC_GIA, TEN}, taicho::w};
use std::ptr::null;
use windows_sys::Win32::{Foundation::*, UI::{Controls::*, Shell::*, WindowsAndMessaging::*}};

pub fn mo_fb() { unsafe { ShellExecuteW(std::ptr::null_mut(), w("open").as_ptr(), w(crate::paths::BAO_LOI).as_ptr(), null(), null(), SW_SHOWNORMAL); } }
unsafe extern "system" fn bam_link(_: HWND, m: u32, _: WPARAM, _: LPARAM, _: isize) -> i32 { if m == TDN_HYPERLINK_CLICKED as u32 { mo_fb() } 0 }
pub fn hoi_chung(s: &str, k: u32) -> i32 { unsafe { MessageBoxW(std::ptr::null_mut(), w(s).as_ptr(), w(TEN).as_ptr(), k | MB_SETFOREGROUND) } }
pub fn bao(s: &str, loi: bool) { unsafe { MessageBoxW(std::ptr::null_mut(), w(s).as_ptr(), w(TEN).as_ptr(), MB_SETFOREGROUND | if loi { MB_ICONERROR } else { MB_ICONINFORMATION }); } }
/// Hop thoai cai dat co o danh dau. None: khong cai
pub fn hoi_cai(tua: &str, s: &str, o: &str, tich: bool) -> Option<bool> {
    let (t, a, b, c) = (w(TEN), w(tua), w(s), w(o)); let cai = w("Cài đặt"); let chan = w(&format!("Tác giả: {TAC_GIA}. <a href=\"fb\">Báo lỗi qua Facebook</a>")); let nut = [TASKDIALOG_BUTTON { nButtonID: 100, pszButtonText: cai.as_ptr() }]; let (mut n, mut v) = (0, 0);
    let mut d: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    d.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32; d.pszFooter = chan.as_ptr(); d.pfCallback = Some(bam_link); d.dwFlags = TDF_ENABLE_HYPERLINKS | TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT | if tich { TDF_VERIFICATION_FLAG_CHECKED } else { 0 }; d.dwCommonButtons = TDCBF_CANCEL_BUTTON;
    d.pszWindowTitle = t.as_ptr(); d.pszMainInstruction = a.as_ptr(); d.pszContent = b.as_ptr(); d.pszVerificationText = c.as_ptr(); d.cButtons = 1; d.pButtons = nut.as_ptr(); d.nDefaultButton = 100;
    if unsafe { TaskDialogIndirect(&d, &mut n, std::ptr::null_mut(), &mut v) } < 0 { return (hoi_chung(&format!("{tua}\n\n{s}"), MB_YESNO | MB_ICONQUESTION) == IDYES).then_some(tich); }
    (n == 100).then_some(v != 0)
}
