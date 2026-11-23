//! Which links open inside the app and which in the default browser.

use tauri::Url;

/// Hosts the app shows itself. Everything else opens in the browser.
pub const IN_APP_HOSTS: [&str; 3] = [
    "accounts.google.com",
    "aistudio.google.com",
    "gemini.google.com",
];

/// True when `url` is an http(s) URL whose host is exactly one of
/// [`IN_APP_HOSTS`].
pub fn opens_in_app(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url
            .host_str()
            .is_some_and(|host| IN_APP_HOSTS.contains(&host))
}

/// Script run in the main frame of every page: a plain click on a link to a
/// host outside [`IN_APP_HOSTS`] is turned into `window.open`, so it reaches
/// the new-window handler and opens in the browser instead of replacing the
/// app's page.
pub fn link_script() -> String {
    let hosts = IN_APP_HOSTS.map(|host| format!("\"{host}\"")).join(",");
    format!(
        r#"(() => {{
  if (window.top !== window) return;
  const inApp = new Set([{hosts}]);
  document.addEventListener("click", (event) => {{
    if (event.button !== 0) return;
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    if (!link) return;
    let url;
    try {{ url = new URL(link.href, location.href); }} catch {{ return; }}
    if (!/^https?:$/.test(url.protocol) || inApp.has(url.hostname)) return;
    event.preventDefault();
    event.stopPropagation();
    window.open(url.href, "_blank");
  }}, true);
}})();"#
    )
}

#[cfg(test)]
mod tests {
    use super::opens_in_app;

    fn check(url: &str) -> bool {
        opens_in_app(&url.parse().unwrap())
    }

    #[test]
    fn google_app_hosts_open_in_app() {
        assert!(check("https://accounts.google.com/signin"));
        assert!(check("https://aistudio.google.com/prompts/new_chat"));
        assert!(check("https://gemini.google.com/app"));
    }

    #[test]
    fn other_urls_open_in_browser() {
        assert!(!check("https://evil.example/?gemini.google.com"));
        assert!(!check("https://gemini.google.com.evil.example/"));
        assert!(!check("https://evil.example/aistudio.google.com"));
        assert!(!check("https://user@evil.example/#accounts.google.com"));
        assert!(!check("https://ai.google.dev/docs"));
        assert!(!check("ftp://gemini.google.com/"));
    }
}
