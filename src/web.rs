//! What the browser version asks from its page, see `web/page.js`.

unsafe extern "C" {
    fn web_write(file: *const u8, file_len: usize, text: *const u8, text_len: usize) -> i32;
    /// These three keep the answer for `web_take` and return its length, or -1.
    fn web_read(file: *const u8, file_len: usize) -> i32;
    fn web_files() -> i32;
    fn web_language() -> i32;
    fn web_take(to: *mut u8);
    fn web_left_fullscreen() -> i32;
    fn web_unsaved(yes: i32);
}

fn answer(length: i32) -> Option<String> {
    let mut bytes = vec![0; usize::try_from(length).ok()?];
    // The page writes exactly as many bytes as it has promised.
    unsafe { web_take(bytes.as_mut_ptr()) };
    String::from_utf8(bytes).ok()
}

pub fn write(file: &str, text: &str) -> Result<(), String> {
    let done = unsafe { web_write(file.as_ptr(), file.len(), text.as_ptr(), text.len()) };
    if done == 1 { Ok(()) } else { Err(t!("saving.no_storage").into()) }
}

pub fn read(file: &str) -> Result<String, String> {
    answer(unsafe { web_read(file.as_ptr(), file.len()) }).ok_or("not found".into())
}

pub fn exists(file: &str) -> bool {
    read(file).is_ok()
}

/// The newest first.
pub fn files() -> Vec<String> {
    let names = answer(unsafe { web_files() }).unwrap_or_default();
    names.lines().map(String::from).collect()
}

/// Like "ru-RU".
pub fn language() -> String {
    answer(unsafe { web_language() }).unwrap_or_default()
}

/// Whether the browser has left the full screen, or refused it, since the last question.
pub fn left_fullscreen() -> bool {
    unsafe { web_left_fullscreen() == 1 }
}

/// Whether the browser has to ask before it closes the page.
pub fn unsaved(yes: bool) {
    unsafe { web_unsaved(yes as i32) }
}
