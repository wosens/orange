#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

mod autostart;
mod file_doc;
mod file_view;
mod fs_watcher;
mod idx_store;
mod indexing;
mod kv_store;
mod single_instance;
mod ui;
mod user_setting;
#[cfg(windows)]
mod usn_journal_watcher;
mod utils;
mod walk_exec;
mod walk_metrics;
mod watch_exec;
#[macro_use]
extern crate lazy_static;

fn main() {
  utils::init_log();
  // 同一份数据目录只允许一个实例：旧实例隐藏在托盘时，后续启动会因索引/配置库文件锁冲突而搜索失效
  if !single_instance::ensure_single_instance() {
    return;
  }
  indexing::run();
  ui::show();
}
