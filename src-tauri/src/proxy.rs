//! The optional proxy for everything the app loads: Google's pages and the
//! updater. It is read at startup, so a change restarts the app.

use tauri::{AppHandle, Runtime, Url, WebviewWindowBuilder};

use crate::settings;

const FORMAT_ERROR: &str =
    "Enter the proxy as socks5://host:port or http://host:port, for example socks5://127.0.0.1:1080.";

/// Checks what the user typed and returns it as `scheme://host:port`; empty
/// means no proxy. Without a scheme it is taken as SOCKS5.
pub fn normalize(input: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty() {
        return Ok(String::new());
    }
    let url = if input.contains("://") {
        Url::parse(input)
    } else {
        Url::parse(&format!("socks5://{input}"))
    }
    .map_err(|_| FORMAT_ERROR)?;

    let scheme = match url.scheme() {
        "socks5" | "socks5h" => "socks5",
        "http" => "http",
        _ => return Err(FORMAT_ERROR.into()),
    };
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Proxies with a user name and password are not supported.".into());
    }
    // `Url` drops port 80 from http addresses, and WebView2 needs a port.
    if scheme == "http" && url.port().is_none() {
        return Err("Enter the proxy's port (80 is not supported).".into());
    }
    let port = url.port().filter(|&port| port != 0).ok_or(FORMAT_ERROR)?;
    let host = url
        .host_str()
        .filter(|host| {
            !host.is_empty()
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-_:[]".contains(c))
        })
        .ok_or(FORMAT_ERROR)?;
    Ok(format!("{scheme}://{host}:{port}"))
}

/// The proxy in use.
fn current<R: Runtime>(app: &AppHandle<R>) -> Option<Url> {
    let proxy = normalize(&settings::get(app).proxy).unwrap_or_else(|error| {
        eprintln!("ignoring the saved proxy: {error}");
        String::new()
    });
    proxy.parse().ok()
}

/// The proxy for the updater, which looks up host names through a SOCKS proxy
/// (`socks5h`) as the web views do.
pub fn for_updater<R: Runtime>(app: &AppHandle<R>) -> Option<Url> {
    let proxy = current(app)?;
    match proxy.as_str().strip_prefix("socks5://") {
        Some(address) => format!("socks5h://{address}").parse().ok(),
        None => Some(proxy),
    }
}

/// Sets the proxy of a new window. Every window needs it: WebView2 refuses to
/// open windows with different proxies in one app.
#[cfg(not(target_os = "macos"))]
pub fn with_proxy<'a, R: Runtime, M: tauri::Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    app: &AppHandle<R>,
) -> WebviewWindowBuilder<'a, R, M> {
    match current(app) {
        Some(proxy) => builder.proxy_url(proxy),
        None => builder,
    }
}

/// On macOS `apply` already covers every window.
#[cfg(target_os = "macos")]
pub fn with_proxy<'a, R: Runtime, M: tauri::Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    _app: &AppHandle<R>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder
}

#[cfg(not(target_os = "macos"))]
pub fn supported() -> bool {
    true
}

/// WebKit has proxies since macOS 14.
#[cfg(target_os = "macos")]
pub fn supported() -> bool {
    macos::create_config_fn(c"nw_proxy_config_create_socksv5").is_some()
}

/// Sets the proxy on the website data store all windows share. Call on the
/// main thread, before creating any window.
#[cfg(target_os = "macos")]
pub fn apply<R: Runtime>(app: &AppHandle<R>) {
    if let Some(proxy) = current(app) {
        if !macos::apply(&proxy) {
            eprintln!("failed to set the proxy {proxy}");
        }
    }
}

/// Tauri's own `macos-proxy` feature links to functions that only exist since
/// macOS 14, which would keep the app from starting on older versions, so they
/// are looked up at run time here.
#[cfg(target_os = "macos")]
mod macos {
    use std::{
        ffi::{c_char, c_void, CStr, CString},
        mem, ptr,
    };

    use objc2::{rc::Retained, runtime::NSObject, MainThreadMarker};
    use objc2_foundation::{ns_string, NSArray, NSObjectNSKeyValueCoding};
    use objc2_web_kit::WKWebsiteDataStore;
    use tauri::Url;

    #[link(name = "Network", kind = "framework")]
    extern "C" {
        fn nw_endpoint_create_host(host: *const c_char, port: *const c_char) -> *mut NSObject;
    }

    extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

    /// `nw_proxy_config_create_socksv5(endpoint)` and
    /// `nw_proxy_config_create_http_connect(endpoint, tls_options)`; the
    /// former ignores the second argument.
    type CreateConfig = unsafe extern "C" fn(*mut NSObject, *mut NSObject) -> *mut NSObject;

    pub fn create_config_fn(name: &CStr) -> Option<CreateConfig> {
        // SAFETY: both functions have the C signature above.
        unsafe {
            let function = dlsym(RTLD_DEFAULT, name.as_ptr());
            (!function.is_null()).then(|| mem::transmute::<*mut c_void, CreateConfig>(function))
        }
    }

    pub fn apply(proxy: &Url) -> bool {
        set(proxy).is_some()
    }

    fn set(proxy: &Url) -> Option<()> {
        let mtm = MainThreadMarker::new()?;
        let create = create_config_fn(match proxy.scheme() {
            "http" => c"nw_proxy_config_create_http_connect",
            _ => c"nw_proxy_config_create_socksv5",
        })?;
        let host = proxy.host_str()?.trim_matches(['[', ']']);
        let host = CString::new(host).ok()?;
        let port = CString::new(proxy.port()?.to_string()).ok()?;
        // SAFETY: the `create` functions return owned objects or null, and
        // `proxyConfigurations` takes an array of proxy configurations.
        unsafe {
            let endpoint =
                Retained::from_raw(nw_endpoint_create_host(host.as_ptr(), port.as_ptr()))?;
            let config = Retained::from_raw(create(
                Retained::as_ptr(&endpoint).cast_mut(),
                ptr::null_mut(),
            ))?;
            let configs = NSArray::from_retained_slice(&[config]);
            WKWebsiteDataStore::defaultDataStore(mtm)
                .setValue_forKey(Some(&configs), ns_string!("proxyConfigurations"));
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn accepts_socks_and_http_proxies() {
        for (input, expected) in [
            ("", ""),
            ("  ", ""),
            ("127.0.0.1:1080", "socks5://127.0.0.1:1080"),
            (" socks5://localhost:9050/ ", "socks5://localhost:9050"),
            (
                "socks5h://proxy.example:1080",
                "socks5://proxy.example:1080",
            ),
            ("socks5://[::1]:1080", "socks5://[::1]:1080"),
            ("http://127.0.0.1:8080", "http://127.0.0.1:8080"),
        ] {
            assert_eq!(normalize(input).as_deref(), Ok(expected), "{input}");
        }
    }

    #[test]
    fn rejects_what_the_web_views_cannot_use() {
        for input in [
            "socks5://127.0.0.1",
            "socks5://127.0.0.1:0",
            "socks5://:1080",
            "http://127.0.0.1",
            "http://127.0.0.1:80",
            "https://127.0.0.1:8080",
            "https://dns.example/dns-query",
            "socks5://user:secret@127.0.0.1:1080",
            "socks5://a\"b:1080",
            "not a proxy",
        ] {
            assert!(normalize(input).is_err(), "{input}");
        }
    }
}
