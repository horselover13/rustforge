// Logging, build identification, and the mod's own identity and log paths.

#![allow(dead_code)]

use super::HellForgeApi;
use super::util::string_from_ptr_or_empty;
use std::ffi::CString;

impl HellForgeApi {
    /// Writes `msg` to the mod's own log in the session folder.
    ///
    /// A `%` in the message is logged as text, not read as a format directive.
    pub fn log(&self, msg: &str) {
        self.log_line(msg);
    }

    /// Writes an already-formatted `msg` to the mod's log.
    ///
    /// This is [`log`](Self::log); the name marks a message built with `format!`.
    pub fn log_fmt(&self, msg: &str) {
        self.log_line(msg);
    }

    fn log_line(&self, msg: &str) {
        // `log` is a printf-style function: pass the message as data so a `%`
        // in it is not read as a format directive, and keep it NUL-terminated.
        let Ok(c_msg) = CString::new(msg) else {
            eprintln!("[HellForge] {msg}");
            return;
        };

        let api = self.raw_api();
        if let Some(log_fn) = api.log.as_ref() {
            unsafe { (log_fn)(self.mod_handle(), c"%s".as_ptr(), c_msg.as_ptr()) };
        } else {
            eprintln!("[HellForge] {}", msg);
        }
    }

    /// The supported game build (`"25480438"`), or `""` when unknown.
    pub fn get_build(&self) -> String {
        let Some(build_fn) = self.raw_api().build_id else {
            return String::new();
        };

        let c_build_id = unsafe { build_fn() };
        if c_build_id.is_null() {
            String::new()
        } else {
            unsafe { std::ffi::CStr::from_ptr(c_build_id) }
                .to_string_lossy()
                .into_owned()
        }
    }

    /// The mod's own id (UTF-8), or `""` when it is not known.
    pub fn mod_id(&self) -> String {
        let Some(mod_id) = self.raw_api().mod_id else {
            return String::new();
        };

        unsafe { string_from_ptr_or_empty(mod_id(self.mod_handle())) }
    }

    /// The mod's own folder (UTF-8), or `""` when it is not known.
    pub fn mod_folder(&self) -> String {
        let Some(mod_folder) = self.raw_api().mod_folder else {
            return String::new();
        };

        unsafe { string_from_ptr_or_empty(mod_folder(self.mod_handle())) }
    }

    /// The mod's last log line, which often says why the call that just
    /// returned 0 was refused.
    pub fn last_log(&self) -> String {
        if !self.supports(6) {
            return String::new();
        }

        let Some(last_log) = self.raw_api().last_log else {
            return String::new();
        };

        unsafe { string_from_ptr_or_empty(last_log(self.mod_handle())) }
    }

    /// The session's logs folder (UTF-8: `modloader.log` and every
    /// `mod-<id>.log`), or `""` when it is not known.
    pub fn logs_folder(&self) -> String {
        if !self.supports(6) {
            return String::new();
        }

        let Some(logs_folder) = self.raw_api().logs_folder else {
            return String::new();
        };

        unsafe { string_from_ptr_or_empty(logs_folder(self.mod_handle())) }
    }
}
