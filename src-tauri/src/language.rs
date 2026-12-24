#[cfg(windows)]
pub fn system_language() -> Option<&'static str> {
    // LANGID stores the primary language in its low ten bits.
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    Some(if id & 0x03ff == 0x09 { "en" } else { "es" })
}

#[cfg(not(windows))]
pub fn system_language() -> Option<&'static str> {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())?;
    match locale.split(['.', '_', '-']).next()? {
        "C" | "POSIX" => None,
        "en" => Some("en"),
        _ => Some("es"),
    }
}

pub fn native_text(spanish: &'static str, english: &'static str) -> &'static str {
    if system_language() == Some("en") {
        english
    } else {
        spanish
    }
}
