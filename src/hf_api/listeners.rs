// Game-thread callbacks and game-event listeners.

#![allow(dead_code)]

use super::{HF_API, HellForgeApi, callback::CallbackError};
use crate::rust_ffi::{
    HF_ON_BUGHOLE, HF_ON_DAMAGE, HF_ON_DAMAGE_PRE, HF_ON_EXPLOSION, HF_ON_HEAL, HF_ON_KILL,
    HF_ON_MESSAGE, HF_ON_MISSION_END, HF_ON_MISSION_START, HF_ON_PLAYER_DOWN, HF_ON_PLAYER_SPAWN,
    HF_ON_SHARE, HF_ON_SPAWN, HF_ON_STAT, HF_ON_STATE, HF_ON_STRATAGEM, HF_ON_WEAPON,
    HfBugholeEvent, HfDamageEvent, HfDamagePreEvent, HfEventInfo, HfExplosionEvent, HfHealEvent,
    HfKillEvent, HfListener, HfMod, HfPlayerEvent, HfSpawnEvent, HfStatEvent, HfStatSource,
    HfStateEvent, HfStratagemEvent, HfWeaponEvent,
};
use std::ffi::c_void;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

/// A kind of game event (`HF_ON_*`) [`HellForgeApi::subscribe`] listens to.
///
/// Values not known to this SDK version are preserved as [`EventKind::Other`]
/// so that newer loaders can still be used without losing the raw value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    /// The game's state changed.
    State,
    /// The game entered a mission.
    MissionStart,
    /// The game left a mission.
    MissionEnd,
    /// A player is on the ground.
    PlayerSpawn,
    /// A player died and waits to be reinforced.
    PlayerDown,
    /// Damage this machine's game applies.
    Damage,
    /// Damage about to apply; the listener may change it.
    DamagePre,
    /// A stratagem's beacon activates.
    Stratagem,
    /// Something was killed.
    Kill,
    /// An entity was spawned.
    Spawn,
    /// A Helldiver's health went up.
    Heal,
    /// The local player's mission stats grew.
    Stat,
    /// What the local player's Helldiver holds changed.
    Weapon,
    /// An explosion was requested.
    Explosion,
    /// A bug hole was closed.
    Bughole,
    /// A message from the same mod on another machine.
    Message,
    /// A row of this mod's shared table arrived, changed or went.
    Share,
    /// A kind newer than this SDK version.
    Other(u32),
}

impl EventKind {
    /// Converts the raw `HF_ON_*` value.
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            HF_ON_STATE => EventKind::State,
            HF_ON_MISSION_START => EventKind::MissionStart,
            HF_ON_MISSION_END => EventKind::MissionEnd,
            HF_ON_PLAYER_SPAWN => EventKind::PlayerSpawn,
            HF_ON_PLAYER_DOWN => EventKind::PlayerDown,
            HF_ON_DAMAGE => EventKind::Damage,
            HF_ON_STRATAGEM => EventKind::Stratagem,
            HF_ON_KILL => EventKind::Kill,
            HF_ON_SPAWN => EventKind::Spawn,
            HF_ON_HEAL => EventKind::Heal,
            HF_ON_STAT => EventKind::Stat,
            HF_ON_WEAPON => EventKind::Weapon,
            HF_ON_EXPLOSION => EventKind::Explosion,
            HF_ON_BUGHOLE => EventKind::Bughole,
            HF_ON_DAMAGE_PRE => EventKind::DamagePre,
            HF_ON_MESSAGE => EventKind::Message,
            HF_ON_SHARE => EventKind::Share,
            other => EventKind::Other(other),
        }
    }

    /// The raw `HF_ON_*` value.
    pub const fn as_raw(self) -> u32 {
        match self {
            EventKind::State => HF_ON_STATE,
            EventKind::MissionStart => HF_ON_MISSION_START,
            EventKind::MissionEnd => HF_ON_MISSION_END,
            EventKind::PlayerSpawn => HF_ON_PLAYER_SPAWN,
            EventKind::PlayerDown => HF_ON_PLAYER_DOWN,
            EventKind::Damage => HF_ON_DAMAGE,
            EventKind::Stratagem => HF_ON_STRATAGEM,
            EventKind::Kill => HF_ON_KILL,
            EventKind::Spawn => HF_ON_SPAWN,
            EventKind::Heal => HF_ON_HEAL,
            EventKind::Stat => HF_ON_STAT,
            EventKind::Weapon => HF_ON_WEAPON,
            EventKind::Explosion => HF_ON_EXPLOSION,
            EventKind::Bughole => HF_ON_BUGHOLE,
            EventKind::DamagePre => HF_ON_DAMAGE_PRE,
            EventKind::Message => HF_ON_MESSAGE,
            EventKind::Share => HF_ON_SHARE,
            EventKind::Other(raw) => raw,
        }
    }

    /// The SDK that added the kind; `subscribe` itself is SDK 7.
    const fn min_sdk(self) -> u32 {
        match self {
            EventKind::Heal
            | EventKind::Stat
            | EventKind::Weapon
            | EventKind::Explosion
            | EventKind::Bughole
            | EventKind::DamagePre => 11,
            EventKind::Message | EventKind::Share => 16,
            _ => 7,
        }
    }
}

impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventKind::State => f.write_str("State"),
            EventKind::MissionStart => f.write_str("MissionStart"),
            EventKind::MissionEnd => f.write_str("MissionEnd"),
            EventKind::PlayerSpawn => f.write_str("PlayerSpawn"),
            EventKind::PlayerDown => f.write_str("PlayerDown"),
            EventKind::Damage => f.write_str("Damage"),
            EventKind::DamagePre => f.write_str("DamagePre"),
            EventKind::Stratagem => f.write_str("Stratagem"),
            EventKind::Kill => f.write_str("Kill"),
            EventKind::Spawn => f.write_str("Spawn"),
            EventKind::Heal => f.write_str("Heal"),
            EventKind::Stat => f.write_str("Stat"),
            EventKind::Weapon => f.write_str("Weapon"),
            EventKind::Explosion => f.write_str("Explosion"),
            EventKind::Bughole => f.write_str("Bughole"),
            EventKind::Message => f.write_str("Message"),
            EventKind::Share => f.write_str("Share"),
            EventKind::Other(raw) => write!(f, "Other({raw})"),
        }
    }
}

/// An event's common header, as the listener sees it.
#[derive(Clone, Copy, Debug)]
pub struct EventInfo {
    /// The loader's `sizeof` for the event, in bytes.
    pub size: u32,
    /// The event kind (`HF_ON_*`).
    pub kind: EventKind,
    /// The game update it was delivered in, counted from the session's start.
    pub update: u64,
}

impl EventInfo {
    /// # Safety
    /// `event` must point at a readable `HfEventInfo`.
    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let size = unsafe { base.cast::<u32>().read_unaligned() } as usize;
        EventInfo {
            size: size as u32,
            kind: EventKind::from_raw(unsafe {
                field(base, size, std::mem::offset_of!(HfEventInfo, kind), 0)
            }),
            update: unsafe { field(base, size, std::mem::offset_of!(HfEventInfo, update), 0) },
        }
    }
}

/// `HF_ON_STATE`, `HF_ON_MISSION_START`, `HF_ON_MISSION_END`.
#[derive(Clone, Copy, Debug)]
pub struct StateEvent {
    pub info: EventInfo,
    /// The state left (`HF_STATE_*`).
    pub from: u32,
    /// The state entered (`HF_STATE_*`).
    pub to: u32,
}

/// `HF_ON_PLAYER_SPAWN`, `HF_ON_PLAYER_DOWN`.
#[derive(Clone, Copy, Debug)]
pub struct PlayerEvent {
    pub info: EventInfo,
    /// The player's peer id: who it is.
    pub peer: u64,
    /// The player's entity id, or 0 when not known.
    pub entity: u32,
    /// Whether the player is on this machine.
    pub local: bool,
}

/// `HF_ON_DAMAGE`: damage this machine's game applies.
#[derive(Clone, Copy, Debug)]
pub struct DamageEvent {
    pub info: EventInfo,
    /// The entity hit.
    pub target: u32,
    /// 0 projectile, 1 ricochet, 2 damage over time, 3 beam, 4 explosion,
    /// 5 impact, 6 ability, 7 flat, 8 drowning, 9 bleeding out.
    pub kind: u32,
    pub element: u32,
    /// The network ids of what dealt it and its owner (`0x7FFF`: none).
    pub dealer: u32,
    pub owner: u32,
    /// Before armour and multipliers; -1 kills.
    pub amount: i32,
    /// The peer credited with it (0: none).
    pub creditor: u64,
    /// Where it hit.
    pub position: [f32; 3],
}

/// `HF_ON_STRATAGEM`: a stratagem's beacon activates.
#[derive(Clone, Copy, Debug)]
pub struct StratagemEvent {
    pub info: EventInfo,
    /// Its StratagemType (`HF_STRATAGEM_...`, or a mod's).
    pub stratagem: u32,
    /// The thrower's player entity (`0xFFFFFFFF`: none).
    pub thrower: u32,
    /// The beacon.
    pub position: [f32; 3],
}

/// `HF_ON_KILL`: something was killed.
#[derive(Clone, Copy, Debug)]
pub struct KillEvent {
    pub info: EventInfo,
    /// The victim and dealer entities (`0xFFFFFFFF`: none, a death over time).
    pub victim: u32,
    pub dealer: u32,
    /// The peer credited with it (0: none).
    pub creditor: u64,
    /// As [`DamageEvent::kind`].
    pub kind: u32,
    pub element: u32,
}

/// `HF_ON_SPAWN`: an entity was spawned.
#[derive(Clone, Copy, Debug)]
pub struct SpawnEvent {
    pub info: EventInfo,
    /// Its entity id.
    pub entity: u32,
    /// Its network id.
    pub network: u32,
    /// Its entity resource (`HF_ENTITY_...`, or a mod's).
    pub resource: u64,
    /// Whether this machine simulates it.
    pub authority: bool,
}

/// `HF_ON_HEAL`: a Helldiver's health went up.
#[derive(Clone, Copy, Debug)]
pub struct HealEvent {
    pub info: EventInfo,
    /// The Helldiver entity.
    pub entity: u32,
    /// Health gained.
    pub amount: i32,
    /// Health now.
    pub health: i32,
    /// Its maximum, or -1 when not known.
    pub max_health: i32,
    /// The player it belongs to (0: none found).
    pub peer: u64,
    /// Whether it is this machine's player.
    pub local: bool,
}

/// One source of a stat's growth (`HF_STAT_SOURCES`).
#[derive(Clone, Copy, Debug)]
pub struct StatSource {
    /// The weapon, throwable or stratagem payload it was recorded under.
    pub resource: u64,
    pub added: i32,
}

/// `HF_ON_STAT`: the local player's mission stats grew.
#[derive(Clone, Copy, Debug)]
pub struct StatEvent {
    pub info: EventInfo,
    /// `HF_STAT_SHOTS`, `HF_STAT_HITS`, `HF_STAT_KILLS` or `HF_STAT_DAMAGE`.
    pub stat: u32,
    /// Growth since the last check.
    pub added: i32,
    /// The stat now.
    pub total: i32,
    /// Growth of the part with no source.
    pub unattributed: i32,
    /// The local player's player entity (not its Helldiver).
    pub player: u32,
    /// How many entries of [`StatEvent::sources`] are set.
    pub count: u32,
    /// The largest growths first, up to [`StatEvent::count`].
    pub sources: [StatSource; 5],
}

/// `HF_ON_WEAPON`: what the local player's Helldiver holds changed.
#[derive(Clone, Copy, Debug)]
pub struct WeaponEvent {
    pub info: EventInfo,
    /// The Helldiver now and at the last check (0: none).
    pub avatar: u32,
    pub previous_avatar: u32,
    /// The held entity now and before (0: nothing).
    pub entity: u32,
    pub previous: u32,
    /// Their entity resources.
    pub resource: u64,
    pub previous_resource: u64,
    /// 1 primary, 2 secondary, 3 support, 4/5 held item, 0 none.
    pub selection: u32,
    pub previous_selection: u32,
}

/// `HF_ON_EXPLOSION`: an explosion was requested.
#[derive(Clone, Copy, Debug)]
pub struct ExplosionEvent {
    pub info: EventInfo,
    /// Its ExplosionSettings row (`HF_EXPLOSION_...`, or a mod's).
    pub explosion: u32,
    /// The entity it comes from (0: none).
    pub source: u32,
    /// That entity's owner (0: none).
    pub owner: u32,
    /// The peer credited with it (0: none).
    pub creditor: u64,
    pub position: [f32; 3],
}

/// `HF_ON_BUGHOLE`: a bug hole was closed.
#[derive(Clone, Copy, Debug)]
pub struct BugholeEvent {
    pub info: EventInfo,
    /// The hole's entity (it stays after closing).
    pub entity: u32,
    pub unit: u32,
    /// Its `bug_spawner_*` entity resource.
    pub resource: u64,
    /// The stage it reached (1 to 3).
    pub stage: u32,
    /// Whether this machine owns it (the host).
    pub owned: bool,
    pub position: [f32; 3],
    /// Whether [`BugholeEvent::position`] is set.
    pub has_position: bool,
}

/// `HF_ON_DAMAGE_PRE`: damage about to apply, which the listener may change.
///
/// Set [`DamagePreEvent::damage`]'s `amount` (before armour and multipliers;
/// -1 kills) or [`DamagePreEvent::cancel`] to change the game's damage.
#[derive(Clone, Copy, Debug)]
pub struct DamagePreEvent {
    pub damage: DamageEvent,
    /// Whether none of the damage's amount applies; its other effects may.
    pub cancel: bool,
}

impl DamagePreEvent {
    /// Writes the listener's edits back into the loader's event.
    ///
    /// # Safety
    /// `event` must be the pointer this value was decoded from, and `size` the
    /// event's original `size`: the listener may have changed the copy.
    unsafe fn write_back(&self, event: *const HfEventInfo, size: usize) {
        let base = event.cast::<u8>().cast_mut();

        let amount = std::mem::offset_of!(HfDamagePreEvent, damage)
            + std::mem::offset_of!(HfDamageEvent, amount);
        if size >= amount + std::mem::size_of::<i32>() {
            unsafe {
                base.add(amount)
                    .cast::<i32>()
                    .write_unaligned(self.damage.amount);
            }
        }

        let cancel = std::mem::offset_of!(HfDamagePreEvent, cancel);
        if size >= cancel + std::mem::size_of::<u32>() {
            unsafe {
                base.add(cancel)
                    .cast::<u32>()
                    .write_unaligned(u32::from(self.cancel));
            }
        }
    }
}

/// An event payload `subscribe` delivers.
trait EventData: Sized {
    /// The event's header.
    fn info(&self) -> &EventInfo;

    /// Decodes the loader's event, reading only the fields its `size` covers.
    ///
    /// # Safety
    /// `event` must point at a readable event of this kind.
    unsafe fn from_ptr(event: *const HfEventInfo) -> Self;
}

/// Reads a field at `offset` when the event's `size` covers it.
///
/// # Safety
/// `base` must point to at least `size` readable bytes.
unsafe fn field<T: Copy>(base: *const u8, size: usize, offset: usize, default: T) -> T {
    if size >= offset + std::mem::size_of::<T>() {
        unsafe { base.add(offset).cast::<T>().read_unaligned() }
    } else {
        default
    }
}

impl EventData for StateEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            StateEvent {
                info,
                from: field(base, size, std::mem::offset_of!(HfStateEvent, from), 0),
                to: field(base, size, std::mem::offset_of!(HfStateEvent, to), 0),
            }
        }
    }
}

impl EventData for PlayerEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            PlayerEvent {
                info,
                peer: field(base, size, std::mem::offset_of!(HfPlayerEvent, peer), 0),
                entity: field(base, size, std::mem::offset_of!(HfPlayerEvent, entity), 0),
                local: field::<u32>(base, size, std::mem::offset_of!(HfPlayerEvent, local), 0) != 0,
            }
        }
    }
}

impl EventData for DamageEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            DamageEvent {
                info,
                target: field(base, size, std::mem::offset_of!(HfDamageEvent, target), 0),
                kind: field(base, size, std::mem::offset_of!(HfDamageEvent, kind), 0),
                element: field(base, size, std::mem::offset_of!(HfDamageEvent, element), 0),
                dealer: field(base, size, std::mem::offset_of!(HfDamageEvent, dealer), 0),
                owner: field(base, size, std::mem::offset_of!(HfDamageEvent, owner), 0),
                amount: field(base, size, std::mem::offset_of!(HfDamageEvent, amount), 0),
                creditor: field(base, size, std::mem::offset_of!(HfDamageEvent, creditor), 0),
                position: field(
                    base,
                    size,
                    std::mem::offset_of!(HfDamageEvent, position),
                    [0.0; 3],
                ),
            }
        }
    }
}

impl EventData for DamagePreEvent {
    fn info(&self) -> &EventInfo {
        &self.damage.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let damage = unsafe { DamageEvent::from_ptr(event) };
        let size = damage.info.size as usize;
        unsafe {
            DamagePreEvent {
                damage,
                cancel: field::<u32>(
                    base,
                    size,
                    std::mem::offset_of!(HfDamagePreEvent, cancel),
                    0,
                ) != 0,
            }
        }
    }
}

impl EventData for StratagemEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            StratagemEvent {
                info,
                stratagem: field(base, size, std::mem::offset_of!(HfStratagemEvent, type_), 0),
                thrower: field(
                    base,
                    size,
                    std::mem::offset_of!(HfStratagemEvent, thrower),
                    0,
                ),
                position: field(
                    base,
                    size,
                    std::mem::offset_of!(HfStratagemEvent, position),
                    [0.0; 3],
                ),
            }
        }
    }
}

impl EventData for KillEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            KillEvent {
                info,
                victim: field(base, size, std::mem::offset_of!(HfKillEvent, victim), 0),
                dealer: field(base, size, std::mem::offset_of!(HfKillEvent, dealer), 0),
                creditor: field(base, size, std::mem::offset_of!(HfKillEvent, creditor), 0),
                kind: field(base, size, std::mem::offset_of!(HfKillEvent, kind), 0),
                element: field(base, size, std::mem::offset_of!(HfKillEvent, element), 0),
            }
        }
    }
}

impl EventData for SpawnEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            SpawnEvent {
                info,
                entity: field(base, size, std::mem::offset_of!(HfSpawnEvent, entity), 0),
                network: field(base, size, std::mem::offset_of!(HfSpawnEvent, network), 0),
                resource: field(base, size, std::mem::offset_of!(HfSpawnEvent, resource), 0),
                authority: field::<u32>(
                    base,
                    size,
                    std::mem::offset_of!(HfSpawnEvent, authority),
                    0,
                ) != 0,
            }
        }
    }
}

impl EventData for HealEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            HealEvent {
                info,
                entity: field(base, size, std::mem::offset_of!(HfHealEvent, entity), 0),
                amount: field(base, size, std::mem::offset_of!(HfHealEvent, amount), 0),
                health: field(base, size, std::mem::offset_of!(HfHealEvent, health), 0),
                max_health: field(
                    base,
                    size,
                    std::mem::offset_of!(HfHealEvent, max_health),
                    -1,
                ),
                peer: field(base, size, std::mem::offset_of!(HfHealEvent, peer), 0),
                local: field::<u32>(base, size, std::mem::offset_of!(HfHealEvent, local), 0) != 0,
            }
        }
    }
}

impl EventData for StatEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        let mut sources = [StatSource {
            resource: 0,
            added: 0,
        }; 5];
        for (index, source) in sources.iter_mut().enumerate() {
            let at = std::mem::offset_of!(HfStatEvent, sources)
                + index * std::mem::size_of::<HfStatSource>();
            unsafe {
                *source = StatSource {
                    resource: field(base, size, at, 0),
                    added: field(
                        base,
                        size,
                        at + std::mem::offset_of!(HfStatSource, added),
                        0,
                    ),
                };
            }
        }

        unsafe {
            StatEvent {
                info,
                stat: field(base, size, std::mem::offset_of!(HfStatEvent, stat), 0),
                added: field(base, size, std::mem::offset_of!(HfStatEvent, added), 0),
                total: field(base, size, std::mem::offset_of!(HfStatEvent, total), 0),
                unattributed: field(
                    base,
                    size,
                    std::mem::offset_of!(HfStatEvent, unattributed),
                    0,
                ),
                player: field(base, size, std::mem::offset_of!(HfStatEvent, player), 0),
                count: field::<u32>(base, size, std::mem::offset_of!(HfStatEvent, count), 0).min(5),
                sources,
            }
        }
    }
}

impl EventData for WeaponEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            WeaponEvent {
                info,
                avatar: field(base, size, std::mem::offset_of!(HfWeaponEvent, avatar), 0),
                previous_avatar: field(
                    base,
                    size,
                    std::mem::offset_of!(HfWeaponEvent, previous_avatar),
                    0,
                ),
                entity: field(base, size, std::mem::offset_of!(HfWeaponEvent, entity), 0),
                previous: field(base, size, std::mem::offset_of!(HfWeaponEvent, previous), 0),
                resource: field(base, size, std::mem::offset_of!(HfWeaponEvent, resource), 0),
                previous_resource: field(
                    base,
                    size,
                    std::mem::offset_of!(HfWeaponEvent, previous_resource),
                    0,
                ),
                selection: field(
                    base,
                    size,
                    std::mem::offset_of!(HfWeaponEvent, selection),
                    0,
                ),
                previous_selection: field(
                    base,
                    size,
                    std::mem::offset_of!(HfWeaponEvent, previous_selection),
                    0,
                ),
            }
        }
    }
}

impl EventData for ExplosionEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            ExplosionEvent {
                info,
                explosion: field(base, size, std::mem::offset_of!(HfExplosionEvent, type_), 0),
                source: field(
                    base,
                    size,
                    std::mem::offset_of!(HfExplosionEvent, source),
                    0,
                ),
                owner: field(base, size, std::mem::offset_of!(HfExplosionEvent, owner), 0),
                creditor: field(
                    base,
                    size,
                    std::mem::offset_of!(HfExplosionEvent, creditor),
                    0,
                ),
                position: field(
                    base,
                    size,
                    std::mem::offset_of!(HfExplosionEvent, position),
                    [0.0; 3],
                ),
            }
        }
    }
}

impl EventData for BugholeEvent {
    fn info(&self) -> &EventInfo {
        &self.info
    }

    unsafe fn from_ptr(event: *const HfEventInfo) -> Self {
        let base = event.cast::<u8>();
        let info = unsafe { EventInfo::from_ptr(event) };
        let size = info.size as usize;
        unsafe {
            BugholeEvent {
                info,
                entity: field(base, size, std::mem::offset_of!(HfBugholeEvent, entity), 0),
                unit: field(base, size, std::mem::offset_of!(HfBugholeEvent, unit), 0),
                resource: field(
                    base,
                    size,
                    std::mem::offset_of!(HfBugholeEvent, resource),
                    0,
                ),
                stage: field(base, size, std::mem::offset_of!(HfBugholeEvent, stage), 0),
                owned: field::<u32>(base, size, std::mem::offset_of!(HfBugholeEvent, owned), 0)
                    != 0,
                position: field(
                    base,
                    size,
                    std::mem::offset_of!(HfBugholeEvent, position),
                    [0.0; 3],
                ),
                has_position: field::<u32>(
                    base,
                    size,
                    std::mem::offset_of!(HfBugholeEvent, has_position),
                    0,
                ) != 0,
            }
        }
    }
}

/// The trampoline the loader calls every game update.
unsafe extern "C" fn tick_trampoline<F>(_mod: *mut HfMod, dt: f32, user: *mut c_void)
where
    F: FnMut(&HellForgeApi, f32) + Send + 'static,
{
    if user.is_null() {
        return;
    }

    let Some(api) = HF_API.get() else {
        return;
    };

    // The loader owns this allocation for the session: on_game_thread has no
    // unregister call, so it is not reclaimed here.
    let callback = unsafe { &*(user as *const Mutex<F>) };
    let mut callback = match callback.lock() {
        Ok(callback) => callback,
        Err(poisoned) => poisoned.into_inner(),
    };

    if catch_unwind(AssertUnwindSafe(|| callback(api, dt))).is_err() {
        api.log("rustforge: on_game_thread callback panicked");
    }
}

/// The trampoline a typed game-event listener is called through.
unsafe extern "C" fn event_trampoline<T, F>(
    _mod: *mut HfMod,
    event: *const HfEventInfo,
    user: *mut c_void,
) where
    T: EventData,
    F: FnMut(&HellForgeApi, &T) + Send + 'static,
{
    if event.is_null() || user.is_null() {
        return;
    }

    let Some(api) = HF_API.get() else {
        return;
    };

    // The loader owns the allocation for the session: subscribe has no
    // unregister call.
    let callback = unsafe { &*(user as *const Mutex<F>) };
    let mut callback = match callback.lock() {
        Ok(callback) => callback,
        Err(poisoned) => poisoned.into_inner(),
    };

    let event = unsafe { T::from_ptr(event) };
    if catch_unwind(AssertUnwindSafe(|| callback(api, &event))).is_err() {
        api.log(&format!(
            "rustforge: {} listener panicked",
            event.info().kind
        ));
    }
}

/// The trampoline `HF_ON_DAMAGE_PRE` is called through.
unsafe extern "C" fn damage_pre_trampoline<F>(
    _mod: *mut HfMod,
    event: *const HfEventInfo,
    user: *mut c_void,
) where
    F: FnMut(&HellForgeApi, &mut DamagePreEvent) + Send + 'static,
{
    if event.is_null() || user.is_null() {
        return;
    }

    let Some(api) = HF_API.get() else {
        return;
    };

    // As in event_trampoline: the loader owns the allocation for the session.
    let callback = unsafe { &*(user as *const Mutex<F>) };
    let mut callback = match callback.lock() {
        Ok(callback) => callback,
        Err(poisoned) => poisoned.into_inner(),
    };

    let mut damage = unsafe { DamagePreEvent::from_ptr(event) };
    let size = damage.damage.info.size as usize;
    match catch_unwind(AssertUnwindSafe(|| callback(api, &mut damage))) {
        Ok(()) => unsafe { damage.write_back(event, size) },
        Err(_) => api.log("rustforge: DamagePre listener panicked"),
    }
}

impl HellForgeApi {
    /// Calls `callback` every game update on the game thread.
    ///
    /// The callback runs before the game's own update, every frame: keep it
    /// short. It is `Send` because the game thread is not the registering
    /// thread, and it stays registered for the session (the API has no
    /// unregister call), so a closure that never runs is not reclaimed until
    /// the DLL is unloaded.
    pub fn on_game_thread<F>(&self, callback: F) -> Result<(), CallbackError>
    where
        F: FnMut(&HellForgeApi, f32) + Send + 'static,
    {
        if !self.supports(6) {
            return Err(CallbackError::Unsupported);
        }

        let on_game_thread = self
            .raw_api()
            .on_game_thread
            .ok_or(CallbackError::Unsupported)?;

        let user = Box::into_raw(Box::new(Mutex::new(callback))) as *mut c_void;
        let status = unsafe { on_game_thread(self.mod_handle(), Some(tick_trampoline::<F>), user) };

        if status == 0 {
            // The loader never took the callback.
            drop(unsafe { Box::from_raw(user as *mut Mutex<F>) });
            return Err(CallbackError::Refused(0));
        }

        Ok(())
    }

    /// Listens to one kind of game event (`HF_ON_*`).
    ///
    /// `listener` receives an `HfEventInfo` whose real layout is the event
    /// kind's struct (for example `HfStateEvent`); `user` is passed back
    /// unchanged. Returns `true` when the listener was registered.
    ///
    /// # Safety
    /// `listener`, when called, must treat its event pointer as the layout of
    /// `kind` and must not keep it after returning. `user` must remain valid
    /// for the session, or be null.
    ///
    /// Prefer the typed `on_*` methods, which decode the event for you.
    pub unsafe fn subscribe(
        &self,
        kind: EventKind,
        listener: HfListener,
        user: *mut c_void,
        priority: i32,
    ) -> bool {
        if !self.supports(7) {
            return false;
        }

        let Some(subscribe) = self.raw_api().subscribe else {
            return false;
        };

        unsafe { subscribe(self.mod_handle(), kind.as_raw(), listener, user, priority) != 0 }
    }

    /// Calls `callback` when the game's state changes (`HF_ON_STATE`).
    ///
    /// Listeners run on the game thread, highest priority first (equal
    /// priorities in subscription order). Returns `true` when registered.
    pub fn on_state<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
    {
        self.listen::<StateEvent, F>(EventKind::State, priority, callback)
    }

    /// Calls `callback` when the game enters a mission (`HF_ON_MISSION_START`).
    ///
    /// The event's `to` is the mission state. Returns `true` when registered.
    pub fn on_mission_start<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
    {
        self.listen::<StateEvent, F>(EventKind::MissionStart, priority, callback)
    }

    /// Calls `callback` when the game leaves a mission (`HF_ON_MISSION_END`).
    ///
    /// The event's `to` is where it went. Returns `true` when registered.
    pub fn on_mission_end<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
    {
        self.listen::<StateEvent, F>(EventKind::MissionEnd, priority, callback)
    }

    /// Calls `callback` when a player is on the ground (`HF_ON_PLAYER_SPAWN`).
    ///
    /// That is a drop-in or a reinforcement. Returns `true` when registered.
    pub fn on_player_spawn<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &PlayerEvent) + Send + 'static,
    {
        self.listen::<PlayerEvent, F>(EventKind::PlayerSpawn, priority, callback)
    }

    /// Calls `callback` when a player is down (`HF_ON_PLAYER_DOWN`).
    ///
    /// The player died and waits to be reinforced. Returns `true` when
    /// registered.
    pub fn on_player_down<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &PlayerEvent) + Send + 'static,
    {
        self.listen::<PlayerEvent, F>(EventKind::PlayerDown, priority, callback)
    }

    /// Calls `callback` for damage this machine's game applies (`HF_ON_DAMAGE`).
    ///
    /// The damage is seen before armour and multipliers. Returns `true` when
    /// registered.
    pub fn on_damage<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &DamageEvent) + Send + 'static,
    {
        self.listen::<DamageEvent, F>(EventKind::Damage, priority, callback)
    }

    /// Calls `callback` for damage about to apply (`HF_ON_DAMAGE_PRE`).
    ///
    /// The listener may set [`DamagePreEvent::damage`]'s `amount` (before
    /// armour and multipliers; -1 kills) or [`DamagePreEvent::cancel`].
    /// Returns `true` when registered.
    pub fn on_damage_pre<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &mut DamagePreEvent) + Send + 'static,
    {
        if !self.supports(EventKind::DamagePre.min_sdk()) {
            return false;
        }

        let user = Box::into_raw(Box::new(Mutex::new(callback))) as *mut c_void;
        let registered = unsafe {
            self.subscribe(
                EventKind::DamagePre,
                Some(damage_pre_trampoline::<F>),
                user,
                priority,
            )
        };

        if !registered {
            drop(unsafe { Box::from_raw(user as *mut Mutex<F>) });
        }

        registered
    }

    /// Calls `callback` when a stratagem's beacon activates (`HF_ON_STRATAGEM`).
    ///
    /// Returns `true` when registered.
    pub fn on_stratagem<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &StratagemEvent) + Send + 'static,
    {
        self.listen::<StratagemEvent, F>(EventKind::Stratagem, priority, callback)
    }

    /// Calls `callback` when something is killed (`HF_ON_KILL`).
    ///
    /// Returns `true` when registered.
    pub fn on_kill<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &KillEvent) + Send + 'static,
    {
        self.listen::<KillEvent, F>(EventKind::Kill, priority, callback)
    }

    /// Calls `callback` when an entity is spawned (`HF_ON_SPAWN`).
    ///
    /// The event includes remote spawns. Returns `true` when registered.
    pub fn on_spawn<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &SpawnEvent) + Send + 'static,
    {
        self.listen::<SpawnEvent, F>(EventKind::Spawn, priority, callback)
    }

    /// Calls `callback` when a Helldiver's health goes up (`HF_ON_HEAL`).
    ///
    /// Returns `true` when registered.
    pub fn on_heal<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &HealEvent) + Send + 'static,
    {
        self.listen::<HealEvent, F>(EventKind::Heal, priority, callback)
    }

    /// Calls `callback` when the local player's mission stats grow (`HF_ON_STAT`).
    ///
    /// Returns `true` when registered.
    pub fn on_stat<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &StatEvent) + Send + 'static,
    {
        self.listen::<StatEvent, F>(EventKind::Stat, priority, callback)
    }

    /// Calls `callback` when what the local Helldiver holds changes
    /// (`HF_ON_WEAPON`).
    ///
    /// Returns `true` when registered.
    pub fn on_weapon<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &WeaponEvent) + Send + 'static,
    {
        self.listen::<WeaponEvent, F>(EventKind::Weapon, priority, callback)
    }

    /// Calls `callback` for an explosion request (`HF_ON_EXPLOSION`).
    ///
    /// Returns `true` when registered.
    pub fn on_explosion<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &ExplosionEvent) + Send + 'static,
    {
        self.listen::<ExplosionEvent, F>(EventKind::Explosion, priority, callback)
    }

    /// Calls `callback` when a bug hole closes (`HF_ON_BUGHOLE`).
    ///
    /// Returns `true` when registered.
    pub fn on_bughole<F>(&self, priority: i32, callback: F) -> bool
    where
        F: FnMut(&HellForgeApi, &BugholeEvent) + Send + 'static,
    {
        self.listen::<BugholeEvent, F>(EventKind::Bughole, priority, callback)
    }

    /// Registers a typed listener, taking the allocation back on failure.
    fn listen<T, F>(&self, kind: EventKind, priority: i32, callback: F) -> bool
    where
        T: EventData,
        F: FnMut(&HellForgeApi, &T) + Send + 'static,
    {
        if !self.supports(kind.min_sdk()) {
            return false;
        }

        let user = Box::into_raw(Box::new(Mutex::new(callback))) as *mut c_void;
        let registered =
            unsafe { self.subscribe(kind, Some(event_trampoline::<T, F>), user, priority) };

        if !registered {
            drop(unsafe { Box::from_raw(user as *mut Mutex<F>) });
        }

        registered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    const ALL: [EventKind; 17] = [
        EventKind::State,
        EventKind::MissionStart,
        EventKind::MissionEnd,
        EventKind::PlayerSpawn,
        EventKind::PlayerDown,
        EventKind::Damage,
        EventKind::Stratagem,
        EventKind::Kill,
        EventKind::Spawn,
        EventKind::Heal,
        EventKind::Stat,
        EventKind::Weapon,
        EventKind::Explosion,
        EventKind::Bughole,
        EventKind::DamagePre,
        EventKind::Message,
        EventKind::Share,
    ];

    #[test]
    fn kinds_match_the_header_values() {
        assert_eq!(
            ALL.map(EventKind::as_raw),
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
            "HF_ON_* values must match hellforge_mod.h"
        );
    }

    #[test]
    fn kinds_round_trip_their_raw_values() {
        for kind in ALL {
            assert_eq!(EventKind::from_raw(kind.as_raw()), kind);
        }
        assert_eq!(EventKind::from_raw(99), EventKind::Other(99));
        assert_eq!(EventKind::Other(99).as_raw(), 99);
    }

    #[test]
    fn kind_sdk_versions_match_the_header() {
        assert_eq!(EventKind::State.min_sdk(), 7);
        assert_eq!(EventKind::Spawn.min_sdk(), 7);
        assert_eq!(EventKind::Heal.min_sdk(), 11);
        assert_eq!(EventKind::DamagePre.min_sdk(), 11);
        assert_eq!(EventKind::Message.min_sdk(), 16);
        assert_eq!(EventKind::Share.min_sdk(), 16);
        assert_eq!(EventKind::Other(99).min_sdk(), 7);
    }

    #[test]
    fn kinds_display_their_name() {
        assert_eq!(EventKind::DamagePre.to_string(), "DamagePre");
        assert_eq!(EventKind::Other(99).to_string(), "Other(99)");
    }

    #[test]
    fn state_events_decode_their_fields() {
        let raw = HfStateEvent {
            info: HfEventInfo {
                size: size_of::<HfStateEvent>() as u32,
                kind: HF_ON_STATE,
                update: 42,
            },
            from: 3,
            to: 4,
        };
        let event = unsafe { StateEvent::from_ptr(&raw as *const _ as *const HfEventInfo) };
        assert_eq!(event.info.kind, EventKind::State);
        assert_eq!(event.info.update, 42);
        assert_eq!(event.from, 3);
        assert_eq!(event.to, 4);
    }

    #[test]
    fn truncated_events_default_their_missing_fields() {
        let mut raw = HfStateEvent {
            info: HfEventInfo {
                size: 0,
                kind: HF_ON_STATE,
                update: 42,
            },
            from: 3,
            to: 4,
        };
        raw.info.size = (offset_of!(HfStateEvent, from)) as u32;
        let event = unsafe { StateEvent::from_ptr(&raw as *const _ as *const HfEventInfo) };
        assert_eq!(event.from, 0, "fields past `size` read as defaults");
        assert_eq!(event.to, 0);
        assert_eq!(event.info.update, 42);
    }

    #[test]
    fn stat_events_clamp_their_source_count() {
        let mut raw = HfStatEvent {
            info: HfEventInfo {
                size: size_of::<HfStatEvent>() as u32,
                kind: HF_ON_STAT,
                update: 0,
            },
            stat: 0x897A5551,
            added: 2,
            total: 10,
            unattributed: 1,
            player: 7,
            count: 9,
            sources: [HfStatSource {
                resource: 3,
                added: 4,
                reserved: 0,
            }; 5],
        };
        raw.count = 9;
        let event = unsafe { StatEvent::from_ptr(&raw as *const _ as *const HfEventInfo) };
        assert_eq!(event.count, 5);
        assert_eq!(event.sources[0].resource, 3);
        assert_eq!(event.sources[0].added, 4);
    }

    #[test]
    fn damage_pre_writes_its_edits_back() {
        let mut raw = HfDamagePreEvent {
            damage: HfDamageEvent {
                info: HfEventInfo {
                    size: size_of::<HfDamagePreEvent>() as u32,
                    kind: HF_ON_DAMAGE_PRE,
                    update: 0,
                },
                target: 1,
                kind: 0,
                element: 0,
                dealer: 2,
                owner: 0,
                amount: 10,
                creditor: 0,
                position: [0.0; 3],
            },
            cancel: 0,
        };
        let mut event = unsafe { DamagePreEvent::from_ptr(&raw as *const _ as *const HfEventInfo) };
        let size = event.damage.info.size as usize;
        event.damage.amount = -1;
        event.cancel = true;
        // A listener's edit must not move where its changes are written.
        event.damage.info.size = 0;
        unsafe { event.write_back(&mut raw as *mut _ as *const HfEventInfo, size) };
        assert_eq!(raw.damage.amount, -1);
        assert_eq!(raw.cancel, 1);
    }
}
