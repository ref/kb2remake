//! Keys and the mouse, one frame at a time. Developer runs feed keys from the
//! command line instead and take a picture at the end.

use macroquad::prelude::*;
use std::collections::VecDeque;

/// Frames between the keys of a script.
const SCRIPT_PACE: u32 = 12;
/// Frames before the picture is taken after the last key.
const SETTLE: u32 = 60;
/// "Wait" in a script: lets the animations finish.
const PAUSE: KeyCode = KeyCode::Unknown;
const PAUSE_FRAMES: u32 = 240;

#[derive(Default)]
pub struct Input {
    pub key: Option<KeyCode>,
    pub click: bool,
    pub right_click: bool,
    pub mouse: Vec2,
    pub mouse_moved: bool,
    pub wheel: f32,
    script: VecDeque<KeyCode>,
    screenshot: Option<String>,
    /// Frames between the last key and the picture.
    pub settle: u32,
    idle: u32,
    pause: u32,
    /// A scripted run with the settings of the player, which it may change.
    pub with_prefs: bool,
    /// Frames left for the random player.
    pub monkey: u32,
}

impl Input {
    /// `script` is a list of key names or letters, such as "Right Right m Esc".
    pub fn new(script: Option<String>, screenshot: Option<String>) -> Self {
        let script = script.unwrap_or_default().split_whitespace().map(named_key).collect();
        Input { script, screenshot, settle: SETTLE, ..Default::default() }
    }
    pub fn is_scripted(&self) -> bool {
        self.screenshot.is_some()
    }
    pub fn keeps_prefs(&self) -> bool {
        self.with_prefs || !self.is_scripted()
    }
    /// Finishes the frame and reads what the player did.
    pub async fn next(&mut self) {
        self.idle += 1;
        if self.script.is_empty()
            && self.idle > self.settle
            && self.monkey == 0
            && let Some(file) = &self.screenshot
        {
            get_screen_data().export_png(file);
            std::process::exit(0);
        }
        next_frame().await;
        self.key = get_last_key_pressed();
        if self.is_scripted() {
            self.key = None;
            if self.pause > 0 {
                self.pause -= 1;
            } else if self.idle.is_multiple_of(SCRIPT_PACE) && !self.script.is_empty() {
                self.key = self.script.pop_front();
                self.idle = 0;
                if self.key == Some(PAUSE) {
                    (self.key, self.pause) = (None, PAUSE_FRAMES);
                }
            }
        }
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.right_click = is_mouse_button_pressed(MouseButton::Right);
        self.wheel = mouse_wheel().1;
        let mouse = Vec2::from(mouse_position());
        self.mouse_moved = mouse != self.mouse;
        self.mouse = mouse;
        if self.monkey > 0 {
            self.monkey -= 1;
            self.play_at_random();
        }
    }
    /// Presses keys and clicks without thinking: finds crashes and dead ends.
    fn play_at_random(&mut self) {
        (self.key, self.click, self.right_click) = (None, false, false);
        if !self.monkey.is_multiple_of(3) {
            return;
        }
        use KeyCode::*;
        const OFTEN: [KeyCode; 12] =
            [Up, Down, Left, Right, Kp7, Kp9, Kp1, Kp3, Enter, Escape, Tab, Space];
        match rand::gen_range(0, 100) {
            0..=54 => self.key = Some(OFTEN[rand::gen_range(0, OFTEN.len())]),
            55..=84 => self.key = Some(KEYS[rand::gen_range(0, KEYS.len())].0),
            85 => self.key = Some([F10, Backspace, Minus][rand::gen_range(0, 3)]),
            86..=97 => {
                self.mouse = vec2(
                    rand::gen_range(0.0, screen_width()),
                    rand::gen_range(0.0, screen_height()),
                );
                (self.click, self.mouse_moved) = (true, true);
            }
            _ => self.right_click = true,
        }
    }
    /// The direction held on the keyboard, or pressed since the last frame.
    pub fn direction(&self) -> (i32, i32) {
        self.arrows(is_key_down)
    }
    /// The direction of the arrows pressed since the last frame.
    pub fn pressed_direction(&self) -> (i32, i32) {
        self.arrows(is_key_pressed)
    }
    fn arrows(&self, active: impl Fn(KeyCode) -> bool) -> (i32, i32) {
        let down = |leads: fn(i32, i32) -> bool| {
            let on = |k: KeyCode| active(k) || self.key == Some(k);
            ARROWS.iter().any(|&(k, (dx, dy))| leads(dx, dy) && on(k)) as i32
        };
        (down(|x, _| x > 0) - down(|x, _| x < 0), down(|_, y| y > 0) - down(|_, y| y < 0))
    }
}

/// The arrows and the number pad.
const ARROWS: [(KeyCode, (i32, i32)); 16] = {
    use KeyCode::*;
    [
        (Left, (-1, 0)), (Right, (1, 0)), (Up, (0, -1)), (Down, (0, 1)),
        (Home, (-1, -1)), (PageUp, (1, -1)), (End, (-1, 1)), (PageDown, (1, 1)),
        (Kp4, (-1, 0)), (Kp6, (1, 0)), (Kp8, (0, -1)), (Kp2, (0, 1)),
        (Kp7, (-1, -1)), (Kp9, (1, -1)), (Kp1, (-1, 1)), (Kp3, (1, 1)),
    ]
};

/// Where a key of the arrows or of the number pad leads.
pub fn direction(key: KeyCode) -> (i32, i32) {
    ARROWS.iter().find(|a| a.0 == key).map_or((0, 0), |a| a.1)
}

fn named_key(name: &str) -> KeyCode {
    use KeyCode::*;
    match name {
        "Left" => Left,
        "Right" => Right,
        "Up" => Up,
        "Down" => Down,
        "Enter" => Enter,
        "Esc" => Escape,
        "Space" => Space,
        "Tab" => Tab,
        "F10" => F10,
        "UpLeft" => Kp7,
        "UpRight" => Kp9,
        "DownLeft" => Kp1,
        "DownRight" => Kp3,
        "Wait" => PAUSE,
        _ => {
            let wanted = name.chars().next().expect("a key has a name");
            KEYS.iter().find(|k| k.1 == wanted).expect("a letter or a digit").0
        }
    }
}

const KEYS: [(KeyCode, char); 46] = {
    use KeyCode::*;
    [
        (A, 'a'), (B, 'b'), (C, 'c'), (D, 'd'), (E, 'e'), (F, 'f'), (G, 'g'), (H, 'h'),
        (I, 'i'), (J, 'j'), (K, 'k'), (L, 'l'), (M, 'm'), (N, 'n'), (O, 'o'), (P, 'p'),
        (Q, 'q'), (R, 'r'), (S, 's'), (T, 't'), (U, 'u'), (V, 'v'), (W, 'w'), (X, 'x'),
        (Y, 'y'), (Z, 'z'), (Key0, '0'), (Key1, '1'), (Key2, '2'), (Key3, '3'), (Key4, '4'),
        (Key5, '5'), (Key6, '6'), (Key7, '7'), (Key8, '8'), (Key9, '9'), (Kp0, '0'),
        (Kp1, '1'), (Kp2, '2'), (Kp3, '3'), (Kp4, '4'), (Kp5, '5'), (Kp6, '6'), (Kp7, '7'),
        (Kp8, '8'), (Kp9, '9'),
    ]
};

/// The letter or digit of a key, or a tab, whatever keyboard layout is on.
pub fn letter(key: KeyCode) -> Option<char> {
    if key == KeyCode::Tab {
        return Some('\t');
    }
    KEYS.iter().find(|k| k.0 == key).map(|k| k.1)
}
