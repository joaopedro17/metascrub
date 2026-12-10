//! The main window, built from tauri.conf.json at start-up.

use tauri::{App, WebviewWindowBuilder};

pub fn open(app: &mut App) -> tauri::Result<()> {
    let Some(config) = app.config().app.windows.first().cloned() else {
        return Ok(());
    };
    let builder = WebviewWindowBuilder::from_config(app.handle(), &config)?;
    // WebDriver asks WebView2 for a debugging port through this variable,
    // but Tauri always sets WebView2's arguments itself, which leaves it
    // out. End-to-end builds pass it on.
    #[cfg(all(windows, feature = "e2e"))]
    let builder = match std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS") {
        Ok(extra) => builder.additional_browser_args(&browser_args(&extra)),
        Err(_) => builder,
    };
    builder.build()?;
    Ok(())
}

/// Tauri's own WebView2 arguments and `extra`, with the two
/// `--disable-features` lists merged (only the last one would count).
#[cfg(any(test, all(windows, feature = "e2e")))]
fn browser_args(extra: &str) -> String {
    let mut features = vec![
        "msWebOOUI".to_owned(),
        "msPdfOOUI".to_owned(),
        "msSmartScreenProtection".to_owned(),
    ];
    let mut others = Vec::new();
    for arg in extra.split_whitespace() {
        match arg.strip_prefix("--disable-features=") {
            Some(list) => features.extend(list.split(',').map(str::to_owned)),
            None => others.push(arg),
        }
    }
    let mut args = format!("--disable-features={}", features.join(","));
    for arg in others {
        args.push(' ');
        args.push_str(arg);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webdriver_arguments_join_tauris_own() {
        assert_eq!(
            browser_args(
                "--enable-automation --disable-features=Prewarm --remote-debugging-port=0"
            ),
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Prewarm \
             --enable-automation --remote-debugging-port=0"
        );
    }
}
