//! End to end: the real window, driven through WebDriver. On Linux that's
//! `tauri-driver` with WebKitWebDriver; on Windows the test talks to Edge's
//! msedgedriver directly (what `tauri-driver` does there anyway), so its
//! verbose log can be kept (METASCRUB_DRIVER_LOG). Files are given on the
//! command line, since dialogs and drag and drop can't be automated.
//!
//! Skipped unless METASCRUB_E2E is set; then it needs `tauri-driver` on the
//! PATH (Linux) or METASCRUB_NATIVE_DRIVER pointing to msedgedriver
//! (Windows), and the app built with the frontend inside and the test hook:
//! `cargo test -p metascrub-gui --features custom-protocol,e2e --test e2e`
//!
//! On Windows, WebDriver hands command-line arguments to WebView2, not to
//! the app, so the files go in METASCRUB_E2E_OPEN (read only with the `e2e`
//! feature). Elsewhere they're real command-line arguments.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const DRIVER: &str = "http://127.0.0.1:4444";
const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";
const WAIT: Duration = Duration::from_secs(60);
/// From tauri.conf.json.
const IDENTIFIER: &str = "io.github.joaopedro17.metascrub";

struct Driver(Child);

impl Drop for Driver {
    fn drop(&mut self) {
        // Asked politely, tauri-driver also stops the native driver it
        // started; killed outright, that one would keep running.
        // msedgedriver closes its app when killed.
        #[cfg(unix)]
        let _ = Command::new("kill").arg(self.0.id().to_string()).status();
        #[cfg(not(unix))]
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Session {
    id: String,
}

impl Session {
    fn new(app: &Path, args: &[PathBuf]) -> Self {
        let args: Vec<String> = args.iter().map(|p| p.display().to_string()).collect();
        let capabilities = if cfg!(windows) {
            // Tauri gives WebView2 its own data folder (%LOCALAPPDATA%\<app
            // identifier>), where WebView2 writes the DevToolsActivePort file
            // WebDriver waits for; without being told, WebDriver looks next
            // to the .exe and gives up after a minute.
            let local = std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA");
            let profile = Path::new(&local).join(IDENTIFIER).join("EBWebView");
            let mut args = args;
            args.push(format!("--user-data-dir={}", profile.display()));
            json!({ "browserName": "webview2", "ms:edgeOptions": { "binary": app, "args": args } })
        } else {
            json!({ "tauri:options": { "application": app, "args": args } })
        };
        let response = post(
            "/session",
            json!({ "capabilities": { "alwaysMatch": capabilities } }),
        );
        let id = response["sessionId"]
            .as_str()
            .expect("a session id")
            .to_owned();
        Self { id }
    }

    fn url(&self, rest: &str) -> String {
        format!("/session/{}{rest}", self.id)
    }

    fn find_all(&self, css: &str) -> Vec<String> {
        let found = post(
            &self.url("/elements"),
            json!({ "using": "css selector", "value": css }),
        );
        found
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e[ELEMENT].as_str().unwrap().to_owned())
            .collect()
    }

    /// Waits until `css` matches at least `count` elements.
    fn wait_for(&self, css: &str, count: usize) -> Vec<String> {
        let start = Instant::now();
        loop {
            let found = self.find_all(css);
            if found.len() >= count {
                return found;
            }
            assert!(
                start.elapsed() < WAIT,
                "timed out waiting for {count} × {css}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn text(&self, element: &str) -> String {
        get(&self.url(&format!("/element/{element}/text")))
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn click(&self, element: &str) {
        post(&self.url(&format!("/element/{element}/click")), json!({}));
    }

    /// Waits until the text of the first `css` element contains `wanted`.
    fn wait_for_text(&self, css: &str, wanted: &str) -> String {
        let start = Instant::now();
        loop {
            if let Some(element) = self.find_all(css).first() {
                let text = self.text(element);
                if text.contains(wanted) {
                    return text;
                }
                assert!(
                    start.elapsed() < WAIT,
                    "{css} never said {wanted:?}; last: {text:?}"
                );
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = ureq::delete(&format!("{DRIVER}{}", self.url(""))).call();
    }
}

/// WebDriver explains failures in the body, so errors keep it.
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into()
}

fn value(path: &str, response: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Value {
    let mut response = response.unwrap_or_else(|e| panic!("{path}: {e}"));
    let status = response.status();
    let mut body = response
        .body_mut()
        .read_json::<Value>()
        .unwrap_or(Value::Null);
    assert!(status.is_success(), "{path}: {status}: {body}");
    body["value"].take()
}

fn post(path: &str, body: Value) -> Value {
    value(
        path,
        agent().post(&format!("{DRIVER}{path}")).send_json(body),
    )
}

fn get(path: &str) -> Value {
    value(path, agent().get(&format!("{DRIVER}{path}")).call())
}

fn start_driver(config: &Path, files: &[PathBuf]) -> Driver {
    let mut command = if cfg!(windows) {
        let driver = std::env::var_os("METASCRUB_NATIVE_DRIVER")
            .expect("METASCRUB_NATIVE_DRIVER must point to msedgedriver.exe");
        let mut command = Command::new(driver);
        command
            .arg("--port=4444")
            .env("METASCRUB_E2E_OPEN", std::env::join_paths(files).unwrap());
        if let Some(log) = std::env::var_os("METASCRUB_DRIVER_LOG") {
            let mut flag = std::ffi::OsString::from("--log-path=");
            flag.push(log);
            command.arg("--verbose").arg(flag);
        }
        command
    } else {
        Command::new("tauri-driver")
    };
    // The app inherits these: English text, and settings kept out of the
    // user's own folders.
    command
        .env("METASCRUB_LANG", "en")
        .env("XDG_CONFIG_HOME", config)
        .env("APPDATA", config)
        // Its children would otherwise hold the test's output open.
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let driver = Driver(
        command
            .spawn()
            .expect("the WebDriver server must be installed"),
    );
    let start = Instant::now();
    while ureq::get(&format!("{DRIVER}/status")).call().is_err() {
        assert!(start.elapsed() < WAIT, "the WebDriver server didn't start");
        std::thread::sleep(Duration::from_millis(200));
    }
    driver
}

/// Rows carry their path, so finding one doesn't depend on what's visible.
fn select(session: &Session, name: &str) {
    let rows = session.wait_for(&format!(".file-row[data-path$=\"{name}\"]"), 1);
    session.click(&rows[0]);
}

#[test]
fn inspect_then_clean_in_the_window() {
    if std::env::var_os("METASCRUB_E2E").is_none_or(|v| v.is_empty()) {
        eprintln!("METASCRUB_E2E not set; skipping");
        return;
    }
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/generated");
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("camera.jpg");
    let notes = dir.path().join("notes.txt");
    std::fs::copy(fixtures.join("jpeg/camera.jpg"), &photo).unwrap();
    std::fs::copy(fixtures.join("other/notes.txt"), &notes).unwrap();
    let config = dir.path().join("config");
    std::fs::create_dir(&config).unwrap();

    let files = [photo.clone(), notes];
    let _driver = start_driver(&config, &files);
    let args: &[PathBuf] = if cfg!(windows) { &[] } else { &files };
    let session = Session::new(Path::new(env!("CARGO_BIN_EXE_metascrub-gui")), args);

    // Opening with files inspects them at once.
    session.wait_for(".file-row", 2);
    session.wait_for_text(
        ".progress",
        "1 file inspected, 1 with hidden metadata, 1 skipped",
    );
    select(&session, "camera.jpg");
    let detail = session.wait_for_text(".detail", "Location where it was created");
    assert!(detail.contains("will be removed"), "{detail}");

    let clean = session.wait_for("button.primary", 1);
    session.click(&clean[0]);
    session.wait_for_text(".progress", "1 file cleaned, 1 skipped");
    select(&session, "camera.jpg");
    session.wait_for_text(".detail", "Cleaned");
    assert!(dir.path().join("camera.clean.jpg").is_file());
    // Cleaning writes copies: the original is untouched.
    assert_eq!(
        std::fs::read(&photo).unwrap(),
        std::fs::read(fixtures.join("jpeg/camera.jpg")).unwrap()
    );
}
