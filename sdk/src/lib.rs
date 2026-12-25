//! Write a Wraithgrid plugin in Rust. Implement [`Plugin`], name your type in [`plugin!`], build
//! for `wasm32-unknown-unknown`.
//!
//! ```ignore
//! use wraithgrid_plugin::{plugin, Message, Plugin};
//!
//! #[derive(Default)]
//! struct Hello;
//!
//! impl Plugin for Hello {
//!     fn handle(&mut self, m: Message) {
//!         if let Message::Command { id } = m {
//!             let _ = wraithgrid_plugin::notify(&format!("Hello from {id}"));
//!         }
//!     }
//! }
//!
//! plugin!(Hello);
//! ```

use std::fmt;

pub use serde_json::{json, Value};

/// What the app tells a plugin. More kinds may come with a later minor version: keep a `_` arm.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Message {
    /// The first message of every instance, also after a crash. Read what you stored here.
    Start,
    /// A command of the manifest, from the palette or the `/` menu.
    Command {
        id: String,
    },
    /// A part of the panel was used: its id, and its new value (`null` for a button).
    Action {
        id: String,
        value: Value,
    },
    /// The panel was opened: send it.
    PanelOpened,
    SettingsChanged,
    /// Something of `events` in the manifest happened.
    Event(Value),
    Other(Value),
}

pub trait Plugin: Default {
    fn handle(&mut self, message: Message);
}

/// Why a request was refused: `denied`, `unsupported`, `invalid`, `not_found`, `too_often`,
/// `too_large` or `failed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: String,
    pub message: String,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

pub type Result<T> = std::result::Result<T, Refused>;

/// Sends any request of the interface: `call("storage.keys", json!({}))`.
pub fn call(op: &str, args: Value) -> Result<Value> {
    let mut request = args;
    if !request.is_object() {
        request = json!({});
    }
    request["op"] = op.into();
    let mut reply: Value =
        serde_json::from_slice(&raw::call(request.to_string().as_bytes())).unwrap_or(Value::Null);
    if let Some(e) = reply.get("error") {
        let text = |k: &str| e[k].as_str().unwrap_or_default().to_string();
        return Err(Refused {
            code: text("code"),
            message: text("message"),
        });
    }
    Ok(reply["ok"].take())
}

/// A line in the plugin's log (Settings → Plugins → Log).
pub fn log(text: &str) {
    let _ = call("log", json!({ "text": text }));
}

/// A notice in the window, with the plugin's name. 6 a minute at most.
pub fn notify(text: &str) -> Result<()> {
    call("notify", json!({ "text": text })).map(drop)
}

/// Text for the open chat's message box, unsent. Only right after a click on the plugin.
pub fn draft(text: &str) -> Result<()> {
    call("draft", json!({ "text": text })).map(drop)
}

/// Opens a web page. Only right after a click on the plugin; the user sees the address first.
pub fn open_link(url: &str) -> Result<()> {
    call("open_link", json!({ "url": url })).map(drop)
}

/// Shows the panel: the whole list of its parts.
pub fn set_panel(parts: Vec<Value>) -> Result<()> {
    call("panel.set", json!({ "body": parts })).map(drop)
}

/// The values of the manifest's `settings`.
pub fn settings() -> Value {
    call("settings.get", json!({})).unwrap_or(Value::Null)
}

/// Milliseconds since 1970.
pub fn now_ms() -> i64 {
    call("time.now", json!({}))
        .ok()
        .and_then(|v| v["ms"].as_i64())
        .unwrap_or(0)
}

/// What the plugin keeps between starts: 1 MB in all.
pub mod storage {
    use super::{call, json, Result};

    pub fn get(key: &str) -> Option<String> {
        let v = call("storage.get", json!({ "key": key })).ok()?;
        v.as_str().map(String::from)
    }

    pub fn set(key: &str, value: &str) -> Result<()> {
        call("storage.set", json!({ "key": key, "value": value })).map(drop)
    }

    pub fn remove(key: &str) -> Result<()> {
        call("storage.set", json!({ "key": key, "value": null })).map(drop)
    }
}

#[doc(hidden)]
pub fn read(bytes: &[u8]) -> Message {
    let mut v: Value = serde_json::from_slice(bytes).unwrap_or(Value::Null);
    let id = |v: &Value| v["id"].as_str().unwrap_or_default().to_string();
    match v["type"].as_str() {
        Some("start") => Message::Start,
        Some("command") => Message::Command { id: id(&v) },
        Some("action") => Message::Action {
            id: id(&v),
            value: v["value"].take(),
        },
        Some("panel.opened") => Message::PanelOpened,
        Some("settings.changed") => Message::SettingsChanged,
        Some("event") => Message::Event(v),
        _ => Message::Other(v),
    }
}

/// The interface in bytes: who owns which piece of memory.
#[doc(hidden)]
pub mod raw {
    /// Room for bytes the app is about to write. They are taken back by `take`.
    pub fn alloc(len: u32) -> u32 {
        let v = Vec::<u8>::with_capacity(len.max(1) as usize);
        std::mem::ManuallyDrop::new(v).as_mut_ptr() as usize as u32
    }

    /// # Safety
    /// `ptr` comes from `alloc(len)`, whose `len` bytes the app has written.
    pub unsafe fn take(ptr: u32, len: u32) -> Vec<u8> {
        let (p, len) = (ptr as usize as *mut u8, len as usize);
        Vec::from_raw_parts(p, len, len.max(1))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn call(request: &[u8]) -> Vec<u8> {
        #[link(wasm_import_module = "wraithgrid_v1")]
        extern "C" {
            #[link_name = "call"]
            fn host(ptr: u32, len: u32) -> u64;
        }
        // SAFETY: the app reads `request` and answers with a piece of memory from `alloc`.
        unsafe {
            let packed = host(request.as_ptr() as usize as u32, request.len() as u32);
            take((packed >> 32) as u32, packed as u32)
        }
    }

    /// Off the app (a test on your computer) nothing answers.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn call(_: &[u8]) -> Vec<u8> {
        br#"{"error":{"code":"failed","message":"not in Wraithgrid"}}"#.to_vec()
    }
}

/// Makes `$plugin` the plugin of this module.
#[macro_export]
macro_rules! plugin {
    ($plugin:ty) => {
        thread_local! {
            static PLUGIN: std::cell::RefCell<$plugin> = Default::default();
        }

        #[no_mangle]
        pub extern "C" fn wg_alloc(len: u32) -> u32 {
            $crate::raw::alloc(len)
        }

        /// # Safety
        /// Called by Wraithgrid only, with bytes it wrote to `wg_alloc`'s place.
        #[no_mangle]
        pub unsafe extern "C" fn wg_handle(ptr: u32, len: u32) -> u64 {
            let message = $crate::read(&$crate::raw::take(ptr, len));
            PLUGIN.with(|p| $crate::Plugin::handle(&mut *p.borrow_mut(), message));
            0
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_read() {
        assert_eq!(read(br#"{"type":"start"}"#), Message::Start);
        assert_eq!(
            read(br#"{"type":"action","id":"a","value":true}"#),
            Message::Action {
                id: "a".into(),
                value: true.into()
            }
        );
        assert!(matches!(read(br#"{"type":"later"}"#), Message::Other(_)));
        assert!(matches!(read(b"x"), Message::Other(_)));
    }

    #[test]
    fn a_refusal_is_an_error() {
        assert_eq!(notify("x").unwrap_err().code, "failed");
    }
}
