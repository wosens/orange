//! 单实例保护（Windows）
//!
//! 背景：Orange 数据目录（exe 同目录 data/）里的 tantivy 索引与 sled conf 库
//! 都带进程级文件锁。若旧实例隐藏在托盘仍在运行，新启动的实例会在初始化
//! IDX_STORE / CONF_STORE 时拿锁失败而 panic，表现为搜索完全失效。
//!
//! 方案：以数据目录派生命名互斥体，保证同一份数据目录同时只有一个进程；
//! 第二个实例启动时通过命名事件通知首实例把主窗口显示出来，随后自行退出。

use crate::utils;
use log::{error, info};
use std::hash::{Hash, Hasher};

#[cfg(windows)]
use std::ffi::CString;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
mod win {
  // kernel32 原生函数：与 ui.rs 中 GetDoubleClickTime 相同的声明方式，不新增依赖
  #[link(name = "kernel32")]
  extern "system" {
    pub fn CreateMutexA(
      mutex_attributes: *mut u8,
      initial_owner: i32,
      name: *const i8,
    ) -> *mut u8;
    pub fn CreateEventA(
      event_attributes: *mut u8,
      manual_reset: i32,
      initial_state: i32,
      name: *const i8,
    ) -> *mut u8;
    pub fn OpenEventA(desired_access: u32, inherit_handle: i32, name: *const i8) -> *mut u8;
    pub fn SetEvent(event: *mut u8) -> i32;
    pub fn WaitForSingleObject(handle: *mut u8, milliseconds: u32) -> u32;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(handle: *mut u8) -> i32;
  }
}

#[cfg(windows)]
const ERROR_ALREADY_EXISTS: u32 = 183;
#[cfg(windows)]
const WAIT_OBJECT_0: u32 = 0;
#[cfg(windows)]
const INFINITE: u32 = 0xFFFF_FFFF;
#[cfg(windows)]
const EVENT_MODIFY_STATE: u32 = 0x0002;
/// 第二个实例等待首实例创建“显示窗口”事件的最长时间（毫秒）
#[cfg(windows)]
const SHOW_EVENT_WAIT_MS: u64 = 3000;

/// 以数据目录派生内核对象名：同一份 exe/data 的实例互相同类；不同目录互不影响
fn object_name(prefix: &str) -> String {
  let mut hasher = std::collections::hash_map::DefaultHasher::new();
  utils::data_dir().hash(&mut hasher);
  format!("{}{:016x}", prefix, hasher.finish())
}

/// 首实例返回 true；若同数据目录已有实例在运行，则通知对方显示主窗口并返回 false（调用方应直接退出）
pub fn ensure_single_instance() -> bool {
  #[cfg(windows)]
  {
    // 对象名只含前缀 + 十六进制哈希，不可能嵌入 NUL
    let name = CString::new(object_name("Orange_Mutex_")).unwrap();
    unsafe {
      let handle = win::CreateMutexA(std::ptr::null_mut(), 0, name.as_ptr());
      if handle.is_null() {
        // 创建失败（极少见）：放行，退化为原有多进程行为
        error!("CreateMutexA failed: {}", win::GetLastError());
        return true;
      }
      if win::GetLastError() == ERROR_ALREADY_EXISTS {
        win::CloseHandle(handle);
        info!("another instance is running, signaling it to show");
        signal_first_instance();
        return false;
      }
      // 故意不关闭句柄：句柄存活期即互斥期，进程退出时由系统回收
    }
  }
  true
}

/// 通知首实例显示主窗口：轮询等待其创建命名事件（最多 SHOW_EVENT_WAIT_MS 毫秒）
#[cfg(windows)]
fn signal_first_instance() {
  let name = CString::new(object_name("Orange_Show_")).unwrap();
  let deadline = Instant::now() + Duration::from_millis(SHOW_EVENT_WAIT_MS);
  loop {
    unsafe {
      let event = win::OpenEventA(EVENT_MODIFY_STATE, 0, name.as_ptr());
      if !event.is_null() {
        win::SetEvent(event);
        win::CloseHandle(event);
        return;
      }
    }
    if Instant::now() >= deadline {
      error!("first instance did not create show event in time");
      return;
    }
    std::thread::sleep(Duration::from_millis(50));
  }
}

/// 首实例注册“显示主窗口”监听：第二实例触发事件时执行 on_show 回调
pub fn spawn_show_listener<F>(on_show: F)
where
  F: Fn() + Send + 'static,
{
  #[cfg(windows)]
  {
    let name = CString::new(object_name("Orange_Show_")).unwrap();
    unsafe {
      // 自动复位、初始无信号；仅首实例会走到这里（第二实例已提前退出）
      let event = win::CreateEventA(std::ptr::null_mut(), 0, 0, name.as_ptr());
      if event.is_null() {
        error!("CreateEventA failed: {}", win::GetLastError());
        return;
      }
      // 句柄转 usize 过线程边界（裸指针非 Send；事件句柄可安全跨线程使用）
      let event_raw = event as usize;
      std::thread::spawn(move || loop {
        let event = event_raw as *mut u8;
        if win::WaitForSingleObject(event, INFINITE) == WAIT_OBJECT_0 {
          info!("show requested by another instance");
          on_show();
        } else {
          // 等待异常（如句柄失效）：退出监听线程，避免空转
          error!("WaitForSingleObject failed: {}", win::GetLastError());
          return;
        }
      });
    }
  }
  #[cfg(not(windows))]
  {
    let _ = on_show;
  }
}
