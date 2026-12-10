//! Test-only control port. With `TANDEM_DEVTOOLS_PORT` set, every WebView2 view
//! (the UI and the pages) opens the Chrome DevTools protocol on 127.0.0.1 at that port,
//! so scripts can click menus and take screenshots. Unset, nothing changes.

/// What wry passes to WebView2 when the app gives no arguments of its own.
const WRY_DEFAULT_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// The port from the variable's value, when it is a number in the unprivileged range.
fn parse_port(value: &str) -> Option<u16> {
    value.trim().parse::<u16>().ok().filter(|p| *p >= 1024)
}

/// The browser arguments of a view: wry's defaults, then the control port when the variable
/// holds a valid one, then the proxy argument. `None` when there is nothing to add to the defaults.
fn args_for(value: Option<&str>, proxy_arg: Option<&str>) -> Option<String> {
    let port = value.and_then(parse_port);
    if port.is_none() && proxy_arg.is_none() {
        return None;
    }
    let mut args = String::from(WRY_DEFAULT_ARGS);
    if let Some(port) = port {
        args.push_str(&format!(" --remote-debugging-port={port} --remote-debugging-address=127.0.0.1"));
    }
    if let Some(proxy) = proxy_arg {
        args.push(' ');
        args.push_str(proxy);
    }
    Some(args)
}

/// Adds the browser arguments to a builder: the control port when `TANDEM_DEVTOOLS_PORT` is
/// set and the network proxy the settings chose. All views must get the same arguments:
/// WebView2 shares one browser process.
pub fn apply(builder: wry::WebViewBuilder) -> wry::WebViewBuilder {
    use wry::WebViewBuilderExtWindows;
    let proxy = crate::net_proxy::current().chromium_arg();
    match args_for(std::env::var("TANDEM_DEVTOOLS_PORT").ok().as_deref(), proxy.as_deref()) {
        Some(args) => builder.with_additional_browser_args(&args),
        None => builder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_or_bad_values_leave_the_defaults() {
        assert_eq!(args_for(None, None), None);
        assert_eq!(args_for(Some("abc"), None), None);
        assert_eq!(args_for(Some("80"), None), None);
        assert_eq!(args_for(Some("70000"), None), None);
    }

    #[test]
    fn a_valid_port_keeps_wry_defaults_and_binds_loopback() {
        let args = args_for(Some(" 9335 "), None).expect("args");
        assert!(args.starts_with(WRY_DEFAULT_ARGS));
        assert!(args.contains("--remote-debugging-port=9335"));
        assert!(args.contains("--remote-debugging-address=127.0.0.1"));
    }

    #[test]
    fn the_proxy_argument_follows_the_defaults_with_or_without_the_port() {
        let only = args_for(None, Some("--proxy-server=http://p.example:80")).expect("args");
        assert_eq!(only, format!("{WRY_DEFAULT_ARGS} --proxy-server=http://p.example:80"));
        let both = args_for(Some("9335"), Some("--no-proxy-server")).expect("args");
        assert!(both.contains("--remote-debugging-port=9335"));
        assert!(both.ends_with(" --no-proxy-server"));
        assert!(both.starts_with(WRY_DEFAULT_ARGS));
    }
}
