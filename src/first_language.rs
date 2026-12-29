//! The language of the first start, before the player has chosen one: Russian on a
//! system that speaks Russian to its user, English on any other.

use crate::lang::Language;

/// `code` is like "ru", "ru-RU" or "ru_RU.UTF-8".
#[cfg(any(test, not(windows)))]
fn of_code(code: &str) -> Language {
    let word = code.split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or_default();
    if word.eq_ignore_ascii_case("ru") { Language::Russian } else { Language::English }
}

/// The first of the preferred languages in the settings of the Mac.
#[cfg(target_os = "macos")]
pub fn of_system() -> Language {
    use std::ffi::{CStr, c_char, c_void};

    const UTF8: u32 = 0x0800_0100;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyPreferredLanguages() -> *const c_void;
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
        fn CFStringGetCString(text: *const c_void, to: *mut c_char, size: isize, encoding: u32) -> u8;
        fn CFRelease(object: *const c_void);
    }

    let mut code = [0 as c_char; 64];
    // The array owns its strings, and it is released only after the copy.
    unsafe {
        let languages = CFLocaleCopyPreferredLanguages();
        if languages.is_null() {
            return Language::English;
        }
        let copied = CFArrayGetCount(languages) > 0
            && CFStringGetCString(CFArrayGetValueAtIndex(languages, 0), code.as_mut_ptr(), 64, UTF8) != 0;
        CFRelease(languages);
        if !copied {
            return Language::English;
        }
        of_code(&CStr::from_ptr(code.as_ptr()).to_string_lossy())
    }
}

/// The language of the windows and menus, not the one of dates and numbers.
#[cfg(windows)]
pub fn of_system() -> Language {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    of_number(unsafe { GetUserDefaultUILanguage() })
}

/// Windows numbers the languages in the lower ten bits, the countries above them.
#[cfg(any(test, windows))]
fn of_number(number: u16) -> Language {
    if number & 0x3ff == 0x19 { Language::Russian } else { Language::English }
}

/// The first of the preferred languages in the browser.
#[cfg(target_arch = "wasm32")]
pub fn of_system() -> Language {
    of_code(&crate::web::language())
}

#[cfg(not(any(windows, target_os = "macos", target_arch = "wasm32")))]
pub fn of_system() -> Language {
    of_variables(|name| std::env::var(name).ok())
}

/// The first one that is set decides, as for other programs.
#[cfg(any(test, not(any(windows, target_os = "macos", target_arch = "wasm32"))))]
fn of_variables(variable: impl Fn(&str) -> Option<String>) -> Language {
    let set = |name: &&str| variable(name).filter(|value| !value.is_empty());
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(set).map_or(Language::English, |code| of_code(&code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_russian_system_begins_in_russian() {
        for code in ["ru", "ru-RU", "ru-US", "ru_RU.UTF-8", "RU"] {
            assert_eq!(of_code(code), Language::Russian, "{code}");
        }
        for code in ["", "C", "C.UTF-8", "en-US", "en-RU", "uk-UA", "run", "rue"] {
            assert_eq!(of_code(code), Language::English, "{code}");
        }
        assert_eq!(of_number(0x0419), Language::Russian);
        assert_eq!(of_number(0x0819), Language::Russian);
        for number in [0x0409, 0x0422, 0x0407, 0] {
            assert_eq!(of_number(number), Language::English, "{number:x}");
        }
    }

    #[test]
    fn the_first_variable_that_is_set_decides() {
        let told = |set: &[(&str, &str)]| {
            of_variables(|name| set.iter().find(|(n, _)| *n == name).map(|(_, value)| value.to_string()))
        };
        assert_eq!(told(&[]), Language::English);
        assert_eq!(told(&[("LANG", "ru_RU.UTF-8")]), Language::Russian);
        assert_eq!(told(&[("LC_ALL", ""), ("LANG", "ru_RU.UTF-8")]), Language::Russian);
        assert_eq!(told(&[("LC_ALL", "en_US.UTF-8"), ("LANG", "ru_RU.UTF-8")]), Language::English);
        assert_eq!(told(&[("LC_MESSAGES", "ru_RU"), ("LANG", "en_US")]), Language::Russian);
    }

    /// The answer depends on the computer; the question must not fail on any.
    #[test]
    fn the_system_can_be_asked() {
        println!("The first start here speaks {:?}", of_system());
    }
}
