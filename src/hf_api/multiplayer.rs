// Multiplayer: mod sync and the lobby browser.
//
// The mod message and shared-table channel (send, share_set, share_get,
// share_row, on_message, on_share) is in `crate::hf_net`.

#![allow(dead_code)]

use super::{
    HellForgeApi,
    util::{cstring, string_from_array},
};
use crate::rust_ffi::{HfBrowseLobby, HfBrowseState, HfSyncMod, HfSyncState};

/// The current mod-sync offer (`sync_state`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncState {
    /// `HF_SYNC_*`.
    pub state: u32,
    /// The offer's version, which `sync_answer` names.
    pub version: u32,
    /// The mods [`sync_mod`](HellForgeApi::sync_mod) lists.
    pub mods: u32,
    /// The bytes to download.
    pub bytes: u64,
    /// Downloaded so far.
    pub done: u64,
    /// The host's name (UTF-8).
    pub host: String,
    /// What the backend says about it (UTF-8), or `""`.
    pub message: String,
    /// `HF_SYNC_LIVE` (an older loader leaves it 0).
    pub flags: u32,
}

impl SyncState {
    fn from_raw(raw: &HfSyncState) -> Self {
        SyncState {
            state: raw.state,
            version: raw.version,
            mods: raw.mods,
            bytes: raw.bytes,
            done: raw.done,
            host: string_from_array(&raw.host),
            message: string_from_array(&raw.message),
            flags: raw.flags,
        }
    }
}

/// One mod of an offer (`sync_mod`): what happens to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncMod {
    /// `HF_SYNC_MOD_*`.
    pub action: u32,
    /// `HF_SYNC_CLASS_*`.
    pub kind: u32,
    /// `HF_SYNC_FLAG_STRANGER`, `HF_SYNC_FLAG_SANDBOX_ONLY`.
    pub flags: u32,
    /// Its size.
    pub bytes: u64,
    /// Its id.
    pub id: String,
    /// Its name (UTF-8).
    pub name: String,
    /// Its version.
    pub version: String,
    /// Where players get it: an `https://` address, or `""`.
    pub url: String,
}

impl SyncMod {
    fn from_raw(raw: &HfSyncMod) -> Self {
        SyncMod {
            action: raw.action,
            kind: raw.kind,
            flags: raw.flags,
            bytes: raw.bytes,
            id: string_from_array(&raw.id),
            name: string_from_array(&raw.name),
            version: string_from_array(&raw.version),
            url: string_from_array(&raw.url),
        }
    }
}

/// The lobby browser's state (`browse_state`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowseState {
    /// `HF_BROWSE_*`.
    pub state: u32,
    /// The list's version, a new one with every search.
    pub version: u32,
    /// The lobbies [`browse_lobby`](HellForgeApi::browse_lobby) lists.
    pub lobbies: u32,
    /// How many times the ship's information terminal opened the browser.
    pub terminal: u32,
    /// What the backend says about it (UTF-8), or `""`.
    pub message: String,
    /// `HF_BROWSE_CAMERA_*`: the terminal's camera.
    pub camera: u32,
    /// The id of the mod that claimed the browser, or `""`.
    pub owner: String,
}

impl BrowseState {
    fn from_raw(raw: &HfBrowseState) -> Self {
        BrowseState {
            state: raw.state,
            version: raw.version,
            lobbies: raw.lobbies,
            terminal: raw.terminal,
            message: string_from_array(&raw.message),
            camera: raw.camera,
            owner: string_from_array(&raw.owner),
        }
    }
}

/// One lobby of the browser's list (`browse_lobby`): what joining it would
/// take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowseLobby {
    /// `HF_LOBBY_*`.
    pub verdict: u32,
    /// `HF_LOBBY_FLAG_*`.
    pub flags: u32,
    /// Its players now.
    pub members: u32,
    /// Its player limit.
    pub max_members: u32,
    /// 1 and up, or -1 when not known.
    pub difficulty: i32,
    /// The planet's index, or -1 when not known.
    pub planet: i32,
    /// The host's shared mods.
    pub mods: u32,
    /// To download before joining (`HF_LOBBY_DOWNLOAD`).
    pub download_bytes: u64,
    /// What `HF_BROWSE_JOIN` names.
    pub lobby_id: String,
    /// The host's name (UTF-8), or `""`.
    pub host: String,
    /// Why it cannot be joined (UTF-8), or `""`.
    pub reason: String,
    /// The players' names, comma separated (UTF-8), or `""`.
    pub players: String,
    /// The host's shared mods a join would change (UTF-8), or `""`.
    pub mod_list: String,
    /// `HF_LOBBY_FIX_*`: the player's setting that would let it in.
    pub fix: u32,
}

impl BrowseLobby {
    fn from_raw(raw: &HfBrowseLobby) -> Self {
        BrowseLobby {
            verdict: raw.verdict,
            flags: raw.flags,
            members: raw.members,
            max_members: raw.max_members,
            difficulty: raw.difficulty,
            planet: raw.planet,
            mods: raw.mods,
            download_bytes: raw.download_bytes,
            lobby_id: string_from_array(&raw.lobby_id),
            host: string_from_array(&raw.host),
            reason: string_from_array(&raw.reason),
            players: string_from_array(&raw.players),
            mod_list: string_from_array(&raw.mod_list),
            fix: raw.fix,
        }
    }
}

impl HellForgeApi {
    /// The current mod-sync offer.
    ///
    /// Returns `None` when there is no offer (solo, or no backend connected).
    pub fn sync_state(&self) -> Option<SyncState> {
        if !self.supports(14) {
            return None;
        }

        let sync_state = self.raw_api().sync_state?;
        let mut out: HfSyncState = unsafe { std::mem::zeroed() };
        out.size = std::mem::size_of::<HfSyncState>() as u32;

        (unsafe { sync_state(self.mod_handle(), &mut out) } != 0).then(|| SyncState::from_raw(&out))
    }

    /// The `index`-th mod of the current sync offer.
    ///
    /// Returns `None` past the last mod.
    pub fn sync_mod(&self, index: u32) -> Option<SyncMod> {
        if !self.supports(14) {
            return None;
        }

        let sync_mod = self.raw_api().sync_mod?;
        let mut out: HfSyncMod = unsafe { std::mem::zeroed() };
        out.size = std::mem::size_of::<HfSyncMod>() as u32;

        (unsafe { sync_mod(self.mod_handle(), index, &mut out) } != 0)
            .then(|| SyncMod::from_raw(&out))
    }

    /// Sends the player's answer to a sync offer.
    ///
    /// `mod_id` names the mod for `HF_SYNC_BLOCK`, `HF_SYNC_TRUST` and
    /// `HF_SYNC_OPEN`; pass `None` for the other answers.
    ///
    /// Returns `true` when the answer was sent.
    pub fn sync_answer(&self, version: u32, answer: u32, mod_id: Option<&str>) -> bool {
        if !self.supports(14) {
            return false;
        }

        let Some(sync_answer) = self.raw_api().sync_answer else {
            return false;
        };

        let mod_id = match mod_id {
            Some(mod_id) => match cstring(mod_id) {
                Some(mod_id) => Some(mod_id),
                None => return false,
            },
            None => None,
        };
        let mod_id = mod_id
            .as_ref()
            .map_or(std::ptr::null(), |mod_id| mod_id.as_ptr());

        unsafe { sync_answer(self.mod_handle(), version, answer, mod_id) != 0 }
    }

    /// The lobby browser's state.
    ///
    /// Returns `None` only when the loader does not expose the browser. With
    /// no backend connected the state is still filled (`HF_BROWSE_NONE`).
    pub fn browse_state(&self) -> Option<BrowseState> {
        if !self.supports(16) {
            return None;
        }

        let browse_state = self.raw_api().browse_state?;
        let mut out: HfBrowseState = unsafe { std::mem::zeroed() };
        out.size = std::mem::size_of::<HfBrowseState>() as u32;

        unsafe { browse_state(self.mod_handle(), &mut out) };
        Some(BrowseState::from_raw(&out))
    }

    /// The `index`-th lobby of the browser's list.
    ///
    /// Returns `None` past the last lobby.
    pub fn browse_lobby(&self, index: u32) -> Option<BrowseLobby> {
        if !self.supports(16) {
            return None;
        }

        let browse_lobby = self.raw_api().browse_lobby?;
        let mut out: HfBrowseLobby = unsafe { std::mem::zeroed() };
        out.size = std::mem::size_of::<HfBrowseLobby>() as u32;

        (unsafe { browse_lobby(self.mod_handle(), index, &mut out) } != 0)
            .then(|| BrowseLobby::from_raw(&out))
    }

    /// Asks the backend for a new list, or to join a lobby.
    ///
    /// `lobby_id` is used by `HF_BROWSE_JOIN` and is `None` for the other asks.
    ///
    /// Returns `true` when the ask was sent.
    pub fn browse_ask(&self, ask: u32, lobby_id: Option<&str>) -> bool {
        if !self.supports(16) {
            return false;
        }

        let Some(browse_ask) = self.raw_api().browse_ask else {
            return false;
        };

        let lobby_id = match lobby_id {
            Some(lobby_id) => match cstring(lobby_id) {
                Some(lobby_id) => Some(lobby_id),
                None => return false,
            },
            None => None,
        };
        let lobby_id = lobby_id
            .as_ref()
            .map_or(std::ptr::null(), |lobby_id| lobby_id.as_ptr());

        unsafe { browse_ask(self.mod_handle(), ask, lobby_id) != 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;
    use std::os::raw::c_char;

    fn chars<const N: usize>(text: &str) -> [c_char; N] {
        let mut out = [0; N];
        for (slot, byte) in out.iter_mut().zip(text.bytes()) {
            *slot = byte as c_char;
        }
        out
    }

    #[test]
    fn sync_state_copies_its_text() {
        let raw = HfSyncState {
            size: size_of::<HfSyncState>() as u32,
            state: 1,
            version: 2,
            mods: 3,
            bytes: 4,
            done: 5,
            host: chars("host"),
            message: chars("message"),
            flags: 6,
        };
        let state = SyncState::from_raw(&raw);

        assert_eq!(state.state, 1);
        assert_eq!(state.version, 2);
        assert_eq!(state.mods, 3);
        assert_eq!(state.bytes, 4);
        assert_eq!(state.done, 5);
        assert_eq!(state.host, "host");
        assert_eq!(state.message, "message");
        assert_eq!(state.flags, 6);
    }

    #[test]
    fn sync_mod_copies_its_text() {
        let raw = HfSyncMod {
            size: size_of::<HfSyncMod>() as u32,
            action: 1,
            kind: 2,
            flags: 3,
            bytes: 4,
            id: chars("id"),
            name: chars("name"),
            version: chars("1.0"),
            url: chars("https://example.test"),
        };
        let sync_mod = SyncMod::from_raw(&raw);

        assert_eq!(sync_mod.id, "id");
        assert_eq!(sync_mod.name, "name");
        assert_eq!(sync_mod.version, "1.0");
        assert_eq!(sync_mod.url, "https://example.test");
        assert_eq!(sync_mod.action, 1);
        assert_eq!(sync_mod.kind, 2);
        assert_eq!(sync_mod.flags, 3);
        assert_eq!(sync_mod.bytes, 4);
    }

    #[test]
    fn browse_state_copies_its_text() {
        let raw = HfBrowseState {
            size: size_of::<HfBrowseState>() as u32,
            state: 1,
            version: 2,
            lobbies: 3,
            terminal: 4,
            message: chars("message"),
            camera: 5,
            owner: chars("owner"),
        };
        let state = BrowseState::from_raw(&raw);

        assert_eq!(state.state, 1);
        assert_eq!(state.version, 2);
        assert_eq!(state.lobbies, 3);
        assert_eq!(state.terminal, 4);
        assert_eq!(state.message, "message");
        assert_eq!(state.camera, 5);
        assert_eq!(state.owner, "owner");
    }

    #[test]
    fn browse_lobby_copies_its_text() {
        let raw = HfBrowseLobby {
            size: size_of::<HfBrowseLobby>() as u32,
            verdict: 1,
            flags: 2,
            members: 3,
            max_members: 4,
            difficulty: -1,
            planet: 5,
            mods: 6,
            download_bytes: 7,
            lobby_id: chars("lobby"),
            host: chars("host"),
            reason: chars("reason"),
            players: chars("a, b"),
            mod_list: chars("Guns 1.1: download"),
            fix: 8,
        };
        let lobby = BrowseLobby::from_raw(&raw);

        assert_eq!(lobby.verdict, 1);
        assert_eq!(lobby.flags, 2);
        assert_eq!(lobby.members, 3);
        assert_eq!(lobby.max_members, 4);
        assert_eq!(lobby.difficulty, -1);
        assert_eq!(lobby.planet, 5);
        assert_eq!(lobby.mods, 6);
        assert_eq!(lobby.download_bytes, 7);
        assert_eq!(lobby.lobby_id, "lobby");
        assert_eq!(lobby.host, "host");
        assert_eq!(lobby.reason, "reason");
        assert_eq!(lobby.players, "a, b");
        assert_eq!(lobby.mod_list, "Guns 1.1: download");
        assert_eq!(lobby.fix, 8);
    }

    #[test]
    fn empty_text_arrays_are_empty_strings() {
        let raw = HfSyncState {
            size: size_of::<HfSyncState>() as u32,
            state: 0,
            version: 0,
            mods: 0,
            bytes: 0,
            done: 0,
            host: [0; 64],
            message: [0; 192],
            flags: 0,
        };
        let state = SyncState::from_raw(&raw);

        assert_eq!(state.host, "");
        assert_eq!(state.message, "");
    }
}
