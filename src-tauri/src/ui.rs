use crate::file_view::{FileView, SearchResult};
use crate::idx_store::IDX_STORE;
use crate::single_instance;
use log::info;

use crate::walk_metrics::WalkMatrixView;
use crate::{autostart, indexing, utils, walk_exec};

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{App, AppHandle, Manager};
use tauri::{CustomMenuItem, SystemTrayMenu, SystemTrayMenuItem};
use tauri::{SystemTray, SystemTrayEvent};
use tauri::{GlobalWindowEvent, Window, WindowEvent, Wry};
use crate::user_setting::USER_SETTING;
static mut WINDOW: Option<Window<Wry>> = None;

#[derive(Clone, serde::Serialize)]
struct Payload {
  message: String,
}

#[tauri::command]
async fn walk_metrics() -> WalkMatrixView {
  unsafe { walk_exec::get_walk_matrix() }
}

#[tauri::command]
async fn change_theme(theme: u8) {
  USER_SETTING.write().unwrap().set_theme(theme);
}

#[tauri::command]
async fn get_theme() -> u8 {
  USER_SETTING.read().unwrap().theme()
}

#[tauri::command]
async fn get_lang() -> String {
  USER_SETTING.write().unwrap().lang().to_string()
}

#[tauri::command]
async fn change_lang(lang: String, app: AppHandle<Wry>) {
  USER_SETTING.write().unwrap().set_lang(lang);
  // 托盘菜单文案跟随语言设置即时刷新
  let _ = app.tray_handle().set_menu(build_tray_menu());
}
#[tauri::command]
async fn add_exclude_path(path: String) -> u8 {
  if path.eq("/") {
    return 1;
  }
  if USER_SETTING
    .read()
    .unwrap()
    .exclude_index_path()
    .iter()
    .any(|x| x.eq(&path))
  {
    return 1;
  }

  match USER_SETTING.write().unwrap().add_exclude_index_path(path) {
    Ok(_) => 0,
    Err(_) => 1,
  }
}

#[tauri::command]
async fn get_exclude_paths() -> Vec<String> {
  USER_SETTING
    .read()
    .unwrap()
    .exclude_index_path()
    .iter()
    .map(|x| x.to_string())
    .collect()
}
#[tauri::command]
async fn remove_exclude_path(path: String) {
  USER_SETTING
    .write()
    .unwrap()
    .remove_exclude_index_path(path);
}
#[tauri::command]
async fn upgrade() {
  let _ = webbrowser::open("https://github.com/naaive/orange/releases");
}
#[tauri::command]
async fn suggest(kw: String) -> Vec<FileView> {
  info!("suggest kw :{}", kw);
  IDX_STORE.suggest(kw, 20)
}

#[tauri::command]
async fn search(mut kw: String, is_dir_opt: Option<bool>, ext_opt: Option<String>) -> SearchResult {
  info!("search kw :{}", kw);
  if kw.eq("") {
    kw = "*".to_string();
  }
  IDX_STORE.search_with_filter(kw, 100, is_dir_opt, ext_opt)
}

#[tauri::command]
async fn open_file_in_terminal(kw: String) {
  utils::open_file_path_in_terminal(kw.as_str());
}

#[tauri::command]
async fn open_file_path(kw: String, select_file: Option<bool>) {
  utils::open_file_path_ex(kw.as_str(), select_file.unwrap_or(false));
}

#[tauri::command]
async fn copy_paths(paths: Vec<String>) -> u8 {
  // 仿 add_exclude_path 返回约定：成功 0 / 失败 1；成败均记日志（成功日志用于
  // 与其他程序的剪贴板写入竞争时区分本次复制是否真正生效）
  match utils::copy_paths_to_clipboard(&paths) {
    Ok(_) => {
      info!("copy_paths ok: {} path(s)", paths.len());
      0
    }
    Err(e) => {
      info!("copy_paths failed: {}", e);
      1
    }
  }
}
#[tauri::command]
async fn reindex() {
  indexing::reindex();
}

#[tauri::command]
async fn get_autostart() -> bool {
  // 读注册表实际状态而非设置缓存：设置页展示系统真实的自启状态（外部删改注册表后也能反映）
  autostart::is_enabled()
}

#[tauri::command]
async fn change_autostart(enabled: bool) -> u8 {
  // set_autostart 内部先写注册表，成功才保存设置；失败返回 1，仿 add_exclude_path 模式
  match USER_SETTING.write().unwrap().set_autostart(enabled) {
    Ok(_) => 0,
    Err(_) => 1,
  }
}

#[tauri::command]
async fn get_start_minimized() -> bool {
  USER_SETTING.read().unwrap().start_minimized()
}

#[tauri::command]
async fn change_start_minimized(enabled: bool) {
  USER_SETTING.write().unwrap().set_start_minimized(enabled);
}

fn init_window(x: &mut App<Wry>) {
  let option = x.get_window("main");
  unsafe {
    WINDOW = option;
  }
}

const MAIN_WINDOW_LABEL: &str = "main";

/// 是否启动即隐藏：仅当「开机自启拉起（命令行带 --autostart）且启用了开机最小化选项」；手工启动不隐藏
fn should_start_hidden() -> bool {
  let autostarted = std::env::args().any(|arg| arg.eq(autostart::AUTOSTART_ARG));
  autostarted && USER_SETTING.read().unwrap().start_minimized()
}

/// 托盘菜单文案：跟随用户语言设置（中文 → 中文文案，其他 → 英文文案）
struct TrayLabels {
  show: &'static str,
  upgrade: &'static str,
  quit: &'static str,
}

const LABELS_ZH: TrayLabels = TrayLabels {
  show: "显示 Orange",
  upgrade: "升级",
  quit: "退出",
};
const LABELS_EN: TrayLabels = TrayLabels {
  show: "Show Orange",
  upgrade: "Upgrade",
  quit: "Quit",
};

lazy_static! {
  /// 托盘图标上一次左键点击时刻，用于把“双击”合并为一次切换
  static ref LAST_TRAY_LEFT_CLICK: Mutex<Option<Instant>> = Mutex::new(None);
}

fn is_zh_lang(lang: &str) -> bool {
  let lower = lang.to_lowercase();
  if lower.starts_with("zh") {
    return true;
  }
  if !lower.is_empty() && !lower.eq("default") {
    return false;
  }
  // 未显式选择语言时跟随系统语言，与前端 navigator.language 的行为一致
  system_lang_is_zh()
}

#[cfg(windows)]
fn system_lang_is_zh() -> bool {
  // LANGID 低 10 位为主语言 ID，0x04 = 中文
  unsafe { (kernel32::GetUserDefaultUILanguage() & 0x3ff) == 0x04 }
}

#[cfg(not(windows))]
fn system_lang_is_zh() -> bool {
  std::env::vars().any(|(k, v)| {
    let is_lang_var = matches!(k.as_str(), "LANG" | "LC_ALL" | "LC_MESSAGES");
    is_lang_var && v.to_lowercase().starts_with("zh")
  })
}

fn tray_labels() -> &'static TrayLabels {
  let lang = USER_SETTING.read().unwrap().lang().to_string();
  if is_zh_lang(&lang) {
    &LABELS_ZH
  } else {
    &LABELS_EN
  }
}

fn build_tray_menu() -> SystemTrayMenu {
  let labels = tray_labels();
  let show = CustomMenuItem::new("show".to_string(), labels.show);
  // let reindex = CustomMenuItem::new("reindex".to_string(), "Reindex");
  let upgrade = CustomMenuItem::new("upgrade".to_string(), labels.upgrade);
  let quit = CustomMenuItem::new("quit".to_string(), labels.quit);
  SystemTrayMenu::new()
    .add_item(show)
    .add_item(upgrade)
    // .add_item(reindex)
    .add_native_item(SystemTrayMenuItem::Separator)
    .add_item(quit)
}

fn main_window(app: &AppHandle<Wry>) -> Option<Window<Wry>> {
  app.get_window(MAIN_WINDOW_LABEL)
}

/// 显示主窗口：取消最小化 → 显示 → 置前聚焦 → 通知前端激活搜索框
fn show_main_window(window: &Window<Wry>) {
  let _ = window.unminimize();
  let _ = window.show();
  let _ = window.set_focus();
  // 告知前端窗口已显示，前端把焦点落到搜索输入框，用户可直接输入
  let _ = window.emit(
    "window-shown",
    Payload {
      message: "".to_string(),
    },
  );
}

#[cfg(windows)]
fn double_click_interval() -> Duration {
  #[link(name = "user32")]
  extern "system" {
    fn GetDoubleClickTime() -> u32;
  }
  unsafe { Duration::from_millis(GetDoubleClickTime() as u64) }
}

#[cfg(not(windows))]
fn double_click_interval() -> Duration {
  Duration::from_millis(500)
}

/// 左键点击托盘图标：显示 ⇄ 隐藏主窗口
/// Windows 下托盘窗口无 CS_DBLCLKS，双击会连发两次 LeftClick，故间隔内的第二次点击忽略，避免相互抵消
fn toggle_main_window(window: &Window<Wry>) {
  let now = Instant::now();
  {
    let mut last = LAST_TRAY_LEFT_CLICK.lock().unwrap();
    if let Some(t) = *last {
      if now.duration_since(t) < double_click_interval() {
        info!("tray left click ignored (within double-click interval)");
        return;
      }
    }
    *last = Some(now);
  }
  let visible = window.is_visible().unwrap_or(false);
  let action = if visible { "hide" } else { "show" };
  info!("tray left click: main window visible={} -> {}", visible, action);
  if visible {
    let _ = window.hide();
  } else {
    show_main_window(window);
  }
}

fn handle_tray_event(app: &AppHandle<Wry>, event: SystemTrayEvent) {
  match event {
    SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
      "quit" => {
        info!("tray menu: quit");
        // 不能在托盘事件回调里直接 exit：runtime 持有 listeners 锁期间再次进入会死锁（tauri-runtime-wry 0.3.3），
        // 故延后到回调返回后再退出
        let handle = app.clone();
        std::thread::spawn(move || handle.exit(0));
      }
      "show" => {
        info!("tray menu: show main window");
        if let Some(window) = main_window(app) {
          show_main_window(&window);
        }
      }
      "reindex" => {
        unsafe {
          let _ = WINDOW.clone().unwrap().emit(
            "reindex",
            Payload {
              message: "".to_string(),
            },
          );
        }
        indexing::reindex();
      }
      "upgrade" => {
        let _ = webbrowser::open("https://github.com/naaive/orange/releases");
      }
      _ => {}
    },
    SystemTrayEvent::LeftClick { .. } => {
      if let Some(window) = main_window(app) {
        toggle_main_window(&window);
      }
    }
    _ => {}
  }
}

/// 点击标题栏关闭按钮：不销毁窗口，仅隐藏到托盘（真正退出走托盘菜单“退出”）
fn handle_window_event(event: GlobalWindowEvent<Wry>) {
  if let WindowEvent::CloseRequested { signal_tx, .. } = event.event() {
    info!("close requested: label={}", event.window().label());
    if event.window().label().eq(MAIN_WINDOW_LABEL) {
      let _ = signal_tx.send(true);
      let _ = event.window().hide();
      info!("main window hidden to tray");
    }
  }
}

fn build_tray() -> SystemTray {
  SystemTray::new().with_menu(build_tray_menu())
}

pub fn show() {
  let start_hidden = should_start_hidden();
  if start_hidden {
    info!("autostart with minimize: start hidden to tray");
  }
  tauri::Builder::default()
    .setup(move |x| {
      init_window(x);
      // 标题栏带版本号：产品名与版本取自 tauri.conf.json 的 package，与设置页/关于对话框同源
      if let Some(window) = x.get_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_title(&format!("{} v{}", x.package_info().name, x.package_info().version));
      }
      // tauri.conf.json 里窗口 visible:false；除「开机自启 + 最小化」外，这里主动显示主窗口
      if !start_hidden {
        if let Some(window) = x.get_window(MAIN_WINDOW_LABEL) {
          let _ = window.show();
        }
      }
      // 监听第二实例的“显示主窗口”请求（首实例可能隐藏在托盘）
      let app_handle = x.app_handle().clone();
      single_instance::spawn_show_listener(move || {
        if let Some(window) = main_window(&app_handle) {
          show_main_window(&window);
        }
      });
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      open_file_path,
      open_file_in_terminal,
      copy_paths,
      search,
      suggest,
      walk_metrics,
      change_theme,
      get_theme,
      upgrade,
      remove_exclude_path,
      add_exclude_path,
      change_lang,
      get_lang,
      reindex,
      get_exclude_paths,
      get_autostart,
      change_autostart,
      get_start_minimized,
      change_start_minimized
    ])
    .system_tray(build_tray())
    .on_system_tray_event(|app, event| handle_tray_event(app, event))
    .on_window_event(handle_window_event)
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
