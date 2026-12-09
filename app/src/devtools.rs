//! Test-only control port. With `TANDEM_DEVTOOLS_PORT` set, every WebView2 view
//! (the UI and the pages) opens the Chrome DevTools protocol on 127.0.0.1 at that port,
//! so scripts can click menus and take screenshots. Unset, nothing changes.

/// What wry passes to WebView2 when the app gives no arguments of its own.
const WRY_DEFAULT_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// The port from the variable's value, when it is a number in the unprivileged range.
fn parse_port(value: &str) -> Option<u16> {
    value.trim().parse::<u16>().ok().filter(|p| *p >= 1024)
}

/// Browser arguments that open the control port, built from a variable value.
fn args_for(value: Option<&str>) -> Option<String> {
    let port = parse_port(value?)?;
    Some(format!("{WRY_DEFAULT_ARGS} --remote-debugging-port={port} --remote-debugging-address=127.0.0.1"))
}

/// Adds the control port to a builder when `TANDEM_DEVTOOLS_PORT` is set.
/// All views must get the same arguments: WebView2 shares one browser process.
pub fn apply(builder: wry::WebViewBuilder) -> wry::WebViewBuilder {
    use wry::WebViewBuilderExtWindows;
    match args_for(std::env::var("TANDEM_DEVTOOLS_PORT").ok().as_deref()) {
        Some(args) => builder.with_additional_browser_args(&args),
        None => builder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_or_bad_values_leave_the_defaults() {
        assert_eq!(args_for(None), None);
        assert_eq!(args_for(Some("abc")), None);
        assert_eq!(args_for(Some("80")), None);
        assert_eq!(args_for(Some("70000")), None);
    }

    #[test]
    fn a_valid_port_keeps_wry_defaults_and_binds_loopback() {
        let args = args_for(Some(" 9335 ")).expect("args");
        assert!(args.starts_with(WRY_DEFAULT_ARGS));
        assert!(args.contains("--remote-debugging-port=9335"));
        assert!(args.contains("--remote-debugging-address=127.0.0.1"));
    }
}
