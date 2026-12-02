use serde::{Deserialize, Serialize};
use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::core::PWSTR;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Language {
  #[serde(rename = "zh-CN")]
  Chinese,
  #[serde(rename = "en")]
  English,
}

impl Language {
  pub fn system_display_language() -> Self {
    let mut count = 0;
    let mut size = 0;
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut size) }
      .is_err()
    {
      return Self::English;
    }

    let mut languages = vec![0; size as usize];
    if unsafe {
      GetUserPreferredUILanguages(
        MUI_LANGUAGE_NAME,
        &mut count,
        Some(PWSTR(languages.as_mut_ptr())),
        &mut size,
      )
    }
    .is_err()
    {
      return Self::English;
    }

    Self::from_display_languages(&languages)
  }

  fn from_display_languages(languages: &[u16]) -> Self {
    let first = languages
      .split(|&unit| unit == 0)
      .next()
      .unwrap_or_default();
    let locale = String::from_utf16_lossy(first);
    if locale
      .split('-')
      .next()
      .is_some_and(|code| code.eq_ignore_ascii_case("zh"))
    {
      Self::Chinese
    } else {
      Self::English
    }
  }

  pub fn text(self, chinese: &'static str, english: &'static str) -> &'static str {
    match self {
      Self::Chinese => chinese,
      Self::English => english,
    }
  }

  pub fn other(self) -> Self {
    match self {
      Self::Chinese => Self::English,
      Self::English => Self::Chinese,
    }
  }

  pub fn apply_to_components(self) {
    gpui_kit::component::set_locale(self.text("zh-CN", "en"));
  }

  pub fn unknown_app(self) -> &'static str {
    self.text("未知应用", "Unknown app")
  }

  pub fn app_count(self, count: usize) -> String {
    match self {
      Self::Chinese => format!("{count} 个应用"),
      Self::English if count == 1 => "1 app".to_string(),
      Self::English => format!("{count} apps"),
    }
  }

  pub fn session_count(self, count: usize) -> String {
    match self {
      Self::Chinese => format!("{count} 个音频会话"),
      Self::English if count == 1 => "1 audio session".to_string(),
      Self::English => format!("{count} audio sessions"),
    }
  }

  pub fn process_count(self, count: usize) -> String {
    match self {
      Self::Chinese => format!("{count} 个进程"),
      Self::English if count == 1 => "1 process".to_string(),
      Self::English => format!("{count} processes"),
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RouteConflict {
  Rule,
  ExcludedChild,
  AcrossRoutes,
}

impl RouteConflict {
  pub fn message(self, language: Language) -> &'static str {
    match self {
      Self::Rule => language.text(
        "匹配到互相冲突的显式路由规则",
        "Conflicting route rules match this app",
      ),
      Self::ExcludedChild => language.text(
        "进程树包含已排除的子应用，无法可靠隔离",
        "This process tree includes an excluded app that cannot be isolated reliably",
      ),
      Self::AcrossRoutes => language.text(
        "父子进程树跨越了不同路由，已暂停冲突捕获",
        "Capture paused because parent and child processes are assigned to different routes",
      ),
    }
  }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CaptureIssue {
  Checking,
  Unsupported(String),
  ProbeFailed { version: String, detail: String },
  Discovery(String),
  Runtime(String),
  StreamStopped,
  Stream(String),
}

impl CaptureIssue {
  pub fn message(&self, language: Language) -> String {
    match (self, language) {
      (Self::Checking, _) => language
        .text("正在检测音频捕获能力", "Checking audio capture support")
        .into(),
      (Self::Unsupported(version), Language::Chinese) => format!(
        "当前系统 {version} 不支持按应用捕获。请升级至更新后的 Windows 10 2004（build 19041）或更高版本，再重试。"
      ),
      (Self::Unsupported(version), Language::English) => format!(
        "Per-app capture is unavailable on {version}. Update to Windows 10 2004 (build 19041) or later, then retry."
      ),
      (Self::ProbeFailed { version, detail }, Language::Chinese) => format!(
        "{version} 上的 Process Loopback 初始化失败。请安装可用的 Windows 更新并检查 Windows Audio 服务后重试。详细错误：{detail}"
      ),
      (Self::ProbeFailed { version, detail }, Language::English) => format!(
        "Process Loopback failed to initialize on {version}. Install available Windows updates, check the Windows Audio service, then retry. Details: {detail}"
      ),
      (Self::Discovery(detail), _) => format!(
        "{} {detail}",
        language.text("无法扫描音频会话。", "Could not scan audio sessions.")
      ),
      (Self::Runtime(detail), _) => format!(
        "{} {detail}",
        language.text("无法读取捕获设置。", "Could not read capture settings.")
      ),
      (Self::StreamStopped, _) => language
        .text(
          "Process Loopback 捕获意外停止",
          "Process Loopback capture stopped unexpectedly",
        )
        .into(),
      (Self::Stream(detail), _) => format!(
        "{} {detail}",
        language.text("应用音频捕获失败。", "App audio capture failed.")
      ),
    }
  }
}

#[derive(Debug)]
pub enum ActionError {
  AppMissing,
  InvalidExecutable,
  ExecutablePath(String),
  Explorer,
  SaveLanguage(String),
  Operation(String),
}

impl From<String> for ActionError {
  fn from(detail: String) -> Self {
    Self::Operation(detail)
  }
}

impl ActionError {
  pub fn message(&self, language: Language) -> String {
    match self {
      Self::AppMissing => language.text("应用已不在当前列表中", "This app is no longer in the list").into(),
      Self::InvalidExecutable => language.text("请选择有效的 .exe 文件", "Choose a valid .exe file").into(),
      Self::Explorer => language.text(
        "Explorer 属于系统外壳，不参与应用音频捕获。请选择需要录制的应用。",
        "Explorer is the Windows shell and cannot be captured. Choose the app you want to record.",
      ).into(),
      Self::ExecutablePath(detail) => format!(
        "{} {detail}",
        language.text("无法读取可执行文件路径。", "Could not read the executable path.")
      ),
      Self::SaveLanguage(detail) => format!(
        "{} {detail}",
        language.text("无法保存界面语言。", "Could not save the display language.")
      ),
      Self::Operation(detail) => format!(
        "{} {detail}",
        language.text("无法完成操作。", "Could not complete the action.")
      ),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Language;

  #[test]
  fn uses_the_primary_windows_display_language() {
    for (languages, expected) in [
      ("zh-CN\0en-US\0\0", Language::Chinese),
      ("zh-Hant-TW\0en-US\0\0", Language::Chinese),
      ("en-US\0zh-CN\0\0", Language::English),
      ("ja-JP\0zh-TW\0\0", Language::English),
      ("\0\0", Language::English),
    ] {
      let languages = languages.encode_utf16().collect::<Vec<_>>();
      assert_eq!(Language::from_display_languages(&languages), expected);
    }
  }
}
