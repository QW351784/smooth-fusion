//! WinRust tools packed into this build.
//!
//! The programs come from WinRust (https://github.com/HuhDept/WinRust, MIT OR Apache-2.0) and are
//! embedded at build time by the fusion workflow. On install they are written next to the
//! installed copy and get one Start-menu shortcut each, so Smooth's own Start menu lists them.
//! Nothing here touches the Windows shell, Explorer's context menu, the registry or a file
//! association: every tool runs as an ordinary program and can be removed with Smooth.
use smooth_platform::apps;
use std::path::PathBuf;
use windows::core::{Error, Result};
use windows::Win32::Foundation::E_FAIL;

pub struct Tool {
    /// File name under `tools\`.
    pub exe: &'static str,
    /// Name of its Start-menu shortcut.
    pub name: &'static str,
    pub about: &'static str,
    /// Empty in a build that was made without the WinRust sources.
    pub bytes: &'static [u8],
}

pub const TOOLS: &[Tool] = &[
    Tool {
        exe: "rust-explorer.exe", name: "WinRust 文件管理器", about: "WinRust 文件管理器（独立窗口，不接管资源管理器）", bytes: include_bytes!("../assets/tools/rust-explorer.exe")
    },
    Tool { exe: "rtaskmgr-win32.exe", name: "WinRust 任务管理器", about: "WinRust 任务管理器", bytes: include_bytes!("../assets/tools/rtaskmgr-win32.exe") },
    Tool { exe: "wiztree.exe", name: "WinRust 磁盘分析", about: "WinRust 磁盘占用分析", bytes: include_bytes!("../assets/tools/wiztree.exe") },
    Tool { exe: "photoview.exe", name: "WinRust 看图", about: "WinRust 图片查看器", bytes: include_bytes!("../assets/tools/photoview.exe") },
    Tool { exe: "rust-settings.exe", name: "WinRust 设置", about: "WinRust 系统设置", bytes: include_bytes!("../assets/tools/rust-settings.exe") },
];

fn under(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}

/// Where the tools are written: beside the installed `smooth.exe`.
fn dir() -> PathBuf {
    under("LOCALAPPDATA", r"Programs\Smooth\tools")
}

/// The Start-menu folder whose shortcuts Smooth's Start menu picks up like any other app.
fn links() -> PathBuf {
    under("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Smooth 工具")
}

fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

fn link_file(tool: &Tool) -> PathBuf {
    links().join(format!("{}.lnk", tool.name))
}

/// Write the bundled tools and their shortcuts. A build without them only creates nothing.
pub fn install() -> Result<()> {
    let dir = dir();
    let links = links();
    std::fs::create_dir_all(&dir).map_err(wrong)?;
    std::fs::create_dir_all(&links).map_err(wrong)?;
    for tool in TOOLS {
        if tool.bytes.is_empty() {
            continue;
        }
        let exe = dir.join(tool.exe);
        std::fs::write(&exe, tool.bytes).map_err(wrong)?;
        apps::write_link(&link_file(tool), &exe.to_string_lossy(), "", tool.about)?;
    }
    Ok(())
}

/// Remove the tools and their shortcuts. Missing files are fine.
pub fn uninstall() {
    for tool in TOOLS {
        let _ = std::fs::remove_file(link_file(tool));
    }
    let _ = std::fs::remove_dir(links());
    let _ = std::fs::remove_dir_all(dir());
}
