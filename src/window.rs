use crate::{errors, socket::Socket};
use serde::{Deserialize, Deserializer};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Deserialize, Default)]
pub struct Window {
    #[serde(deserialize_with = "app_id_check")]
    pub app_id: String,
    pub title: String,
    #[serde(default = "current_time")]
    pub focus_time: u32,
    focused: Option<bool>,
    visible: Option<bool>,
}

fn app_id_check<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let mut value = String::deserialize(deserializer)?;
    if value.trim().is_empty() {
        value = "Unknown".to_string();
    } else if value.len() > 50 {
        value.truncate(47);
        value.push_str("...");
    }
    Ok(value)
}

impl Window {
    pub fn get_niri_window() -> errors::Result<Self> {
        let mut buf = Socket::connect()?.send("\"FocusedWindow\"\n")?;
        for _ in 0..2 {
            buf.drain(..buf.find(':').unwrap_or_default() + 1);
            buf.pop();
        }
        buf.pop();
        let window: Self = serde_json::from_str(&buf)?;
        Ok(window)
    }

    pub fn from_vec(windows: Vec<Window>) -> Option<Window> {
        windows.into_iter().find_map(|w| {
            if (w.focused, w.visible) == (Some(true), Some(true)) {
                Some(w)
            } else {
                None
            }
        })
    }
}

impl PartialEq<Window> for Window {
    fn eq(&self, other: &Self) -> bool {
        self.app_id == other.app_id
    }
}

pub fn current_time() -> u32 {
    let current_u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time error!")
        .as_secs();
    u32::try_from(current_u64).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use crate::window::{Window, current_time};
    use serde_json::json;

    #[test]
    fn app_id_check() {
        let json_empty = json!({
            "app_id": "",
            "title": "",
        });
        let json_big = json!({
            "app_id": "123456789123456789123456789123456789123456789123456789",
            "title": "",
        });
        let window_empty: Window = serde_json::from_value(json_empty).unwrap();
        let window_large: Window = serde_json::from_value(json_big).unwrap();
        assert!(!window_empty.app_id.is_empty());
        assert!(window_large.app_id.len() == 50);
    }

    #[test]
    fn time_test() {
        let json = json!({
            "app_id": "",
            "title": "",
        });
        let window: Window = serde_json::from_value(json).unwrap();
        assert!(window.focus_time == current_time());
        assert!(window.focus_time != 0);
    }
}
