//! Tiny hand-rolled runtime lookup for the embedded Simplified Chinese UI catalog.
//!
//! English remains the default and fallback language: [`tr`] only reads the embedded JSON
//! when the selected language is `zh-CN`, and callers always supply the English fallback text.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::protocol::ZH_CN_JSON;

fn zh_cn_catalog() -> &'static HashMap<String, String> {
    static CATALOG: OnceLock<HashMap<String, String>> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(ZH_CN_JSON).unwrap_or_default())
}

/// Looks up `key` in the `zh-CN` catalog; returns `None` for English or missing keys.
#[must_use]
pub fn tr(language: &str, key: &str) -> Option<&'static str> {
    if language == "zh-CN" {
        zh_cn_catalog().get(key).map(String::as_str)
    } else {
        None
    }
}

/// Returns the localized string for `key`, falling back to the provided English `fallback`.
#[must_use]
pub fn tr_or<'a>(language: &str, key: &str, fallback: &'a str) -> &'a str {
    tr(language, key).unwrap_or(fallback)
}

/// Looks up `key` and replaces simple `{name}` placeholders from `args`.
#[must_use]
pub fn tr_fmt(language: &str, key: &str, fallback: &str, args: &[(&str, &str)]) -> String {
    let mut out = tr_or(language, key, fallback).to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_uses_fallback_and_zh_cn_reads_catalog() {
        assert_eq!(tr("en", "tray.exit"), None);
        assert_eq!(tr_or("en", "tray.exit", "Exit"), "Exit");
        assert_eq!(tr("zh-CN", "tray.exit"), Some("退出"));
        assert_eq!(
            tr_fmt(
                "zh-CN",
                "tray.tooltip",
                "frame-rust — {title}",
                &[("title", "Aurora")]
            ),
            "frame-rust — Aurora"
        );
    }
}
