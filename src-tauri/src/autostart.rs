//! 开机自启（Windows 实现）：写/删/查 HKCU Run 注册表项，
//! 值名 Orange，数据为 `"exe绝对路径" --autostart`；非 Windows 平台暂不支持

pub const AUTOSTART_ARG: &str = "--autostart";

#[cfg(windows)]
mod imp {
  use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
  use winreg::RegKey;

  const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
  const VALUE_NAME: &str = "Orange";

  pub fn set_enabled(enabled: bool) -> std::io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkcu.open_subkey_with_flags(RUN_KEY_PATH, KEY_READ | KEY_WRITE)?;
    if enabled {
      let exe_path = std::env::current_exe()?;
      let value = format!("\"{}\" {}", exe_path.to_string_lossy(), super::AUTOSTART_ARG);
      run_key.set_value(VALUE_NAME, &value)
    } else {
      // 值本就不存在时删除报 NotFound，视为已关闭
      run_key.delete_value(VALUE_NAME).or_else(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(e),
      })
    }
  }

  pub fn is_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu
      .open_subkey_with_flags(RUN_KEY_PATH, KEY_READ)
      .map(|k| k.get_value::<String, _>(VALUE_NAME).is_ok())
      .unwrap_or(false)
  }
}

#[cfg(not(windows))]
mod imp {
  pub fn set_enabled(_enabled: bool) -> std::io::Result<()> {
    Err(std::io::Error::new(
      std::io::ErrorKind::Other,
      "autostart not supported on this platform",
    ))
  }

  pub fn is_enabled() -> bool {
    false
  }
}

pub fn set_enabled(enabled: bool) -> std::io::Result<()> {
  imp::set_enabled(enabled)
}

pub fn is_enabled() -> bool {
  imp::is_enabled()
}

#[cfg(all(test, windows))]
mod tests {
  use super::*;

  #[test]
  fn t_run_key_write_remove() {
    // 真实写 HKCU Run 键再删除，验证生产代码同一条路径
    assert!(set_enabled(true).is_ok());
    assert!(is_enabled());
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let run_key = hkcu
      .open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Run", winreg::enums::KEY_READ)
      .unwrap();
    let value: String = run_key.get_value("Orange").unwrap();
    assert!(value.starts_with('"'), "value={}", value);
    assert!(value.ends_with("--autostart"), "value={}", value);
    assert!(set_enabled(false).is_ok());
    assert!(!is_enabled());
  }
}
