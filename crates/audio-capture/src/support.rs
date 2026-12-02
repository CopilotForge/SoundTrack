use std::sync::OnceLock;
use std::{error::Error, fmt};

use windows_version::OsVersion;

#[derive(Debug)]
pub struct CaptureSupport {
  pub windows_version: String,
  pub supported: bool,
}

#[derive(Debug)]
pub enum CaptureProbeError {
  Unsupported { version: String },
  Initialization { version: String, detail: String },
}

impl fmt::Display for CaptureProbeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Unsupported { version } => write!(
        f,
        "Per-app capture is unavailable on {version}. Update to Windows 10 2004 (build 19041) or later, then retry."
      ),
      Self::Initialization { version, detail } => write!(
        f,
        "Process Loopback failed to initialize on {version}. Install available Windows updates, check the Windows Audio service, then retry. Details: {detail}"
      ),
    }
  }
}

impl Error for CaptureProbeError {}

impl CaptureSupport {
  pub fn current() -> &'static Self {
    static SUPPORT: OnceLock<CaptureSupport> = OnceLock::new();
    SUPPORT.get_or_init(|| {
      let version = OsVersion::current();
      Self {
        windows_version: format!(
          "Windows {}.{} build {}.{}",
          version.major,
          version.minor,
          version.build,
          windows_version::revision(),
        ),
        supported: supports_process_loopback(version),
      }
    })
  }

  pub fn ensure_supported(&self) -> Result<(), String> {
    if self.supported {
      Ok(())
    } else {
      Err(self.unsupported_error().to_string())
    }
  }

  fn unsupported_error(&self) -> CaptureProbeError {
    CaptureProbeError::Unsupported {
      version: self.windows_version.clone(),
    }
  }
}

fn supports_process_loopback(version: OsVersion) -> bool {
  // OBS also enables process capture on updated Windows 10 builds below 20348.
  (version.major, version.minor, version.build) >= (10, 0, 19041)
}

pub fn probe_capture() -> Result<(), CaptureProbeError> {
  let support = CaptureSupport::current();
  if !support.supported {
    return Err(support.unsupported_error());
  }
  crate::capture_stream(std::process::id(), || false, |_, _| {}).map_err(|detail| {
    CaptureProbeError::Initialization {
      version: support.windows_version.clone(),
      detail,
    }
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rejects_systems_before_windows_10_2004() {
    for version in [
      OsVersion::new(6, 3, 0, 9600),
      OsVersion::new(10, 0, 0, 17763),
      OsVersion::new(10, 0, 0, 18363),
      OsVersion::new(10, 0, 0, 19040),
    ] {
      assert!(!supports_process_loopback(version), "{version:?}");
    }
  }

  #[test]
  fn accepts_windows_10_2004_22h2_and_windows_11() {
    for build in [19041, 19045, 20348, 22000, 22631, 26100] {
      assert!(supports_process_loopback(OsVersion::new(10, 0, 0, build)));
    }
  }

  #[test]
  fn unsupported_error_includes_detected_build_and_upgrade_requirement() {
    let support = CaptureSupport {
      windows_version: "Windows 10.0 build 18363.0".to_string(),
      supported: false,
    };
    let error = support.ensure_supported().unwrap_err();
    assert!(error.contains("18363.0"));
    assert!(error.contains("19041"));
    assert!(error.contains("Update"));
  }
}
