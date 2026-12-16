//! Puts the `metascrub` command on the user's PATH, or takes it off, for the
//! Windows installer. NSIS strings stop at 1024 characters, so a script
//! would cut a longer PATH short; the installer runs the app with one of
//! these flags instead, and the app exits without opening a window.

/// What the installer asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Add,
    Remove,
    /// Exit code 0 when the folder is on PATH, 1 when it isn't.
    Check,
}

impl Request {
    pub fn from_arg(arg: &str) -> Option<Self> {
        match arg {
            "--add-cli-to-path" => Some(Self::Add),
            "--remove-cli-from-path" => Some(Self::Remove),
            "--cli-on-path" => Some(Self::Check),
            _ => None,
        }
    }
}

/// `path` with `dir` appended, or `None` when it's already there.
pub fn with_entry(path: &str, dir: &str) -> Option<String> {
    if contains(path, dir) {
        return None;
    }
    Some(if path.is_empty() || path.ends_with(';') {
        format!("{path}{dir}")
    } else {
        format!("{path};{dir}")
    })
}

/// `path` without any entry naming `dir`, or `None` when it has none.
/// Every other entry stays as written, empty ones included.
pub fn without_entry(path: &str, dir: &str) -> Option<String> {
    if !contains(path, dir) {
        return None;
    }
    let kept: Vec<&str> = path.split(';').filter(|entry| !same(entry, dir)).collect();
    Some(kept.join(";"))
}

pub fn contains(path: &str, dir: &str) -> bool {
    path.split(';').any(|entry| same(entry, dir))
}

/// Windows compares paths without regard to case, and PATH entries may be
/// quoted or end in a backslash.
fn same(entry: &str, dir: &str) -> bool {
    let normal = |s: &str| {
        let s = s.trim();
        let s = s
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(s);
        s.trim_end_matches('\\').to_lowercase()
    };
    !entry.trim().is_empty() && normal(entry) == normal(dir)
}

/// Carries out `request` and returns the exit code.
#[cfg(windows)]
pub fn run(request: Request) -> i32 {
    match windows::run(request) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("MetaScrub couldn't change PATH: {error}");
            2
        }
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows {
    use super::{Request, with_entry, without_entry};
    use std::io::{Error, ErrorKind};
    use std::path::PathBuf;
    use std::ptr;
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ,
        REG_VALUE_TYPE, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };

    pub fn run(request: Request) -> std::io::Result<i32> {
        let dir = cli_dir()?;
        let key = Key::open()?;
        let (path, kind) = key.read()?;
        let changed = match request {
            Request::Check => return Ok(if super::contains(&path, &dir) { 0 } else { 1 }),
            Request::Add => with_entry(&path, &dir),
            Request::Remove => without_entry(&path, &dir),
        };
        if let Some(path) = changed {
            key.write(&path, kind)?;
            announce();
        }
        Ok(0)
    }

    /// The installer puts the CLI in `bin` next to the app, so the app
    /// and its uninstaller don't become commands too.
    fn cli_dir() -> std::io::Result<String> {
        let exe = std::env::current_exe()?;
        let dir: PathBuf = exe
            .parent()
            .ok_or_else(|| Error::other("the app has no folder"))?
            .join("bin");
        dir.into_os_string()
            .into_string()
            .map_err(|_| Error::other("the app's folder isn't valid Unicode"))
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn check(code: u32) -> std::io::Result<()> {
        if code == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(Error::from_raw_os_error(code as i32))
        }
    }

    struct Key(HKEY);

    impl Key {
        fn open() -> std::io::Result<Self> {
            let mut key: HKEY = ptr::null_mut();
            let name = wide("Environment");
            // SAFETY: `name` is NUL-terminated and `key` is a valid out pointer.
            check(unsafe {
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    name.as_ptr(),
                    0,
                    KEY_QUERY_VALUE | KEY_SET_VALUE,
                    &mut key,
                )
            })?;
            Ok(Self(key))
        }

        /// PATH exactly as stored, `%VARIABLES%` unexpanded, and its type.
        /// A missing value reads as empty and is created expandable, as
        /// Windows does.
        fn read(&self) -> std::io::Result<(String, REG_VALUE_TYPE)> {
            let name = wide("Path");
            let mut kind: REG_VALUE_TYPE = 0;
            let mut size: u32 = 0;
            // SAFETY: a null data pointer asks only for the type and size.
            let code = unsafe {
                RegQueryValueExW(
                    self.0,
                    name.as_ptr(),
                    ptr::null(),
                    &mut kind,
                    ptr::null_mut(),
                    &mut size,
                )
            };
            if code == ERROR_FILE_NOT_FOUND {
                return Ok((String::new(), REG_EXPAND_SZ));
            }
            check(code)?;
            if kind != REG_SZ && kind != REG_EXPAND_SZ {
                return Err(Error::new(ErrorKind::InvalidData, "PATH isn't text"));
            }
            let mut data = vec![0u16; (size as usize).div_ceil(2)];
            let mut size = (data.len() * 2) as u32;
            // SAFETY: `data` holds `size` bytes.
            check(unsafe {
                RegQueryValueExW(
                    self.0,
                    name.as_ptr(),
                    ptr::null(),
                    &mut kind,
                    data.as_mut_ptr().cast(),
                    &mut size,
                )
            })?;
            data.truncate(size as usize / 2);
            while data.last() == Some(&0) {
                data.pop();
            }
            // Never write back a PATH we couldn't read faithfully.
            let path = String::from_utf16(&data)
                .map_err(|_| Error::new(ErrorKind::InvalidData, "PATH isn't valid UTF-16"))?;
            Ok((path, kind))
        }

        fn write(&self, path: &str, kind: REG_VALUE_TYPE) -> std::io::Result<()> {
            let name = wide("Path");
            if path.is_empty() {
                // SAFETY: `name` is NUL-terminated.
                return check(unsafe { RegDeleteValueW(self.0, name.as_ptr()) });
            }
            let data = wide(path);
            // SAFETY: `data` holds the NUL-terminated value, its length in bytes.
            check(unsafe {
                RegSetValueExW(
                    self.0,
                    name.as_ptr(),
                    0,
                    kind,
                    data.as_ptr().cast(),
                    (data.len() * 2) as u32,
                )
            })
        }
    }

    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: the key was opened by `open` and is closed once.
            unsafe { RegCloseKey(self.0) };
        }
    }

    /// Tells Explorer and open programs to reread the environment, so new
    /// terminals see the change without signing out.
    fn announce() {
        let what = wide("Environment");
        let mut result = 0;
        // SAFETY: `what` is NUL-terminated and outlives the call; a hung
        // window is skipped after the timeout.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                what.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                5000,
                &mut result,
            )
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIR: &str = r"C:\Users\Ana\AppData\Local\MetaScrub\bin";

    #[test]
    fn flags_name_requests() {
        assert_eq!(Request::from_arg("--add-cli-to-path"), Some(Request::Add));
        assert_eq!(
            Request::from_arg("--remove-cli-from-path"),
            Some(Request::Remove)
        );
        assert_eq!(Request::from_arg("--cli-on-path"), Some(Request::Check));
        assert_eq!(Request::from_arg("photo.jpg"), None);
    }

    #[test]
    fn adds_at_the_end() {
        assert_eq!(
            with_entry(r"%USERPROFILE%\bin;C:\Tools", DIR).as_deref(),
            Some(r"%USERPROFILE%\bin;C:\Tools;C:\Users\Ana\AppData\Local\MetaScrub\bin")
        );
        assert_eq!(
            with_entry(r"C:\Tools;", DIR),
            Some(format!(r"C:\Tools;{DIR}"))
        );
        assert_eq!(with_entry("", DIR).as_deref(), Some(DIR));
    }

    #[test]
    fn adds_nothing_when_already_there() {
        let quoted = format!(r#"C:\Tools;"{}\""#, DIR.to_uppercase());
        assert_eq!(with_entry(&quoted, DIR), None);
    }

    #[test]
    fn removes_only_its_own_entry() {
        let path = format!(r"C:\Tools;{DIR};;%USERPROFILE%\bin;{}\", DIR.to_lowercase());
        assert_eq!(
            without_entry(&path, DIR).as_deref(),
            Some(r"C:\Tools;;%USERPROFILE%\bin")
        );
        assert_eq!(without_entry(DIR, DIR).as_deref(), Some(""));
    }

    #[test]
    fn removes_nothing_when_absent() {
        assert_eq!(
            without_entry(r"C:\Tools;C:\Users\Ana\AppData\Local\MetaScrub", DIR),
            None
        );
        assert_eq!(without_entry("", DIR), None);
    }

    #[test]
    fn keeps_long_paths_whole() {
        let long: Vec<String> = (0..300).map(|n| format!(r"C:\Tools\{n}")).collect();
        let path = long.join(";");
        let added = with_entry(&path, DIR).unwrap_or_default();
        assert!(added.len() > 1024);
        assert_eq!(without_entry(&added, DIR), Some(path));
    }
}
