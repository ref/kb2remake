//! The words of the game. Every text lives in a file of its language in
//! `assets/lang`, never in the code: `t!("town.workers")` gives a text,
//! `t!("town.title", name = "Accra")` fills its places in.
//!
//! The files are built in. A developer's build (without `--release`) reads the
//! folder again at the start, so a corrected text needs no new build.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Language {
    English,
    Russian,
}

/// By language: the name of its file and the file itself.
const FILES: [(&str, &str); 2] = [
    ("en", include_str!("../assets/lang/en.txt")),
    ("ru", include_str!("../assets/lang/ru.txt")),
];

type Book = HashMap<String, &'static str>;

static BOOKS: LazyLock<[Book; 2]> = LazyLock::new(|| {
    FILES.map(|(name, built_in)| {
        let corrected = corrected(name);
        let texts = [built_in, &corrected].into_iter().flat_map(entries);
        texts.map(|(k, v)| (k, &*v.leak())).collect()
    })
});

/// The file as it is now in the project of the developer.
#[cfg(all(debug_assertions, not(test)))]
fn corrected(name: &str) -> String {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/lang");
    std::fs::read_to_string(format!("{folder}/{name}.txt")).unwrap_or_default()
}

/// The game of a player and the tests know only what is built in.
#[cfg(not(all(debug_assertions, not(test))))]
fn corrected(_: &str) -> String {
    String::new()
}

thread_local! {
    /// The game has one thread; tests get a language each.
    static CURRENT: Cell<Language> = const { Cell::new(Language::English) };
}

pub fn speak(language: Language) {
    CURRENT.set(language);
}

/// Reads a file of texts: `[section]`, then `key = text`. A line that starts
/// with `|` continues the text on a new line, one with `+` on the same line: the
/// window breaks it where it is full. `#` starts a comment.
fn entries(file: &str) -> Vec<(String, String)> {
    let mut section = "";
    let mut found: Vec<(String, String)> = vec![];
    for line in file.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim();
        } else if let Some(more) = line.strip_prefix('|') {
            if let Some((_, text)) = found.last_mut() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(more.strip_prefix(' ').unwrap_or(more));
            }
        } else if let Some(more) = line.strip_prefix('+') {
            if let Some((_, text)) = found.last_mut() {
                text.push(' ');
                text.push_str(more.trim_start());
            }
        } else if let Some((key, text)) = line.split_once('=').filter(|_| !line.starts_with('#')) {
            found.push((format!("{section}.{}", key.trim()), text.trim().into()));
        }
    }
    found
}

/// A text by its key. A text that is missing shows its key.
pub fn get(key: &'static str) -> &'static str {
    find(key).unwrap_or(key)
}

fn find(key: &str) -> Option<&'static str> {
    let book = |language: Language| BOOKS[language as usize].get(key).copied();
    book(CURRENT.get()).or_else(|| book(Language::English))
}

/// One of the numbered texts of a section, counted from 0; in the file from 1.
pub fn nth(section: &str, n: usize) -> &'static str {
    find(&format!("{section}.{}", n + 1)).unwrap_or("?")
}

/// Fills the places of a text: `{name}` becomes the value, and
/// `{name:move|moves}` the form of the word that suits the number.
pub fn fill(key: &'static str, values: &[(&str, &dyn Display)]) -> String {
    let mut rest = get(key);
    let mut out = String::new();
    while let Some((before, after)) = rest.split_once('{') {
        let Some((place, tail)) = after.split_once('}') else { break };
        let (name, forms) = place.split_once(':').map_or((place, None), |(n, f)| (n, Some(f)));
        out.push_str(before);
        match (values.iter().find(|v| v.0 == name), forms) {
            (Some((_, value)), None) => out.push_str(&value.to_string()),
            (Some((_, value)), Some(forms)) => {
                let forms: Vec<_> = forms.split('|').collect();
                let form = plural(CURRENT.get(), value.to_string().parse().unwrap_or(0));
                out.push_str(forms[form.min(forms.len() - 1)]);
            }
            (None, _) => out.push_str(&format!("{{{place}}}")),
        }
        rest = tail;
    }
    out + rest
}

/// Which form of a word goes with a number.
fn plural(language: Language, n: i64) -> usize {
    match (language, n.abs() % 100, n.abs() % 10) {
        (Language::English, ..) => (n != 1) as usize,
        (Language::Russian, 11..=14, _) => 2,
        (Language::Russian, _, 1) => 0,
        (Language::Russian, _, 2..=4) => 1,
        _ => 2,
    }
}

macro_rules! t {
    ($key:expr) => { $crate::lang::get($key) };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::lang::fill($key, &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn book(language: Language) -> Vec<(String, String)> {
        entries(FILES[language as usize].1)
    }

    /// The names of the places of a text.
    fn places(text: &str) -> BTreeSet<&str> {
        let inside = text.split('{').skip(1).map(|p| p.split_once('}').expect("a closed place").0);
        inside.map(|p| p.split(':').next().unwrap()).collect()
    }

    fn sources(folder: &std::path::Path, out: &mut String) {
        for file in std::fs::read_dir(folder).unwrap().flatten() {
            let path = file.path();
            if path.is_dir() {
                sources(&path, out);
            } else if path.file_name().is_some_and(|n| n != "lang.rs") {
                out.push_str(&std::fs::read_to_string(path).unwrap());
            }
        }
    }

    #[test]
    fn a_text_goes_on_in_the_same_line_or_in_a_new_one() {
        let text = &entries("[a]\nb = One\n+ two\n|\n| three = 3\n+ four")[0];
        assert_eq!(*text, ("a.b".to_string(), "One two\n\nthree = 3 four".to_string()));
    }

    #[test]
    fn the_languages_have_the_same_texts_with_the_same_places() {
        let (english, russian) = (book(Language::English), book(Language::Russian));
        let keys = |b: &[(String, String)]| b.iter().map(|e| e.0.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&english), keys(&russian));
        assert_eq!(keys(&english).len(), keys(&english).iter().collect::<BTreeSet<_>>().len());
        for ((key, one), (_, other)) in english.iter().zip(&russian) {
            assert_eq!(places(one), places(other), "{key}");
            assert!(!one.is_empty() && !other.is_empty(), "{key}");
            for (text, forms) in [(one, 2), (other, 3)] {
                for place in text.split('{').skip(1).filter_map(|p| p.split_once('}')?.0.split_once(':')) {
                    assert_eq!(place.1.split('|').count(), forms, "{key}");
                }
            }
        }
    }

    /// A letter the font does not know would be an empty box on the screen.
    #[test]
    fn the_font_has_every_letter() {
        let known = letters(crate::hud::FONT);
        for (file, text) in FILES {
            let missing: BTreeSet<_> = text.chars().filter(|&c| c != '\n' && !known.contains(&(c as u32))).collect();
            assert!(missing.is_empty(), "{file}: {missing:?}");
        }
    }

    /// The characters of a font written by `tools/cyrillic_font.py`: its table
    /// `cmap` has one part, a list of the ends and a list of the starts of runs.
    fn letters(font: &[u8]) -> BTreeSet<u32> {
        let two = |at: usize| u16::from_be_bytes([font[at], font[at + 1]]) as usize;
        let four = |at: usize| two(at) << 16 | two(at + 2);
        let entry = (0..two(4)).map(|n| 12 + 16 * n).find(|&at| &font[at..at + 4] == b"cmap").unwrap();
        let part = four(entry + 8) + 20;
        let size = two(part + 6);
        let runs = (0..size).step_by(2).map(|n| (two(part + 16 + size + n) as u32, two(part + 14 + n) as u32));
        runs.filter(|run| run.1 != 0xFFFF).flat_map(|(first, last)| first..=last).collect()
    }

    #[test]
    fn the_code_and_the_files_know_the_same_keys() {
        let mut code = String::new();
        sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut code);
        let english = book(Language::English);
        for (key, _) in &english {
            let (section, name) = key.split_once('.').unwrap();
            let used = match name.parse::<usize>() {
                Ok(_) => code.contains(&format!("nth(\"{section}\"")),
                Err(_) => code.contains(&format!("\"{key}\"")),
            };
            assert!(used, "nobody uses {key}");
        }
        // Every call of the macro names a key and all places of its text.
        // `concat!(` ends like it.
        let whole = |at: usize| !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        let calls = code.match_indices("t!(").filter(|c| whole(c.0));
        let calls = calls.map(|(at, call)| code[at + call.len()..].trim_start());
        for call in calls.filter(|c| c.starts_with('"')) {
            let mut parts = call[1..].splitn(2, '"');
            let (key, rest) = (parts.next().unwrap(), parts.next().unwrap());
            if !key.contains('.') || key.contains([' ', '{']) {
                continue;
            }
            let text = english.iter().find(|e| e.0 == key);
            let (_, text) = text.unwrap_or_else(|| panic!("there is no text {key}"));
            for place in places(text) {
                let near: String = rest.chars().take(700).collect();
                assert!(near.contains(&format!("{place} = ")), "{key} without {place}");
            }
        }
    }

    #[test]
    fn numbers_choose_the_form_of_a_word() {
        let forms = |language, numbers: [i64; 6]| numbers.map(|n| plural(language, n));
        assert_eq!(forms(Language::English, [0, 1, 2, 11, 21, 101]), [1, 0, 1, 1, 1, 1]);
        assert_eq!(forms(Language::Russian, [1, 2, 5, 11, 21, 112]), [0, 1, 2, 2, 0, 2]);
        assert_eq!(t!("map.cost", n = 1), "1 day");
        assert_eq!(t!("map.cost", n = 30), "30 days");
    }

    #[test]
    fn a_text_may_have_several_lines_and_comments() {
        let file = "# note\n[a]\nb = one\n| two\n|\n|   three\nc =\n| four = 4\n";
        let expected = [("a.b", "one\ntwo\n\n  three"), ("a.c", "four = 4")];
        assert_eq!(entries(file), expected.map(|(k, v)| (k.to_string(), v.to_string())));
    }
}
