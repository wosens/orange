use directories::ProjectDirs;
#[cfg(windows)]
use std::ffi::CString;

extern crate chrono;
use chrono::Local;

use log::LevelFilter;
use log4rs::append::console::ConsoleAppender;
use log4rs::append::file::FileAppender;
use log4rs::config::{Appender, Config, Logger, Root};
use log4rs::encode::pattern::PatternEncoder;

pub fn subs(str: &str) -> Vec<String> {
  if let Ok(paths) = std::fs::read_dir(str) {
    return paths
      .into_iter()
      .map(|x| x.unwrap().path().to_str().unwrap().to_string())
      .collect();
  }
  vec![]
}
/// 打开文件所在位置；select_file=true 且目标是文件时（Windows）改用
/// explorer /select 打开其父目录并自动选中该文件；目录仍直接打开目录本身
pub fn open_file_path_ex(path: &str, select_file: bool) {
  let curr_path = std::path::Path::new(path);
  let is_dir = curr_path.is_dir();
  if cfg!(target_os = "windows") && select_file && !is_dir {
    std::process::Command::new("explorer")
      .args([format!("/select,{}", win_norm4explorer(path))])
      .output()
      .expect("failed to execute process");
    return;
  }
  let arg;
  if is_dir {
    arg = curr_path.to_str().unwrap();
  } else {
    arg = curr_path.parent().unwrap().to_str().unwrap();
  }

  if cfg!(target_os = "windows") {
    std::process::Command::new("explorer")
      .args([win_norm4explorer(arg)])
      .output()
      .expect("failed to execute process");
  } else if cfg!(target_os = "linux") {
    std::process::Command::new("xdg-open")
      .args([arg])
      .output()
      .expect("failed to execute process");
  } else {
    //mac os
    std::process::Command::new("open")
      .args([arg])
      .output()
      .expect("failed to execute process");
  }
}

pub fn open_file_path_in_terminal(path: &str) {
  let curr_path = std::path::Path::new(path);
  let arg;
  if curr_path.is_dir() {
    arg = curr_path.to_str().unwrap();
  } else {
    arg = curr_path.parent().unwrap().to_str().unwrap();
  }

  if cfg!(target_os = "windows") {
    //cmd /K "cd C:\Windows\"
    std::process::Command::new("cmd")
      .args([
        "/c",
        "start",
        "cmd",
        "/K",
        "pushd",
        &format!("{}", win_norm4explorer(arg)),
      ])
      .output()
      .expect("failed to execute process");
  } else if cfg!(target_os = "linux") {
    // gnome-terminal -e "bash -c command;bash"
    std::process::Command::new("gnome-terminal")
      .args(["-e", &format!("bash -c 'cd {}';bash", arg)])
      .output()
      .expect("failed to execute process");
  } else {
    //mac os
    //open -a Terminal "/Library"
    std::process::Command::new("open")
      .args(["-a", "Terminal", arg])
      .output()
      .expect("failed to execute process");
  }
}

pub fn data_dir() -> String {
  // 便携模式：数据目录放在 exe 同目录的 data/ 子文件夹；取不到 exe 路径时回退到系统数据目录
  if let Ok(exe_path) = std::env::current_exe() {
    if let Some(dir) = exe_path.parent() {
      let data_dir = dir.join("data");
      let _ = std::fs::create_dir_all(&data_dir);
      if let Some(s) = data_dir.to_str() {
        return s.to_string();
      }
    }
  }
  let project_dir = ProjectDirs::from("com", "github", "Orange").unwrap();
  project_dir.data_dir().to_str().unwrap().to_string()
}

pub fn path2name(x: String) -> String {
  norm(&x)
    .as_str()
    .split("/")
    .into_iter()
    .last()
    .map(|x| x.to_string())
    .unwrap_or("".to_string())
}
pub fn file_ext(file_name: &str) -> &str {
  if !file_name.contains(".") {
    return "";
  }
  file_name.split(".").last().unwrap_or("")
}

pub fn norm(path: &str) -> String {
  str::replace(path, "\\", "/")
}

pub fn today() -> String {
  let date = Local::now();
  date.format("%Y-%m-%d").to_string()
}

pub fn win_norm4explorer(path: &str) -> String {
  str::replace(path, "/", "\\")
}
#[cfg(windows)]
pub unsafe fn get_win32_ready_drives() -> Vec<String> {
  let mut logical_drives = Vec::with_capacity(5);
  let mut bitfield = kernel32::GetLogicalDrives();
  let mut drive = 'A';

  while bitfield != 0 {
    if bitfield & 1 == 1 {
      let strfulldl = drive.to_string() + ":/";
      let cstrfulldl = CString::new(strfulldl.clone()).unwrap();
      let x = kernel32::GetDriveTypeA(cstrfulldl.as_ptr());
      if x == 3 || x == 2 {
        logical_drives.push(strfulldl);
        // println!("drive {0} is {1}", strfdl, x);
      }
    }
    drive = std::char::from_u32((drive as u32) + 1).unwrap();
    bitfield >>= 1;
  }
  logical_drives.sort_by(|x1, x2| x2.cmp(x1));
  logical_drives
}

pub fn is_ascii_alphanumeric(raw: &str) -> bool {
  raw.chars().all(|x| x.is_ascii())
}

pub fn init_log() {
  let stdout = ConsoleAppender::builder()
    .encoder(Box::new(PatternEncoder::new("{d} - {l} -{t} - {m}{n}")))
    .build();

  let file = FileAppender::builder()
    .encoder(Box::new(PatternEncoder::new("{d} - {l} - {t} - {m}{n}")))
    .build(format!("{}/log/{}.log", data_dir(), today()))
    .unwrap();

  let config = Config::builder()
    .appender(Appender::builder().build("stdout", Box::new(stdout)))
    .appender(Appender::builder().build("file", Box::new(file)))
    .logger(
      Logger::builder()
        .appender("file")
        .appender("stdout")
        .additive(false)
        .build("app", LevelFilter::Info),
    )
    .build(Root::builder().appender("stdout").build(LevelFilter::Error))
    .unwrap();

  let _ = log4rs::init_config(config).unwrap();
}

#[cfg(windows)]
pub unsafe fn get_win32_ready_drive_nos() -> Vec<String> {
  let vec = get_win32_ready_drives();
  let mut res = vec![];
  for x in vec {
    let s = str::replace(x.as_str(), ":/", "");
    res.push(s);
  }
  res.sort();
  res
}
pub fn win_norm4exclude_path(x: String) -> String {
  let (x1, x2) = x.split_at(1);
  let mut up = x1.to_uppercase();
  up.push_str(x2);
  up.replace("//", "/")
}

#[cfg(windows)]
pub unsafe fn build_volume_path(str: &str) -> String {
  str::replace("\\\\?\\$:", "$", str)
}

/// CF_HDROP 剪贴板文件列表头（Win32 DROPFILES 结构）：pFiles 为文件列表数据的起始偏移，
/// fWide=1 表示路径为 UTF-16；windows 0.29 未暴露该结构，按 Win32 内存布局自行定义（4×i32 共 20 字节）
#[cfg(windows)]
#[repr(C)]
struct DropFilesHeader {
  p_files: u32,
  pt_x: i32,
  pt_y: i32,
  f_nc: i32,
  f_wide: i32,
}

/// 复制路径到剪贴板：同时写入 CF_HDROP 与 CF_UNICODETEXT 两种格式，
/// 资源管理器里 Ctrl+V 直接粘贴出文件/文件夹本体，记事本等粘贴出路径文本；
/// 路径写入前把索引内部的正斜杠形式（C:/dir/file）转成 Windows 反斜杠形式
#[cfg(windows)]
pub fn copy_paths_to_clipboard(paths: &[String]) -> Result<(), String> {
  use windows::Win32::Foundation::HANDLE;
  use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
  };
  use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalFree, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
  };
  use windows::Win32::System::SystemServices::{CF_HDROP, CF_UNICODETEXT};

  if paths.is_empty() {
    return Err("no paths to copy".to_string());
  }
  let win_paths: Vec<String> = paths.iter().map(|p| win_norm4explorer(p)).collect();

  unsafe {
    // 剪贴板可能被其他程序短时占用，OpenClipboard 失败时小间隔重试
    // （windows 0.29 中 HWND 为 isize 别名，无属主窗口传 0）
    let mut opened = false;
    for _ in 0..5 {
      if OpenClipboard(0).as_bool() {
        opened = true;
        break;
      }
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    if !opened {
      return Err("OpenClipboard failed".to_string());
    }
    // RAII 守卫：中途失败提前返回时也能保证 CloseClipboard
    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
      fn drop(&mut self) {
        unsafe { CloseClipboard(); }
      }
    }
    let _guard = ClipboardGuard;

    if !EmptyClipboard().as_bool() {
      return Err("EmptyClipboard failed".to_string());
    }

    // CF_HDROP：DROPFILES 头 + 各路径 UTF-16（NUL 结尾）+ 列表结尾双 NUL
    let mut wide_list: Vec<u16> = Vec::new();
    for p in &win_paths {
      wide_list.extend(p.encode_utf16());
      wide_list.push(0);
    }
    wide_list.push(0);

    let header_size = std::mem::size_of::<DropFilesHeader>();
    let hdrop_bytes = header_size + wide_list.len() * 2;
    let hdrop = GlobalAlloc(GMEM_MOVEABLE, hdrop_bytes);
    if hdrop == 0 {
      return Err("GlobalAlloc(CF_HDROP) failed".to_string());
    }
    let dst = GlobalLock(hdrop) as *mut u8;
    if dst.is_null() {
      GlobalFree(hdrop);
      return Err("GlobalLock(CF_HDROP) failed".to_string());
    }
    let header = DropFilesHeader {
      p_files: header_size as u32,
      pt_x: 0,
      pt_y: 0,
      f_nc: 0,
      f_wide: 1,
    };
    std::ptr::copy_nonoverlapping(
      &header as *const DropFilesHeader as *const u8,
      dst,
      header_size,
    );
    std::ptr::copy_nonoverlapping(
      wide_list.as_ptr() as *const u8,
      dst.add(header_size),
      wide_list.len() * 2,
    );
    GlobalUnlock(hdrop);
    if SetClipboardData(CF_HDROP, HANDLE(hdrop)).0 == 0 {
      // SetClipboardData 失败时所有权仍在本进程，需手动释放；成功后由系统接管
      GlobalFree(hdrop);
      return Err("SetClipboardData(CF_HDROP) failed".to_string());
    }

    // CF_UNICODETEXT：路径文本（CRLF 分隔 + NUL 结尾）
    let text = win_paths.join("\r\n");
    let mut text_utf16: Vec<u16> = text.encode_utf16().collect();
    text_utf16.push(0);
    let text_bytes = text_utf16.len() * 2;
    let htext = GlobalAlloc(GMEM_MOVEABLE, text_bytes);
    if htext == 0 {
      return Err("GlobalAlloc(CF_UNICODETEXT) failed".to_string());
    }
    let dst = GlobalLock(htext) as *mut u8;
    if dst.is_null() {
      GlobalFree(htext);
      return Err("GlobalLock(CF_UNICODETEXT) failed".to_string());
    }
    std::ptr::copy_nonoverlapping(text_utf16.as_ptr() as *const u8, dst, text_bytes);
    GlobalUnlock(htext);
    if SetClipboardData(CF_UNICODETEXT, HANDLE(htext)).0 == 0 {
      GlobalFree(htext);
      return Err("SetClipboardData(CF_UNICODETEXT) failed".to_string());
    }
    Ok(())
  }
}

#[cfg(not(windows))]
pub fn copy_paths_to_clipboard(_paths: &[String]) -> Result<(), String> {
  Err("copy paths not supported on this platform".to_string())
}
#[cfg(test)]
mod tests {
  use super::*;

  use convert_case::{Case, Casing};

  #[cfg(windows)]
  #[test]
  fn t1() {
    let str = "c";
    let string = unsafe { build_volume_path(str) };
    println!("{}", string);
  }
  #[test]
  fn t2() {
    println!("{}", data_dir());
  }

  #[test]
  fn t3() {
    let chines = is_ascii_alphanumeric("j dsadal");
    println!("{:?}", chines);
  }

  #[test]
  fn t4() {
    open_file_path_in_terminal("/home/jeff/CLionProjects/orange")
    // use std::process::Command;
    // Command::new("cmd")
    //     .args(&["/c", "start", "cmd"])
    //     .spawn()
    //     .unwrap();
  }

  #[test]
  fn t5() {
    let ext = file_ext("java");
    println!("{}", ext);
  }

  #[test]
  fn t6() {
    let string = "FilterFieldNamesProvidingStoredFieldsVisitor.java".to_case(Case::Title);
    println!("{}", string);
  }

  #[test]
  fn t7() {
    let _result = webbrowser::open("https://github.com/naaive/orange/releases");
  }

  #[test]
  fn t8() {
    let x = "c://".to_string();

    let string = win_norm4exclude_path(x);

    println!("{}", string);
  }

  /// 复制路径到剪贴板：验证 CF_UNICODETEXT 文本与 CF_HDROP 文件列表两种格式均写入且内容正确
  /// （GetClipboardData 要求先 OpenClipboard，读前打开、读完关闭）
  #[cfg(windows)]
  #[test]
  fn t9_copy_paths_clipboard() {
    use windows::Win32::Foundation::PWSTR;
    use windows::Win32::System::DataExchange::{
      CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::System::SystemServices::{CF_HDROP, CF_UNICODETEXT};
    use windows::Win32::UI::Shell::DragQueryFileW;

    let paths = vec![
      "C:/Windows".to_string(),
      "C:/Program Files".to_string(),
    ];
    copy_paths_to_clipboard(&paths).expect("copy_paths_to_clipboard failed");

    unsafe {
      assert!(OpenClipboard(0).as_bool(), "OpenClipboard failed in test");
      // CF_UNICODETEXT：应为反斜杠路径 CRLF 拼接
      assert!(IsClipboardFormatAvailable(CF_UNICODETEXT).as_bool());
      let h = GetClipboardData(CF_UNICODETEXT);
      assert_ne!(h.0, 0, "GetClipboardData(CF_UNICODETEXT) null");
      let p = GlobalLock(h.0) as *const u16;
      assert!(!p.is_null());
      let mut len = 0usize;
      while *p.add(len) != 0 {
        len += 1;
      }
      let text = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
      GlobalUnlock(h.0);
      assert_eq!(text, "C:\\Windows\r\nC:\\Program Files", "CF_UNICODETEXT mismatch: {}", text);

      // CF_HDROP：应可 DragQueryFile 取回两条路径
      assert!(IsClipboardFormatAvailable(CF_HDROP).as_bool());
      let hd = GetClipboardData(CF_HDROP);
      assert_ne!(hd.0, 0, "GetClipboardData(CF_HDROP) null");
      let mut buf = [0u16; 260];
      let n = DragQueryFileW(hd.0, u32::MAX, PWSTR(buf.as_mut_ptr()), buf.len() as u32);
      assert_eq!(n, 2, "CF_HDROP file count");
      let l = DragQueryFileW(hd.0, 0, PWSTR(buf.as_mut_ptr()), buf.len() as u32);
      let first = String::from_utf16_lossy(&buf[..l as usize]);
      assert_eq!(first, "C:\\Windows", "CF_HDROP first path: {}", first);
      let l = DragQueryFileW(hd.0, 1, PWSTR(buf.as_mut_ptr()), buf.len() as u32);
      let second = String::from_utf16_lossy(&buf[..l as usize]);
      assert_eq!(second, "C:\\Program Files", "CF_HDROP second path: {}", second);
      assert!(CloseClipboard().as_bool(), "CloseClipboard failed in test");
    }
  }
}
