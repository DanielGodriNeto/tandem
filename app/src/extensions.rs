//! Browser extensions (WebView2). Every view shares one WebView2 environment, and the
//! environment takes its options once: all views must ask for the same ones, so this
//! switch is applied to the UI view and to every page view, like the `devtools` arguments.

/// Turns extension support on in a view's environment options.
pub fn enable(builder: wry::WebViewBuilder) -> wry::WebViewBuilder {
    use wry::WebViewBuilderExtWindows;
    builder.with_browser_extensions_enabled(true)
}
