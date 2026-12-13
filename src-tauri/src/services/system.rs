use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hidden_command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn detect_custom_folder() -> Option<PathBuf> {
    let mut steam_paths: Vec<PathBuf> = Vec::new();
    for candidate in [
        r"C:\Program Files (x86)\Steam",
        r"C:\Program Files\Steam",
        r"D:\Steam",
        r"D:\SteamLibrary",
        r"E:\Steam",
        r"E:\SteamLibrary",
        r"F:\Steam",
        r"F:\SteamLibrary",
    ] {
        let path = PathBuf::from(candidate);
        if path.join("steam.exe").exists() || path.join("steamapps").exists() {
            steam_paths.push(path);
        }
    }

    if let Some(reg_path) = read_steam_registry_path() {
        if reg_path.exists() && !steam_paths.contains(&reg_path) {
            steam_paths.push(reg_path);
        }
    }

    let mut libraries: Vec<PathBuf> = steam_paths.clone();
    for steam in &steam_paths {
        for vdf in [
            steam.join("steamapps").join("libraryfolders.vdf"),
            steam.join("config").join("libraryfolders.vdf"),
        ] {
            for library in parse_library_folders(&vdf) {
                if library.exists() && !libraries.contains(&library) {
                    libraries.push(library);
                }
            }
        }
    }

    for library in libraries {
        let cstrike = library
            .join("steamapps")
            .join("common")
            .join("Counter-Strike Source")
            .join("cstrike");
        if cstrike.is_dir() {
            return Some(cstrike.join("custom"));
        }
        if library
            .join("steamapps")
            .join("appmanifest_240.acf")
            .exists()
        {
            return Some(cstrike.join("custom"));
        }
    }
    None
}

fn read_steam_registry_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let output = hidden_command("reg")
            .args([
                "query",
                r"HKCU\Software\Valve\Steam",
                "/v",
                "SteamPath",
            ])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if let Some(idx) = line.find("REG_SZ") {
                let value = line[idx + "REG_SZ".len()..].trim();
                if !value.is_empty() {
                    return Some(PathBuf::from(value));
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Extract every `"path" "..."` value from a Steam libraryfolders.vdf file.
pub fn parse_library_folders(vdf: &Path) -> Vec<PathBuf> {
    let Ok(content) = fs::read_to_string(vdf) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let lower = content.to_lowercase();
    let mut search_from = 0;
    while let Some(pos) = lower[search_from..].find("\"path\"") {
        let start = search_from + pos + 6;
        let rest = &content[start..];
        let Some(open) = rest.find('"') else { break };
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('"') else { break };
        let value = after_open[..close].replace("\\\\", "\\");
        if !value.is_empty() {
            out.push(PathBuf::from(value));
        }
        search_from = start + open + 1 + close + 1;
    }
    out
}

pub fn is_css_running() -> bool {
    let output = hidden_command("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .output();
    let Ok(output) = output else { return false };
    let text = String::from_utf8_lossy(&output.stdout).to_lowercase();
    ["hl2.exe", "cstrike_win64.exe", "cs2.exe", "cssource2.exe", "cstrike"]
        .iter()
        .any(|target| text.contains(target))
}

pub fn launch_css() -> Result<(), String> {
    open_url("steam://rungameid/240")
}

pub fn open_path(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }
    let result = {
        #[cfg(windows)]
        {
            hidden_command("explorer").arg(path).spawn()
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open").arg(path).spawn()
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Command::new("xdg-open").arg(path).spawn()
        }
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_url(url: &str) -> Result<(), String> {
    let lower = url.to_lowercase();
    if !(lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("steam://"))
    {
        return Err("Only http(s) and steam URLs can be opened.".to_string());
    }
    let result = {
        #[cfg(windows)]
        {
            hidden_command("cmd")
                .args(["/C", "start", "", url])
                .spawn()
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open").arg(url).spawn()
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Command::new("xdg-open").arg(url).spawn()
        }
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

pub fn disk_free(path: &Path) -> u64 {
    let probe = if path.exists() {
        path.to_path_buf()
    } else {
        path.ancestors()
            .find(|p| p.exists())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    };
    fs2::available_space(&probe).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_library_folders_vdf() {
        let tmp = tempfile::tempdir().unwrap();
        let vdf = tmp.path().join("libraryfolders.vdf");
        fs::write(
            &vdf,
            r#"
            "libraryfolders"
            {
                "0"
                {
                    "path"        "C:\\Program Files (x86)\\Steam"
                    "label"       ""
                }
                "1"
                {
                    "path"        "D:\\SteamLibrary"
                }
            }"#,
        )
        .unwrap();
        let libs = parse_library_folders(&vdf);
        assert_eq!(
            libs,
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary")
            ]
        );
    }

    #[test]
    fn missing_vdf_returns_empty() {
        assert!(parse_library_folders(Path::new("does-not-exist.vdf")).is_empty());
    }

    #[test]
    fn rejects_unsafe_urls() {
        assert!(open_url("file:///C:/Windows").is_err());
        assert!(open_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn disk_free_is_available() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(disk_free(tmp.path()) > 0);
    }
}
