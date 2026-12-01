// Session state: passives, packages, the co-op session, game state, the mod
// list, notices, and how this mod was loaded.

#![allow(dead_code)]

use super::{
    HellForgeApi,
    util::{string_from_array, string_from_ptr_or_empty},
};
use crate::rust_ffi::{HfGenerationCapacity, HfModInfo, HfNotice, HfPassives, HfSession};
use std::mem::size_of;

/// The local player's armor passives (`get_passives`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passives {
    /// What the local player's record holds now.
    pub armor: u32,
    /// What the record holds as its second passive.
    pub second: u32,
    /// What the armor worn gives.
    pub kit_armor: u32,
    /// What the helmet worn gives.
    pub kit_second: u32,
    /// The armor override (`HF_PASSIVE_KIT`: none).
    pub want_armor: u32,
    /// The second-passive override (`HF_PASSIVE_KIT`: none).
    pub want_second: u32,
    /// Players in the game: an override holds only alone.
    pub players: u32,
    /// Whether an override is held.
    pub held: bool,
    /// How it goes: `"held"`, `"solo only: ..."`, `"waiting: ..."`, a refusal.
    pub status: String,
}

impl Passives {
    fn from_raw(raw: &HfPassives) -> Self {
        Passives {
            armor: raw.armor,
            second: raw.second,
            kit_armor: raw.kit_armor,
            kit_second: raw.kit_second,
            want_armor: raw.want_armor,
            want_second: raw.want_second,
            players: raw.players,
            held: raw.held != 0,
            status: string_from_array(&raw.status),
        }
    }
}

/// The session as co-op sees it (`session`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// `HF_SESSION_*`.
    pub role: u32,
    /// Changes with every change.
    pub version: u32,
    /// The host's name (UTF-8), when joined.
    pub host: String,
}

impl Session {
    fn from_raw(raw: &HfSession) -> Self {
        Session {
            role: raw.role,
            version: raw.version,
            host: string_from_array(&raw.host),
        }
    }
}

/// A mod of the session (`mods`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModInfo {
    /// `HF_MOD_*`.
    pub kind: u32,
    /// Its id, for example `"skyeshade.vanilla-plus"`.
    pub id: String,
    /// A code or stats mod's folder (UTF-8), `""` for a Lua mod.
    pub folder: String,
    /// A Lua mod's name, else `""`.
    pub name: String,
    /// Whether it loaded.
    pub loaded: bool,
}

impl ModInfo {
    fn from_raw(raw: &HfModInfo) -> Self {
        ModInfo {
            kind: raw.kind,
            id: unsafe { string_from_ptr_or_empty(raw.id) },
            folder: unsafe { string_from_ptr_or_empty(raw.folder) },
            name: unsafe { string_from_ptr_or_empty(raw.name) },
            loaded: raw.loaded != 0,
        }
    }
}

/// HellForge's latest message for the player (`notice`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// Changes with every new notice, 0 before the first.
    pub version: u32,
    /// `HF_NOTICE_*`.
    pub kind: u32,
    /// Its title (UTF-8).
    pub title: String,
    /// Up to 8 lines (UTF-8, `'\n'` between them).
    pub text: String,
}

impl Notice {
    fn from_raw(raw: &HfNotice) -> Self {
        Notice {
            version: raw.version,
            kind: raw.kind,
            title: string_from_array(&raw.title),
            text: string_from_array(&raw.text),
        }
    }
}

/// Where each region of the map generator's block lies, and the elements it
/// holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Region {
    /// Its offset from the block's start.
    pub at: u32,
    /// The elements it holds.
    pub places: u32,
}

/// Room in the map generator's arrays (`generation_capacity`).
///
/// A field left 0 keeps HellForge's size. [`block_bytes`](Self::block_bytes),
/// [`moved`](Self::moved) and [`regions`](Self::regions) are filled in by the
/// call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerationCapacity {
    /// Everything placed on the map: 8192, up to 65024.
    pub locations: u32,
    /// The minimap's shapes: 16384, up to 32768.
    pub minimap_proxies: u32,
    /// The objectives' candidate stamps: 1024, up to 16384.
    pub mission_stamps: u32,
    /// Objective and extraction placement attempts: 512, up to 8192.
    pub places: u32,
    /// Their set: 256, up to 4096.
    pub place_set: u32,
    /// Filled in: the size of the generator's block with these capacities.
    pub block_bytes: u32,
    /// Filled in: 1 once the game's code uses these capacities.
    pub moved: u32,
    /// Important locations: 256, up to 1024.
    pub important_locations: u32,
    /// Linked locations: 64, up to 1024.
    pub linked_locations: u32,
    /// Route nodes: 975, up to 2304.
    pub route_nodes: u32,
    /// Route edges: 1621, up to 3456.
    pub route_edges: u32,
    /// Road points along them: 9936, up to 65520.
    pub route_points: u32,
    /// Filled in: where each region lies, and the elements it holds.
    pub regions: [Region; 32],
}

impl GenerationCapacity {
    /// Capacities that keep HellForge's sizes.
    pub fn new() -> Self {
        GenerationCapacity {
            locations: 0,
            minimap_proxies: 0,
            mission_stamps: 0,
            places: 0,
            place_set: 0,
            block_bytes: 0,
            moved: 0,
            important_locations: 0,
            linked_locations: 0,
            route_nodes: 0,
            route_edges: 0,
            route_points: 0,
            regions: [Region::default(); 32],
        }
    }

    /// Everything placed on the map.
    pub fn locations(mut self, count: u32) -> Self {
        self.locations = count;
        self
    }

    /// The minimap's shapes.
    pub fn minimap_proxies(mut self, count: u32) -> Self {
        self.minimap_proxies = count;
        self
    }

    /// The objectives' candidate stamps.
    pub fn mission_stamps(mut self, count: u32) -> Self {
        self.mission_stamps = count;
        self
    }

    /// Objective and extraction placement attempts.
    pub fn places(mut self, count: u32) -> Self {
        self.places = count;
        self
    }

    /// The placement attempts' set.
    pub fn place_set(mut self, count: u32) -> Self {
        self.place_set = count;
        self
    }

    /// Important locations.
    pub fn important_locations(mut self, count: u32) -> Self {
        self.important_locations = count;
        self
    }

    /// Linked locations.
    pub fn linked_locations(mut self, count: u32) -> Self {
        self.linked_locations = count;
        self
    }

    /// Route nodes.
    pub fn route_nodes(mut self, count: u32) -> Self {
        self.route_nodes = count;
        self
    }

    /// Route edges.
    pub fn route_edges(mut self, count: u32) -> Self {
        self.route_edges = count;
        self
    }

    /// Road points along the route edges.
    pub fn route_points(mut self, count: u32) -> Self {
        self.route_points = count;
        self
    }

    fn raw(&self) -> HfGenerationCapacity {
        let mut raw: HfGenerationCapacity = unsafe { std::mem::zeroed() };
        raw.size = size_of::<HfGenerationCapacity>() as u32;
        raw.locations = self.locations;
        raw.minimap_proxies = self.minimap_proxies;
        raw.mission_stamps = self.mission_stamps;
        raw.places = self.places;
        raw.place_set = self.place_set;
        raw.block_bytes = self.block_bytes;
        raw.moved = self.moved;
        raw.important_locations = self.important_locations;
        raw.linked_locations = self.linked_locations;
        raw.route_nodes = self.route_nodes;
        raw.route_edges = self.route_edges;
        raw.route_points = self.route_points;
        for (slot, region) in raw.regions.iter_mut().zip(self.regions) {
            slot.at = region.at;
            slot.places = region.places;
        }
        raw
    }

    fn from_raw(raw: &HfGenerationCapacity) -> Self {
        let mut regions = [Region::default(); 32];
        for (slot, region) in regions.iter_mut().zip(&raw.regions) {
            slot.at = region.at;
            slot.places = region.places;
        }

        GenerationCapacity {
            locations: raw.locations,
            minimap_proxies: raw.minimap_proxies,
            mission_stamps: raw.mission_stamps,
            places: raw.places,
            place_set: raw.place_set,
            block_bytes: raw.block_bytes,
            moved: raw.moved,
            important_locations: raw.important_locations,
            linked_locations: raw.linked_locations,
            route_nodes: raw.route_nodes,
            route_edges: raw.route_edges,
            route_points: raw.route_points,
            regions,
        }
    }
}

impl Default for GenerationCapacity {
    fn default() -> Self {
        Self::new()
    }
}

impl HellForgeApi {
    /// Overrides the local player's armor and second passives (solo only).
    ///
    /// Returns `true` when the override is held (or released), `false` for an
    /// id the game has no passive for.
    pub fn set_passives(&self, armor: u32, second: u32) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(set_passives) = self.raw_api().set_passives else {
            return false;
        };

        unsafe { set_passives(self.mod_handle(), armor, second) != 0 }
    }

    /// The local player's passives now.
    ///
    /// Returns `None` when the record is not readable.
    pub fn get_passives(&self) -> Option<Passives> {
        if !self.supports(6) {
            return None;
        }

        let get_passives = self.raw_api().get_passives?;
        let mut out: HfPassives = unsafe { std::mem::zeroed() };

        (unsafe { get_passives(self.mod_handle(), &mut out) } != 0)
            .then(|| Passives::from_raw(&out))
    }

    /// Loads a package by its resource hash and holds it for the session.
    ///
    /// Returns `HF_PACKAGE_RESIDENT` once the engine has all of it,
    /// `HF_PACKAGE_LOADING` until then (call again to check), or 0 when refused
    /// or failed.
    pub fn load_package(&self, package: u64) -> u32 {
        if !self.supports(6) {
            return 0;
        }

        let Some(load_package) = self.raw_api().load_package else {
            return 0;
        };

        unsafe { load_package(self.mod_handle(), package) as u32 }
    }

    /// The session's co-op role and host name.
    ///
    /// Returns `None` only when the loader does not expose `session`.
    pub fn session(&self) -> Option<Session> {
        if !self.supports(6) {
            return None;
        }

        let session = self.raw_api().session?;
        let mut out: HfSession = unsafe { std::mem::zeroed() };
        unsafe { session(self.mod_handle(), &mut out) };

        Some(Session::from_raw(&out))
    }

    /// The game's state now (`HF_STATE_*`), or `HF_STATE_NONE`.
    pub fn game_state(&self) -> u32 {
        if !self.supports(7) {
            return 0;
        }

        let Some(game_state) = self.raw_api().game_state else {
            return 0;
        };

        unsafe { game_state(self.mod_handle()) }
    }

    /// The `index`-th mod of the session, in load order.
    ///
    /// Returns `None` past the last mod, or when the loader is too old.
    pub fn mods(&self, index: u32) -> Option<ModInfo> {
        if !self.supports(10) {
            return None;
        }

        let mods = self.raw_api().mods?;
        let mut out: HfModInfo = unsafe { std::mem::zeroed() };
        out.size = size_of::<HfModInfo>() as u32;

        (unsafe { mods(self.mod_handle(), index, &mut out) } != 0).then(|| ModInfo::from_raw(&out))
    }

    /// HellForge's latest message for the player.
    ///
    /// `version` is 0 before the first notice. Returns `None` only when the
    /// loader does not expose `notice`.
    pub fn notice(&self) -> Option<Notice> {
        if !self.supports(12) {
            return None;
        }

        let notice = self.raw_api().notice?;
        let mut out: HfNotice = unsafe { std::mem::zeroed() };
        unsafe { notice(self.mod_handle(), &mut out) };

        Some(Notice::from_raw(&out))
    }

    /// How this mod was set up: `HF_LOAD_BOOT` or `HF_LOAD_LIVE`.
    ///
    /// Older loaders report `HF_LOAD_BOOT`.
    pub fn load_phase(&self) -> u32 {
        if !self.supports(16) {
            return 0;
        }

        let Some(load_phase) = self.raw_api().load_phase else {
            return 0;
        };

        unsafe { load_phase(self.mod_handle()) }
    }

    /// Asks the map generator for room in its arrays, or reads the planned
    /// capacities.
    ///
    /// `want` asks for at least those capacities; `None` only reads. Returns
    /// the capacities planned and where each region lies in the block, or
    /// `None` when refused (too late, or a field over its limit) or when the
    /// loader is too old.
    pub fn generation_capacity(
        &self,
        want: Option<&GenerationCapacity>,
    ) -> Option<GenerationCapacity> {
        if !self.supports(17) {
            return None;
        }

        let generation_capacity = self.raw_api().generation_capacity?;
        let raw_want = want.map(GenerationCapacity::raw);
        let want = raw_want
            .as_ref()
            .map_or(std::ptr::null(), |want| want as *const HfGenerationCapacity);
        let mut have: HfGenerationCapacity = unsafe { std::mem::zeroed() };
        have.size = size_of::<HfGenerationCapacity>() as u32;

        (unsafe { generation_capacity(self.mod_handle(), want, &mut have) } == 0)
            .then(|| GenerationCapacity::from_raw(&have))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;
    use std::os::raw::c_char;

    fn chars<const N: usize>(text: &str) -> [c_char; N] {
        let mut out = [0; N];
        for (slot, byte) in out.iter_mut().zip(text.bytes()) {
            *slot = byte as c_char;
        }
        out
    }

    #[test]
    fn passives_copy_the_record() {
        let raw = HfPassives {
            armor: 1,
            second: 2,
            kit_armor: 3,
            kit_second: 4,
            want_armor: 5,
            want_second: 6,
            players: 7,
            held: 1,
            status: chars("held"),
        };
        let passives = Passives::from_raw(&raw);

        assert_eq!(passives.armor, 1);
        assert_eq!(passives.second, 2);
        assert_eq!(passives.kit_armor, 3);
        assert_eq!(passives.kit_second, 4);
        assert_eq!(passives.want_armor, 5);
        assert_eq!(passives.want_second, 6);
        assert_eq!(passives.players, 7);
        assert!(passives.held);
        assert_eq!(passives.status, "held");
    }

    #[test]
    fn session_and_notice_copy_their_text() {
        let session = Session::from_raw(&HfSession {
            role: 1,
            version: 2,
            host: chars("host"),
        });
        assert_eq!(session.host, "host");
        assert_eq!(session.role, 1);

        let notice = Notice::from_raw(&HfNotice {
            version: 3,
            kind: 4,
            title: chars("title"),
            text: chars("line one\nline two"),
        });
        assert_eq!(notice.title, "title");
        assert_eq!(notice.text, "line one\nline two");
        assert_eq!(notice.kind, 4);
    }

    #[test]
    fn mod_info_copies_its_pointers() {
        let id = std::ffi::CString::new("mod.id").unwrap();
        let folder = std::ffi::CString::new("folder").unwrap();
        let raw = HfModInfo {
            size: size_of::<HfModInfo>() as u32,
            kind: 1,
            id: id.as_ptr(),
            folder: folder.as_ptr(),
            name: std::ptr::null(),
            loaded: 1,
        };
        let info = ModInfo::from_raw(&raw);

        assert_eq!(info.id, "mod.id");
        assert_eq!(info.folder, "folder");
        assert_eq!(info.name, "");
        assert!(info.loaded);
    }

    #[test]
    fn generation_capacity_round_trips() {
        let want = GenerationCapacity::new()
            .locations(40000)
            .minimap_proxies(20000)
            .mission_stamps(2048)
            .places(1024)
            .place_set(512)
            .important_locations(512)
            .linked_locations(128)
            .route_nodes(2000)
            .route_edges(3000)
            .route_points(12000);
        let raw = want.raw();

        assert_eq!(raw.size, size_of::<HfGenerationCapacity>() as u32);
        assert_eq!(raw.locations, 40000);
        assert_eq!(raw.route_points, 12000);

        let mut raw = raw;
        raw.block_bytes = 1234;
        raw.moved = 1;
        raw.regions[0].at = 56;
        raw.regions[0].places = 78;

        let have = GenerationCapacity::from_raw(&raw);
        assert_eq!(have.locations, 40000);
        assert_eq!(have.block_bytes, 1234);
        assert_eq!(have.moved, 1);
        assert_eq!(have.regions[0], Region { at: 56, places: 78 });
    }

    #[test]
    fn raw_layouts_match_the_header() {
        assert_eq!(size_of::<HfPassives>(), 192);
        assert_eq!(size_of::<HfSession>(), 72);
        assert_eq!(size_of::<HfModInfo>(), 40);
        assert_eq!(size_of::<HfNotice>(), 1928);
        assert_eq!(size_of::<HfGenerationCapacity>(), 308);
        assert_eq!(offset_of!(HfGenerationCapacity, regions), 52);
    }
}
