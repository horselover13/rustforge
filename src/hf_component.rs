// The game's entity component records, from
// `native/mod-sdk/hellforge_components.h`.
//
// The header generates one packed C record per component. This module mirrors
// each of the 54 components as a plain, aligned struct: `component` copies its
// named fields out of a record, `component_mut` writes them back when its
// guard drops, and `component_record` stays for raw access. A field's trailing
// `now`, `respawn` or `mission` (a `?` means inferred) is when a change applies
// in a running game, as in the header.
//
// The "Hf" names are the raw `#[repr(C, packed)]` records. The header also
// generates the settings-table rows (`HfDifficultySettings`, `HfDamageInfo`,
// ...): they are not components, so they stay raw below.

#![allow(dead_code)]

use crate::hf_api::HellForgeApi;
use crate::rust_ffi::HfRef;
use std::mem::size_of;
use std::ops::{Deref, DerefMut};

pub use crate::rust_ffi::{
    HfAbilityWeapon, HfAiEnemy, HfAiSpawner, HfArcSettings, HfArcWeapon, HfAttachable, HfAvatar,
    HfBeamSettings, HfBeamWeapon, HfBehavior, HfBombardment, HfBoosterSettings, HfBughole,
    HfDamageInfo, HfDemolitionTemplate, HfDeposit, HfDifficultySettings, HfDisplacement, HfEagle,
    HfEnemyComposition, HfEnemyDeathExplosion, HfEnemyLimits, HfEnemyRoster, HfEnemyRosterLevel11,
    HfEnemySummon, HfEquipment, HfExplosionSettings, HfExplosive, HfGore, HfHealth,
    HfHellpodPayload, HfHellpodRack, HfHiveMind, HfInventory, HfJumppack, HfLoadoutEntry,
    HfLoadoutPackage, HfLocomotion, HfMeleeHitVolume, HfMeleeWeapon, HfMount, HfOrbitalAbility,
    HfPassiveModifier, HfPassiveStat, HfProjectileSettings, HfProjectileWeapon, HfRecharge,
    HfRotation, HfSeekingMissile, HfSensorEye, HfShield, HfSprayWeapon, HfSquadTransport,
    HfSquadTransportFormation, HfStatusEffectReceiver, HfStatusEffectSettings, HfStratagemBlocker,
    HfStratagemCode, HfStratagemRearm, HfStratagemSettings, HfTag, HfThrowable, HfThrower,
    HfTurret, HfUnit, HfVehicleMotion, HfWeaponCharge, HfWeaponCustomization, HfWeaponData,
    HfWeaponHeat, HfWeaponMagazine, HfWeaponReload, HfWeaponRounds, HfWeaponWindUp, HfWieldable,
};

/// A component record, mirrored as a plain Rust struct.
///
/// # Safety
/// Implementors must be the `#[repr(C, packed)]` struct the header generated
/// for the component named by [`NAME`](Self::NAME), with that record's named
/// fields and layout. The loader checks the name and the size before a record
/// is copied into `Self`.
pub unsafe trait Component: Copy {
    /// The `#[repr(C, packed)]` record the header generated.
    type Raw: Copy;

    /// The component's name, as the loader knows it
    /// (`"WeaponDataComponentData"`).
    const NAME: &'static str;

    /// The game build the layout was reviewed on.
    const LAYOUT: u32 = 25480438;

    /// Copies the record's named fields out of the loader's memory.
    fn from_raw(raw: &Self::Raw) -> Self;

    /// Writes the named fields back, leaving the record's padding as it is.
    fn write_to(&self, raw: &mut Self::Raw);
}

/// `ProjectileWeaponComponentData` (component 321, 616-byte records): a
/// weapon that fires projectiles: what, how fast, its casings and firing
/// sounds.
#[derive(Clone, Copy, Debug)]
pub struct ProjectileWeapon {
    /// the projectile type it fires (HF_PROJECTILE_...) `[respawn]`
    pub projectile: u32,
    /// rounds per minute in its rate slots; the middle one is the default,
    /// seeding the live rate at spawn `[respawn]`
    pub fire_rate: [f32; 3],
    /// zeroing distances (unverified) `[respawn]`
    pub zeroing_slots: [f32; 3],
    /// zeroing from the hip (unverified) `[respawn]`
    pub zeroing_hipfire: f32,
    /// the zeroing slot in use (unverified) `[respawn]`
    pub zeroing_slot: u32,
    /// 1: never runs out (unverified) `[respawn]`
    pub infinite_ammo: u8,
    /// an entity spawned per shot instead of a projectile, or 0 `[respawn]`
    pub projectile_entity: u64,
    /// heat per shot (unverified) `[respawn]`
    pub heat_buildup: f32,
    /// most heat (unverified) `[respawn]`
    pub maximum_heat: f32,
    /// heat lost per second (unverified) `[respawn]`
    pub heat_bleed_speed: f32,
    /// seconds before heat bleeds (unverified) `[respawn]`
    pub heat_bleed_delay: f32,
    /// projectile speed multiplier (unverified) `[respawn]`
    pub speed_multiplier: f32,
    /// seconds to spin up (unverified) `[respawn]`
    pub spinup_time: f32,
    /// 1: only its creator decides when it fires (networked fire) `[respawn]`
    pub rpc_synced_fire_events: u8,
    /// ejection particle effect (unverified) `[respawn]`
    pub ejection_effect: u64,
    /// the node casings leave from (hash) (unverified) `[respawn]`
    pub ejection_node: u32,
    /// the casings' particle effect `[respawn]`
    pub casing_effect: u64,
    /// casing nodes (hashes) (unverified) `[respawn]`
    pub casing_node: [u32; 4],
    /// belt links' particle effect (unverified) `[respawn]`
    pub link_effect: u64,
    /// the node belt links leave from (hash) (unverified) `[respawn]`
    pub link_node: u32,
    /// the sound casings make landing `[respawn]`
    pub casing_impact_type: u32,
    /// the casings' audio event `[respawn]`
    pub casing_audio_event: u32,
    /// how many times the casing sound plays `[respawn]`
    pub casing_playbacks: u32,
    /// muzzle flash effect (unverified) `[respawn]`
    pub muzzle_flash: u64,
    /// muzzle shockwave (unverified) `[respawn]`
    pub shockwave_type: u32,
    /// 1: a faint shockwave (unverified) `[respawn]`
    pub use_faint_shockwave: u8,
    /// 1: posts a note per shot and no loop start (the firing sounds of MIDI
    /// weapons) `[respawn]`
    pub use_midi_event_system: u8,
    /// MIDI timing randomization `[respawn]`
    pub midi_timing_randomization: [f32; 2],
    /// MIDI stop delay (unverified) `[respawn]`
    pub midi_stop_delay: f32,
    /// posted when it starts firing `[respawn]`
    pub fire_loop_start_audio_event: u32,
    /// posted when it stops firing `[respawn]`
    pub fire_loop_stop_audio_event: u32,
    /// posted every shot `[respawn]`
    pub fire_single_audio_event: u32,
    /// an audio event of the firing sounds; its name (38 characters) is not
    /// known (unverified) `[respawn]`
    pub audio_event_108: u32,
    /// posted every shot in fire mode 4, when set `[respawn]`
    pub fire_single_audio_event_mode4: u32,
    /// posted every shot in fire mode 7, when set `[respawn]`
    pub fire_single_audio_event_mode7: u32,
    /// secondary loop-stop event (controller haptics, inferred) (unverified)
    /// `[respawn]`
    pub haptics_loop_stop_event: u32,
    /// secondary per-shot event (controller haptics, inferred) (unverified)
    /// `[respawn]`
    pub haptics_single_event: u32,
    /// camera shake while firing (unverified) `[respawn]`
    pub fire_loop_camera_shake: u64,
    /// its inner and outer radius (unverified) `[respawn]`
    pub fire_loop_camera_shake_radius: [f32; 2],
    /// fire_loop_start_audio_event when silenced `[respawn]`
    pub silenced_fire_loop_start_audio_event: u32,
    /// fire_loop_stop_audio_event when silenced `[respawn]`
    pub silenced_fire_loop_stop_audio_event: u32,
    /// fire_single_audio_event when silenced `[respawn]`
    pub silenced_fire_single_audio_event: u32,
    /// the node it fires from (hash of "muzzle") `[respawn]`
    pub fire_node: u32,
    /// 1: posts the silenced events `[respawn]`
    pub silenced: u8,
    /// the projectile type it fires with programmable ammunition on
    /// `[respawn]`
    pub weapon_function_projectile_type: u32,
}

unsafe impl Component for ProjectileWeapon {
    type Raw = HfProjectileWeapon;

    const NAME: &'static str = "ProjectileWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            projectile: raw.projectile,
            fire_rate: raw.fire_rate,
            zeroing_slots: raw.zeroing_slots,
            zeroing_hipfire: raw.zeroing_hipfire,
            zeroing_slot: raw.zeroing_slot,
            infinite_ammo: raw.infinite_ammo,
            projectile_entity: raw.projectile_entity,
            heat_buildup: raw.heat_buildup,
            maximum_heat: raw.maximum_heat,
            heat_bleed_speed: raw.heat_bleed_speed,
            heat_bleed_delay: raw.heat_bleed_delay,
            speed_multiplier: raw.speed_multiplier,
            spinup_time: raw.spinup_time,
            rpc_synced_fire_events: raw.rpc_synced_fire_events,
            ejection_effect: raw.ejection_effect,
            ejection_node: raw.ejection_node,
            casing_effect: raw.casing_effect,
            casing_node: raw.casing_node,
            link_effect: raw.link_effect,
            link_node: raw.link_node,
            casing_impact_type: raw.casing_impact_type,
            casing_audio_event: raw.casing_audio_event,
            casing_playbacks: raw.casing_playbacks,
            muzzle_flash: raw.muzzle_flash,
            shockwave_type: raw.shockwave_type,
            use_faint_shockwave: raw.use_faint_shockwave,
            use_midi_event_system: raw.use_midi_event_system,
            midi_timing_randomization: raw.midi_timing_randomization,
            midi_stop_delay: raw.midi_stop_delay,
            fire_loop_start_audio_event: raw.fire_loop_start_audio_event,
            fire_loop_stop_audio_event: raw.fire_loop_stop_audio_event,
            fire_single_audio_event: raw.fire_single_audio_event,
            audio_event_108: raw.audio_event_108,
            fire_single_audio_event_mode4: raw.fire_single_audio_event_mode4,
            fire_single_audio_event_mode7: raw.fire_single_audio_event_mode7,
            haptics_loop_stop_event: raw.haptics_loop_stop_event,
            haptics_single_event: raw.haptics_single_event,
            fire_loop_camera_shake: raw.fire_loop_camera_shake,
            fire_loop_camera_shake_radius: raw.fire_loop_camera_shake_radius,
            silenced_fire_loop_start_audio_event: raw.silenced_fire_loop_start_audio_event,
            silenced_fire_loop_stop_audio_event: raw.silenced_fire_loop_stop_audio_event,
            silenced_fire_single_audio_event: raw.silenced_fire_single_audio_event,
            fire_node: raw.fire_node,
            silenced: raw.silenced,
            weapon_function_projectile_type: raw.weapon_function_projectile_type,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.projectile = self.projectile;
        raw.fire_rate = self.fire_rate;
        raw.zeroing_slots = self.zeroing_slots;
        raw.zeroing_hipfire = self.zeroing_hipfire;
        raw.zeroing_slot = self.zeroing_slot;
        raw.infinite_ammo = self.infinite_ammo;
        raw.projectile_entity = self.projectile_entity;
        raw.heat_buildup = self.heat_buildup;
        raw.maximum_heat = self.maximum_heat;
        raw.heat_bleed_speed = self.heat_bleed_speed;
        raw.heat_bleed_delay = self.heat_bleed_delay;
        raw.speed_multiplier = self.speed_multiplier;
        raw.spinup_time = self.spinup_time;
        raw.rpc_synced_fire_events = self.rpc_synced_fire_events;
        raw.ejection_effect = self.ejection_effect;
        raw.ejection_node = self.ejection_node;
        raw.casing_effect = self.casing_effect;
        raw.casing_node = self.casing_node;
        raw.link_effect = self.link_effect;
        raw.link_node = self.link_node;
        raw.casing_impact_type = self.casing_impact_type;
        raw.casing_audio_event = self.casing_audio_event;
        raw.casing_playbacks = self.casing_playbacks;
        raw.muzzle_flash = self.muzzle_flash;
        raw.shockwave_type = self.shockwave_type;
        raw.use_faint_shockwave = self.use_faint_shockwave;
        raw.use_midi_event_system = self.use_midi_event_system;
        raw.midi_timing_randomization = self.midi_timing_randomization;
        raw.midi_stop_delay = self.midi_stop_delay;
        raw.fire_loop_start_audio_event = self.fire_loop_start_audio_event;
        raw.fire_loop_stop_audio_event = self.fire_loop_stop_audio_event;
        raw.fire_single_audio_event = self.fire_single_audio_event;
        raw.audio_event_108 = self.audio_event_108;
        raw.fire_single_audio_event_mode4 = self.fire_single_audio_event_mode4;
        raw.fire_single_audio_event_mode7 = self.fire_single_audio_event_mode7;
        raw.haptics_loop_stop_event = self.haptics_loop_stop_event;
        raw.haptics_single_event = self.haptics_single_event;
        raw.fire_loop_camera_shake = self.fire_loop_camera_shake;
        raw.fire_loop_camera_shake_radius = self.fire_loop_camera_shake_radius;
        raw.silenced_fire_loop_start_audio_event = self.silenced_fire_loop_start_audio_event;
        raw.silenced_fire_loop_stop_audio_event = self.silenced_fire_loop_stop_audio_event;
        raw.silenced_fire_single_audio_event = self.silenced_fire_single_audio_event;
        raw.fire_node = self.fire_node;
        raw.silenced = self.silenced;
        raw.weapon_function_projectile_type = self.weapon_function_projectile_type;
    }
}

/// `WeaponDataComponentData` (component 236, 1232-byte records): a
/// weapon's handling: recoil, spread, sway, fire modes (the live
/// per-entity copy has another layout).
#[derive(Clone, Copy, Debug)]
pub struct WeaponData {
    /// recoil block A, sideways `[respawn]`
    pub recoil_drift_horizontal: f32,
    /// recoil block A, up `[respawn]`
    pub recoil_drift_vertical: f32,
    /// recoil block B, sideways `[respawn]`
    pub recoil_climb_horizontal: f32,
    /// recoil block B, up `[respawn]`
    pub recoil_climb_vertical: f32,
    /// sideways recoil multiplier (unverified) `[respawn]`
    pub recoil_multiplier_horizontal: f32,
    /// upward recoil multiplier (unverified) `[respawn]`
    pub recoil_multiplier_vertical: f32,
    /// spread sideways (mrad, full width) `[respawn]`
    pub horizontal_spread: f32,
    /// spread up and down (mrad, full width) `[respawn]`
    pub vertical_spread: f32,
    /// how rounds spread within it (unverified) `[respawn]`
    pub spread_distribution: u8,
    /// sway multiplier (unverified) `[respawn]`
    pub sway: f32,
    /// 1: suppressed (unverified) `[respawn]`
    pub suppressed: u8,
    /// rounds per burst (unverified) `[respawn]`
    pub burst_rounds: u32,
    /// fire-mode slots: primary, secondary, tertiary (unverified) `[respawn]`
    pub fire_modes: [u32; 3],
    /// left weapon function (unverified) `[respawn]`
    pub weapon_function_left: u32,
    /// right weapon function (unverified) `[respawn]`
    pub weapon_function_right: u32,
    /// ergonomics (unverified) `[respawn]`
    pub ergonomics: f32,
    /// 1: the wielder stands still while firing (unverified) `[respawn]`
    pub stationary_while_firing: u8,
    /// crosshair (unverified) `[respawn]`
    pub crosshair_type: u32,
    /// the ability every shot starts on the weapon: its firing motion, a bolt,
    /// pump or lever cycle (R-36 Eruptor 2660, SG-8 Punisher 2661), the VG-70
    /// Variable's stagger (2692); 0 none `[respawn]`
    pub fire_ability: u32,
    /// fire_ability's stand-in in fire mode 7, when the shot asks for it (the
    /// VG-70 Variable and MGX-42 Bullet Storm: 50; 0 elsewhere) `[respawn]`
    pub fire_ability_2: u32,
    /// fire_ability's stand-in while weapon function 8 is on (the W.A.S.P.'s
    /// 2679) `[respawn]`
    pub fire_ability_function: u32,
}

unsafe impl Component for WeaponData {
    type Raw = HfWeaponData;

    const NAME: &'static str = "WeaponDataComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            recoil_drift_horizontal: raw.recoil_drift_horizontal,
            recoil_drift_vertical: raw.recoil_drift_vertical,
            recoil_climb_horizontal: raw.recoil_climb_horizontal,
            recoil_climb_vertical: raw.recoil_climb_vertical,
            recoil_multiplier_horizontal: raw.recoil_multiplier_horizontal,
            recoil_multiplier_vertical: raw.recoil_multiplier_vertical,
            horizontal_spread: raw.horizontal_spread,
            vertical_spread: raw.vertical_spread,
            spread_distribution: raw.spread_distribution,
            sway: raw.sway,
            suppressed: raw.suppressed,
            burst_rounds: raw.burst_rounds,
            fire_modes: raw.fire_modes,
            weapon_function_left: raw.weapon_function_left,
            weapon_function_right: raw.weapon_function_right,
            ergonomics: raw.ergonomics,
            stationary_while_firing: raw.stationary_while_firing,
            crosshair_type: raw.crosshair_type,
            fire_ability: raw.fire_ability,
            fire_ability_2: raw.fire_ability_2,
            fire_ability_function: raw.fire_ability_function,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.recoil_drift_horizontal = self.recoil_drift_horizontal;
        raw.recoil_drift_vertical = self.recoil_drift_vertical;
        raw.recoil_climb_horizontal = self.recoil_climb_horizontal;
        raw.recoil_climb_vertical = self.recoil_climb_vertical;
        raw.recoil_multiplier_horizontal = self.recoil_multiplier_horizontal;
        raw.recoil_multiplier_vertical = self.recoil_multiplier_vertical;
        raw.horizontal_spread = self.horizontal_spread;
        raw.vertical_spread = self.vertical_spread;
        raw.spread_distribution = self.spread_distribution;
        raw.sway = self.sway;
        raw.suppressed = self.suppressed;
        raw.burst_rounds = self.burst_rounds;
        raw.fire_modes = self.fire_modes;
        raw.weapon_function_left = self.weapon_function_left;
        raw.weapon_function_right = self.weapon_function_right;
        raw.ergonomics = self.ergonomics;
        raw.stationary_while_firing = self.stationary_while_firing;
        raw.crosshair_type = self.crosshair_type;
        raw.fire_ability = self.fire_ability;
        raw.fire_ability_2 = self.fire_ability_2;
        raw.fire_ability_function = self.fire_ability_function;
    }
}

/// `WeaponMagazineComponentData` (component 5, 160-byte records): a
/// weapon's magazine: what it loads, how many rounds, spare magazines.
#[derive(Clone, Copy, Debug)]
pub struct WeaponMagazine {
    /// 1: rounds follow pattern (unverified) `[respawn?]`
    pub magazine_type: u32,
    /// projectile types of successive rounds; with magazine_type 1, round n
    /// fires entry (n - 1) % count (game.dll 0x7456D0); never 0 inside the
    /// count, which is fixed at spawn `[respawn?]`
    pub pattern: [u32; 32],
    /// the projectile type chambered first (unverified) `[respawn?]`
    pub first_projectile: u32,
    /// rounds per magazine (a turret's live count is an 11-bit network field:
    /// at most 2047) `[respawn?]`
    pub capacity: u32,
    /// spare magazines at the start (unverified) `[respawn?]`
    pub starting_magazines: u32,
    /// spare magazines a resupply gives (unverified) `[respawn?]`
    pub magazines_from_supply: u32,
    /// most spare magazines carried (unverified) `[respawn?]`
    pub max_magazines: u32,
    /// rounds left when it reloads (unverified) `[respawn?]`
    pub reload_threshold: u32,
    /// 1: a round is chambered on top of the magazine (unverified)
    /// `[respawn?]`
    pub chambered: u8,
}

unsafe impl Component for WeaponMagazine {
    type Raw = HfWeaponMagazine;

    const NAME: &'static str = "WeaponMagazineComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            magazine_type: raw.magazine_type,
            pattern: raw.pattern,
            first_projectile: raw.first_projectile,
            capacity: raw.capacity,
            starting_magazines: raw.starting_magazines,
            magazines_from_supply: raw.magazines_from_supply,
            max_magazines: raw.max_magazines,
            reload_threshold: raw.reload_threshold,
            chambered: raw.chambered,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.magazine_type = self.magazine_type;
        raw.pattern = self.pattern;
        raw.first_projectile = self.first_projectile;
        raw.capacity = self.capacity;
        raw.starting_magazines = self.starting_magazines;
        raw.magazines_from_supply = self.magazines_from_supply;
        raw.max_magazines = self.max_magazines;
        raw.reload_threshold = self.reload_threshold;
        raw.chambered = self.chambered;
    }
}

/// `TagComponentData` (component 3, 544-byte records): what an entity is,
/// as single-bit tags the game tests (kill credit, targeting...).
#[derive(Clone, Copy, Debug)]
pub struct Tag {
    /// its tags, a list ending in 0 (the game ORs them into its live mask)
    /// `[respawn?]`
    pub tags: [u64; 64],
    /// tags given when it is destroyed (unverified) `[respawn?]`
    pub on_destroyed_tags: [u64; 4],
}

unsafe impl Component for Tag {
    type Raw = HfTag;

    const NAME: &'static str = "TagComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            tags: raw.tags,
            on_destroyed_tags: raw.on_destroyed_tags,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.tags = self.tags;
        raw.on_destroyed_tags = self.on_destroyed_tags;
    }
}

/// `MountComponentData` (component 283, 120-byte records): what an entity
/// carries: five 24-byte slots, each made a child entity at spawn.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    /// slot 0: the entity it carries (its Path; 0: none) `[respawn]`
    pub slot0_entity: u64,
    /// slot 0: the node it attaches to (name hash) (unverified) `[respawn]`
    pub slot0_attach_node: u32,
    /// slot 1: the entity it carries (its Path; 0: none) `[respawn]`
    pub slot1_entity: u64,
    /// slot 1: the node it attaches to (name hash) (unverified) `[respawn]`
    pub slot1_attach_node: u32,
    /// slot 2: the entity it carries (its Path; 0: none) `[respawn]`
    pub slot2_entity: u64,
    /// slot 2: the node it attaches to (name hash) (unverified) `[respawn]`
    pub slot2_attach_node: u32,
    /// slot 3: the entity it carries (its Path; 0: none) `[respawn]`
    pub slot3_entity: u64,
    /// slot 3: the node it attaches to (name hash) (unverified) `[respawn]`
    pub slot3_attach_node: u32,
    /// slot 4: the entity it carries (its Path; 0: none) `[respawn]`
    pub slot4_entity: u64,
    /// slot 4: the node it attaches to (name hash) (unverified) `[respawn]`
    pub slot4_attach_node: u32,
}

unsafe impl Component for Mount {
    type Raw = HfMount;

    const NAME: &'static str = "MountComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            slot0_entity: raw.slot0_entity,
            slot0_attach_node: raw.slot0_attach_node,
            slot1_entity: raw.slot1_entity,
            slot1_attach_node: raw.slot1_attach_node,
            slot2_entity: raw.slot2_entity,
            slot2_attach_node: raw.slot2_attach_node,
            slot3_entity: raw.slot3_entity,
            slot3_attach_node: raw.slot3_attach_node,
            slot4_entity: raw.slot4_entity,
            slot4_attach_node: raw.slot4_attach_node,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.slot0_entity = self.slot0_entity;
        raw.slot0_attach_node = self.slot0_attach_node;
        raw.slot1_entity = self.slot1_entity;
        raw.slot1_attach_node = self.slot1_attach_node;
        raw.slot2_entity = self.slot2_entity;
        raw.slot2_attach_node = self.slot2_attach_node;
        raw.slot3_entity = self.slot3_entity;
        raw.slot3_attach_node = self.slot3_attach_node;
        raw.slot4_entity = self.slot4_entity;
        raw.slot4_attach_node = self.slot4_attach_node;
    }
}

/// `BehaviorComponentData` (component 284, 12-byte records): the behaviour
/// an entity runs.
#[derive(Clone, Copy, Debug)]
pub struct Behavior {
    /// the behaviour (HF_BEHAVIOUR_...; read at creation, 0x510BB0)
    /// `[respawn]`
    pub behavior_id: u32,
    /// task cooldown (20 s in every record) (unverified) `[respawn]`
    pub task_cooldown: f32,
    /// task user `[respawn]`
    pub task_user: u32,
}

unsafe impl Component for Behavior {
    type Raw = HfBehavior;

    const NAME: &'static str = "BehaviorComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            behavior_id: raw.behavior_id,
            task_cooldown: raw.task_cooldown,
            task_user: raw.task_user,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.behavior_id = self.behavior_id;
        raw.task_cooldown = self.task_cooldown;
        raw.task_user = self.task_user;
    }
}

/// `LoadoutPackageComponentData` (component 28, 32-byte records): the
/// package an entity's call-in loads.
#[derive(Clone, Copy, Debug)]
pub struct LoadoutPackage {
    /// the package's bundle tag (unverified) `[mission?]`
    pub bundle_tag: u32,
    /// the package resource (both Pelicans: HF_PACKAGE_PELICAN_GUNSHIP)
    /// `[mission?]`
    pub package: u64,
    /// an audio resource it loads (unverified) `[mission?]`
    pub audio_resource: u64,
    /// 1: loads the default customizations too (unverified) `[mission?]`
    pub include_default_customizations: u8,
}

unsafe impl Component for LoadoutPackage {
    type Raw = HfLoadoutPackage;

    const NAME: &'static str = "LoadoutPackageComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            bundle_tag: raw.bundle_tag,
            package: raw.package,
            audio_resource: raw.audio_resource,
            include_default_customizations: raw.include_default_customizations,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.bundle_tag = self.bundle_tag;
        raw.package = self.package;
        raw.audio_resource = self.audio_resource;
        raw.include_default_customizations = self.include_default_customizations;
    }
}

/// `DepositComponentData` (component 177, 152-byte records): what a
/// backpack or drone pack holds: ammunition or magazines.
#[derive(Clone, Copy, Debug)]
pub struct Deposit {
    /// most it holds (backpack ammunition, or drone magazines) (unverified)
    /// `[respawn?]`
    pub capacity: u32,
    /// what it holds at call-in (unverified) `[respawn?]`
    pub start_amount: i32,
    /// what a resupply adds (unverified) `[respawn?]`
    pub refill_amount: u32,
    /// the weapon this backpack reloads and feeds (AssistedReloadWeaponPath;
    /// the Autocannon Backpack: the AC-8) (unverified) `[respawn?]`
    pub assisted_reload_weapon: u64,
}

unsafe impl Component for Deposit {
    type Raw = HfDeposit;

    const NAME: &'static str = "DepositComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            capacity: raw.capacity,
            start_amount: raw.start_amount,
            refill_amount: raw.refill_amount,
            assisted_reload_weapon: raw.assisted_reload_weapon,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.capacity = self.capacity;
        raw.start_amount = self.start_amount;
        raw.refill_amount = self.refill_amount;
        raw.assisted_reload_weapon = self.assisted_reload_weapon;
    }
}

/// `HealthComponentData` (component 224, 22096-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Health {
    /// entity.health (unverified) `[respawn?]`
    pub health: i32,
    /// Health change rate (unverified) `[respawn?]`
    pub health_change_rate: f32,
    /// Health change rate disabled (unverified) `[respawn?]`
    pub health_change_rate_disabled: u8,
    /// Regeneration cooldown (unverified) `[respawn?]`
    pub regeneration_cooldown: f32,
    /// Regeneration segments (unverified) `[respawn?]`
    pub regeneration_segments: u32,
    /// Regeneration change rate (unverified) `[respawn?]`
    pub regeneration_change_rate: f32,
    /// Constitution (unverified) `[respawn?]`
    pub constitution: i32,
    /// Constitution rate (unverified) `[respawn?]`
    pub constitution_rate: f32,
    /// Zone bleedout change rate (unverified) `[respawn?]`
    pub zone_bleedout_change_rate: f32,
    /// Durable resistance (unverified) `[respawn?]`
    pub durable_resistance_7: f32,
    /// Main armor (armor_class) (unverified) `[respawn?]`
    pub armor_118: u32,
    /// Explosion damage share (unverified) `[respawn?]`
    pub explosive_damage_percentage: f32,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier_4: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps_4: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance_4: f32,
    /// zone.armor (unverified) `[respawn?]`
    pub armor: u32,
    /// zone.health (unverified) `[respawn?]`
    pub health_2f0: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_0_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_0_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_0_fatal: u8,
    /// Damage forwarded to main health (ratio) (unverified) `[respawn?]`
    pub affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_0_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_0_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_0_main_health_capped: u8,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier_3: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps_3: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance_3: f32,
    /// Shield plate armor (unverified) `[respawn?]`
    pub armor_2: u32,
    /// Shield plate health (unverified) `[respawn?]`
    pub health_2: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_1_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_1_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_1_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_1_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_1_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_1_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_1_main_health_capped: u8,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_2_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_2_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_2_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_2_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_2_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_2_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_2_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_2_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_2_main_health_capped: u8,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier_2: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps_2: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance_2: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_3_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_3_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_3_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_3_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_3_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_3_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_3_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_3_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_3_main_health_capped: u8,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier_5: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps_5: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance_5: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_4_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_4_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_4_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_4_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_4_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_4_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_4_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_4_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_4_main_health_capped: u8,
    /// Damage multiplier (unverified) `[respawn?]`
    pub damage_multiplier_6: u32,
    /// Damage over time multiplier (unverified) `[respawn?]`
    pub damage_multiplier_dps_6: u32,
    /// Durable damage share (unverified) `[respawn?]`
    pub durable_resistance_6: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_5_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_5_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_5_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_5_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_5_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_5_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_5_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_5_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_5_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_6_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_6_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_6_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_6_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_6_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_6_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_6_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_6_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_6_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_6_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_7_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_7_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_7_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_7_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_7_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_7_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_7_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_7_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_7_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_7_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_8_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_8_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_8_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_8_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_8_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_8_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_8_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_8_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_8_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_8_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_9_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_9_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_9_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_9_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_9_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_9_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_9_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_9_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_9_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_9_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_10_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_10_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_10_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_10_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_10_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_10_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_10_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_10_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_10_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_10_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_11_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_11_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_11_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_11_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_11_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_11_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_11_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_11_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_11_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_11_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_12_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_12_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_12_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_12_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_12_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_12_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_12_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_12_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_12_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_12_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_13_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_13_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_13_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_13_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_13_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_13_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_13_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_13_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_13_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_13_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_14_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_14_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_14_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_14_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_14_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_14_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_14_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_14_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_14_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_14_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_15_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_15_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_15_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_15_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_15_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_15_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_15_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_15_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_15_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_15_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_16_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_16_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_16_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_16_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_16_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_16_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_16_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_16_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_16_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_16_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_17_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_17_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_17_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_17_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_17_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_17_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_17_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_17_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_17_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_17_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_18_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_18_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_18_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_18_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_18_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_18_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_18_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_18_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_18_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_18_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_19_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_19_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_19_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_19_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_19_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_19_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_19_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_19_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_19_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_19_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_20_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_20_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_20_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_20_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_20_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_20_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_20_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_20_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_20_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_20_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_21_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_21_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_21_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_21_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_21_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_21_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_21_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_21_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_21_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_21_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_22_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_22_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_22_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_22_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_22_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_22_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_22_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_22_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_22_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_22_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_23_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_23_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_23_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_23_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_23_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_23_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_23_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_23_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_23_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_23_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_24_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_24_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_24_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_24_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_24_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_24_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_24_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_24_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_24_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_24_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_25_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_25_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_25_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_25_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_25_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_25_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_25_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_25_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_25_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_25_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_26_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_26_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_26_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_26_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_26_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_26_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_26_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_26_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_26_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_26_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_27_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_27_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_27_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_27_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_27_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_27_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_27_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_27_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_27_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_27_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_28_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_28_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_28_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_28_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_28_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_28_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_28_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_28_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_28_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_28_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_29_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_29_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_29_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_29_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_29_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_29_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_29_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_29_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_29_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_29_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_30_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_30_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_30_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_30_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_30_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_30_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_30_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_30_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_30_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_30_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_31_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_31_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_31_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_31_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_31_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_31_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_31_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_31_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_31_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_31_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_32_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_32_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_32_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_32_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_32_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_32_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_32_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_32_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_32_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_32_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_33_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_33_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_33_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_33_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_33_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_33_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_33_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_33_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_33_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_33_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_34_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_34_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_34_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_34_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_34_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_34_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_34_affects_main_health: f32,
    /// Own explosion share (unverified) `[respawn?]`
    pub zone_34_affected_by_explosions: u8,
    /// Explosion damage taken (unverified) `[respawn?]`
    pub zone_34_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_34_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_35_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_35_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_35_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_35_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_35_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_35_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_35_affects_main_health: f32,
    /// Explosive damage percentage (unverified) `[respawn?]`
    pub zone_35_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_35_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_36_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_36_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_36_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_36_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_36_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_36_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_36_affects_main_health: f32,
    /// Explosive damage percentage (unverified) `[respawn?]`
    pub zone_36_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_36_main_health_capped: u8,
    /// Durable resistance (unverified) `[respawn?]`
    pub zone_37_durable_resistance: f32,
    /// Armor (unverified) `[respawn?]`
    pub zone_37_armor: u32,
    /// Health (unverified) `[respawn?]`
    pub zone_37_health: i32,
    /// Constitution (unverified) `[respawn?]`
    pub zone_37_constitution: i32,
    /// Downs on death (unverified) `[respawn?]`
    pub zone_37_downs_on_death: u8,
    /// Fatal (unverified) `[respawn?]`
    pub zone_37_fatal: u8,
    /// Affects main health (unverified) `[respawn?]`
    pub zone_37_affects_main_health: f32,
    /// Explosive damage percentage (unverified) `[respawn?]`
    pub zone_37_explosive_damage_percentage: f32,
    /// Main health capped (unverified) `[respawn?]`
    pub zone_37_main_health_capped: u8,
    /// element damage 0: the element (0 matches damage with no element)
    /// (unverified) `[now?]`
    pub element_0_type: u32,
    /// element damage 0: multiplier of that element's damage (unverified)
    /// `[now?]`
    pub element_0_multiplier: f32,
    /// element damage 1: the element (0 matches damage with no element)
    /// (unverified) `[now?]`
    pub element_1_type: u32,
    /// element damage 1: multiplier of that element's damage (unverified)
    /// `[now?]`
    pub element_1_multiplier: f32,
    /// element damage 2: the element (0 matches damage with no element)
    /// (unverified) `[now?]`
    pub element_2_type: u32,
    /// element damage 2: multiplier of that element's damage (unverified)
    /// `[now?]`
    pub element_2_multiplier: f32,
    /// element damage 3: the element (0 matches damage with no element)
    /// (unverified) `[now?]`
    pub element_3_type: u32,
    /// element damage 3: multiplier of that element's damage (unverified)
    /// `[now?]`
    pub element_3_multiplier: f32,
}

unsafe impl Component for Health {
    type Raw = HfHealth;

    const NAME: &'static str = "HealthComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            health: raw.health,
            health_change_rate: raw.health_change_rate,
            health_change_rate_disabled: raw.health_change_rate_disabled,
            regeneration_cooldown: raw.regeneration_cooldown,
            regeneration_segments: raw.regeneration_segments,
            regeneration_change_rate: raw.regeneration_change_rate,
            constitution: raw.constitution,
            constitution_rate: raw.constitution_rate,
            zone_bleedout_change_rate: raw.zone_bleedout_change_rate,
            durable_resistance_7: raw.durable_resistance_7,
            armor_118: raw.armor_118,
            explosive_damage_percentage: raw.explosive_damage_percentage,
            damage_multiplier_4: raw.damage_multiplier_4,
            damage_multiplier_dps_4: raw.damage_multiplier_dps_4,
            durable_resistance_4: raw.durable_resistance_4,
            armor: raw.armor,
            health_2f0: raw.health_2f0,
            zone_0_constitution: raw.zone_0_constitution,
            zone_0_downs_on_death: raw.zone_0_downs_on_death,
            zone_0_fatal: raw.zone_0_fatal,
            affects_main_health: raw.affects_main_health,
            zone_0_affected_by_explosions: raw.zone_0_affected_by_explosions,
            zone_0_explosive_damage_percentage: raw.zone_0_explosive_damage_percentage,
            zone_0_main_health_capped: raw.zone_0_main_health_capped,
            damage_multiplier_3: raw.damage_multiplier_3,
            damage_multiplier_dps_3: raw.damage_multiplier_dps_3,
            durable_resistance_3: raw.durable_resistance_3,
            armor_2: raw.armor_2,
            health_2: raw.health_2,
            zone_1_constitution: raw.zone_1_constitution,
            zone_1_downs_on_death: raw.zone_1_downs_on_death,
            zone_1_fatal: raw.zone_1_fatal,
            zone_1_affects_main_health: raw.zone_1_affects_main_health,
            zone_1_affected_by_explosions: raw.zone_1_affected_by_explosions,
            zone_1_explosive_damage_percentage: raw.zone_1_explosive_damage_percentage,
            zone_1_main_health_capped: raw.zone_1_main_health_capped,
            damage_multiplier: raw.damage_multiplier,
            damage_multiplier_dps: raw.damage_multiplier_dps,
            durable_resistance: raw.durable_resistance,
            zone_2_armor: raw.zone_2_armor,
            zone_2_health: raw.zone_2_health,
            zone_2_constitution: raw.zone_2_constitution,
            zone_2_downs_on_death: raw.zone_2_downs_on_death,
            zone_2_fatal: raw.zone_2_fatal,
            zone_2_affects_main_health: raw.zone_2_affects_main_health,
            zone_2_affected_by_explosions: raw.zone_2_affected_by_explosions,
            zone_2_explosive_damage_percentage: raw.zone_2_explosive_damage_percentage,
            zone_2_main_health_capped: raw.zone_2_main_health_capped,
            damage_multiplier_2: raw.damage_multiplier_2,
            damage_multiplier_dps_2: raw.damage_multiplier_dps_2,
            durable_resistance_2: raw.durable_resistance_2,
            zone_3_armor: raw.zone_3_armor,
            zone_3_health: raw.zone_3_health,
            zone_3_constitution: raw.zone_3_constitution,
            zone_3_downs_on_death: raw.zone_3_downs_on_death,
            zone_3_fatal: raw.zone_3_fatal,
            zone_3_affects_main_health: raw.zone_3_affects_main_health,
            zone_3_affected_by_explosions: raw.zone_3_affected_by_explosions,
            zone_3_explosive_damage_percentage: raw.zone_3_explosive_damage_percentage,
            zone_3_main_health_capped: raw.zone_3_main_health_capped,
            damage_multiplier_5: raw.damage_multiplier_5,
            damage_multiplier_dps_5: raw.damage_multiplier_dps_5,
            durable_resistance_5: raw.durable_resistance_5,
            zone_4_armor: raw.zone_4_armor,
            zone_4_health: raw.zone_4_health,
            zone_4_constitution: raw.zone_4_constitution,
            zone_4_downs_on_death: raw.zone_4_downs_on_death,
            zone_4_fatal: raw.zone_4_fatal,
            zone_4_affects_main_health: raw.zone_4_affects_main_health,
            zone_4_affected_by_explosions: raw.zone_4_affected_by_explosions,
            zone_4_explosive_damage_percentage: raw.zone_4_explosive_damage_percentage,
            zone_4_main_health_capped: raw.zone_4_main_health_capped,
            damage_multiplier_6: raw.damage_multiplier_6,
            damage_multiplier_dps_6: raw.damage_multiplier_dps_6,
            durable_resistance_6: raw.durable_resistance_6,
            zone_5_armor: raw.zone_5_armor,
            zone_5_health: raw.zone_5_health,
            zone_5_constitution: raw.zone_5_constitution,
            zone_5_downs_on_death: raw.zone_5_downs_on_death,
            zone_5_fatal: raw.zone_5_fatal,
            zone_5_affects_main_health: raw.zone_5_affects_main_health,
            zone_5_affected_by_explosions: raw.zone_5_affected_by_explosions,
            zone_5_explosive_damage_percentage: raw.zone_5_explosive_damage_percentage,
            zone_5_main_health_capped: raw.zone_5_main_health_capped,
            zone_6_durable_resistance: raw.zone_6_durable_resistance,
            zone_6_armor: raw.zone_6_armor,
            zone_6_health: raw.zone_6_health,
            zone_6_constitution: raw.zone_6_constitution,
            zone_6_downs_on_death: raw.zone_6_downs_on_death,
            zone_6_fatal: raw.zone_6_fatal,
            zone_6_affects_main_health: raw.zone_6_affects_main_health,
            zone_6_affected_by_explosions: raw.zone_6_affected_by_explosions,
            zone_6_explosive_damage_percentage: raw.zone_6_explosive_damage_percentage,
            zone_6_main_health_capped: raw.zone_6_main_health_capped,
            zone_7_durable_resistance: raw.zone_7_durable_resistance,
            zone_7_armor: raw.zone_7_armor,
            zone_7_health: raw.zone_7_health,
            zone_7_constitution: raw.zone_7_constitution,
            zone_7_downs_on_death: raw.zone_7_downs_on_death,
            zone_7_fatal: raw.zone_7_fatal,
            zone_7_affects_main_health: raw.zone_7_affects_main_health,
            zone_7_affected_by_explosions: raw.zone_7_affected_by_explosions,
            zone_7_explosive_damage_percentage: raw.zone_7_explosive_damage_percentage,
            zone_7_main_health_capped: raw.zone_7_main_health_capped,
            zone_8_durable_resistance: raw.zone_8_durable_resistance,
            zone_8_armor: raw.zone_8_armor,
            zone_8_health: raw.zone_8_health,
            zone_8_constitution: raw.zone_8_constitution,
            zone_8_downs_on_death: raw.zone_8_downs_on_death,
            zone_8_fatal: raw.zone_8_fatal,
            zone_8_affects_main_health: raw.zone_8_affects_main_health,
            zone_8_affected_by_explosions: raw.zone_8_affected_by_explosions,
            zone_8_explosive_damage_percentage: raw.zone_8_explosive_damage_percentage,
            zone_8_main_health_capped: raw.zone_8_main_health_capped,
            zone_9_durable_resistance: raw.zone_9_durable_resistance,
            zone_9_armor: raw.zone_9_armor,
            zone_9_health: raw.zone_9_health,
            zone_9_constitution: raw.zone_9_constitution,
            zone_9_downs_on_death: raw.zone_9_downs_on_death,
            zone_9_fatal: raw.zone_9_fatal,
            zone_9_affects_main_health: raw.zone_9_affects_main_health,
            zone_9_affected_by_explosions: raw.zone_9_affected_by_explosions,
            zone_9_explosive_damage_percentage: raw.zone_9_explosive_damage_percentage,
            zone_9_main_health_capped: raw.zone_9_main_health_capped,
            zone_10_durable_resistance: raw.zone_10_durable_resistance,
            zone_10_armor: raw.zone_10_armor,
            zone_10_health: raw.zone_10_health,
            zone_10_constitution: raw.zone_10_constitution,
            zone_10_downs_on_death: raw.zone_10_downs_on_death,
            zone_10_fatal: raw.zone_10_fatal,
            zone_10_affects_main_health: raw.zone_10_affects_main_health,
            zone_10_affected_by_explosions: raw.zone_10_affected_by_explosions,
            zone_10_explosive_damage_percentage: raw.zone_10_explosive_damage_percentage,
            zone_10_main_health_capped: raw.zone_10_main_health_capped,
            zone_11_durable_resistance: raw.zone_11_durable_resistance,
            zone_11_armor: raw.zone_11_armor,
            zone_11_health: raw.zone_11_health,
            zone_11_constitution: raw.zone_11_constitution,
            zone_11_downs_on_death: raw.zone_11_downs_on_death,
            zone_11_fatal: raw.zone_11_fatal,
            zone_11_affects_main_health: raw.zone_11_affects_main_health,
            zone_11_affected_by_explosions: raw.zone_11_affected_by_explosions,
            zone_11_explosive_damage_percentage: raw.zone_11_explosive_damage_percentage,
            zone_11_main_health_capped: raw.zone_11_main_health_capped,
            zone_12_durable_resistance: raw.zone_12_durable_resistance,
            zone_12_armor: raw.zone_12_armor,
            zone_12_health: raw.zone_12_health,
            zone_12_constitution: raw.zone_12_constitution,
            zone_12_downs_on_death: raw.zone_12_downs_on_death,
            zone_12_fatal: raw.zone_12_fatal,
            zone_12_affects_main_health: raw.zone_12_affects_main_health,
            zone_12_affected_by_explosions: raw.zone_12_affected_by_explosions,
            zone_12_explosive_damage_percentage: raw.zone_12_explosive_damage_percentage,
            zone_12_main_health_capped: raw.zone_12_main_health_capped,
            zone_13_durable_resistance: raw.zone_13_durable_resistance,
            zone_13_armor: raw.zone_13_armor,
            zone_13_health: raw.zone_13_health,
            zone_13_constitution: raw.zone_13_constitution,
            zone_13_downs_on_death: raw.zone_13_downs_on_death,
            zone_13_fatal: raw.zone_13_fatal,
            zone_13_affects_main_health: raw.zone_13_affects_main_health,
            zone_13_affected_by_explosions: raw.zone_13_affected_by_explosions,
            zone_13_explosive_damage_percentage: raw.zone_13_explosive_damage_percentage,
            zone_13_main_health_capped: raw.zone_13_main_health_capped,
            zone_14_durable_resistance: raw.zone_14_durable_resistance,
            zone_14_armor: raw.zone_14_armor,
            zone_14_health: raw.zone_14_health,
            zone_14_constitution: raw.zone_14_constitution,
            zone_14_downs_on_death: raw.zone_14_downs_on_death,
            zone_14_fatal: raw.zone_14_fatal,
            zone_14_affects_main_health: raw.zone_14_affects_main_health,
            zone_14_affected_by_explosions: raw.zone_14_affected_by_explosions,
            zone_14_explosive_damage_percentage: raw.zone_14_explosive_damage_percentage,
            zone_14_main_health_capped: raw.zone_14_main_health_capped,
            zone_15_durable_resistance: raw.zone_15_durable_resistance,
            zone_15_armor: raw.zone_15_armor,
            zone_15_health: raw.zone_15_health,
            zone_15_constitution: raw.zone_15_constitution,
            zone_15_downs_on_death: raw.zone_15_downs_on_death,
            zone_15_fatal: raw.zone_15_fatal,
            zone_15_affects_main_health: raw.zone_15_affects_main_health,
            zone_15_affected_by_explosions: raw.zone_15_affected_by_explosions,
            zone_15_explosive_damage_percentage: raw.zone_15_explosive_damage_percentage,
            zone_15_main_health_capped: raw.zone_15_main_health_capped,
            zone_16_durable_resistance: raw.zone_16_durable_resistance,
            zone_16_armor: raw.zone_16_armor,
            zone_16_health: raw.zone_16_health,
            zone_16_constitution: raw.zone_16_constitution,
            zone_16_downs_on_death: raw.zone_16_downs_on_death,
            zone_16_fatal: raw.zone_16_fatal,
            zone_16_affects_main_health: raw.zone_16_affects_main_health,
            zone_16_affected_by_explosions: raw.zone_16_affected_by_explosions,
            zone_16_explosive_damage_percentage: raw.zone_16_explosive_damage_percentage,
            zone_16_main_health_capped: raw.zone_16_main_health_capped,
            zone_17_durable_resistance: raw.zone_17_durable_resistance,
            zone_17_armor: raw.zone_17_armor,
            zone_17_health: raw.zone_17_health,
            zone_17_constitution: raw.zone_17_constitution,
            zone_17_downs_on_death: raw.zone_17_downs_on_death,
            zone_17_fatal: raw.zone_17_fatal,
            zone_17_affects_main_health: raw.zone_17_affects_main_health,
            zone_17_affected_by_explosions: raw.zone_17_affected_by_explosions,
            zone_17_explosive_damage_percentage: raw.zone_17_explosive_damage_percentage,
            zone_17_main_health_capped: raw.zone_17_main_health_capped,
            zone_18_durable_resistance: raw.zone_18_durable_resistance,
            zone_18_armor: raw.zone_18_armor,
            zone_18_health: raw.zone_18_health,
            zone_18_constitution: raw.zone_18_constitution,
            zone_18_downs_on_death: raw.zone_18_downs_on_death,
            zone_18_fatal: raw.zone_18_fatal,
            zone_18_affects_main_health: raw.zone_18_affects_main_health,
            zone_18_affected_by_explosions: raw.zone_18_affected_by_explosions,
            zone_18_explosive_damage_percentage: raw.zone_18_explosive_damage_percentage,
            zone_18_main_health_capped: raw.zone_18_main_health_capped,
            zone_19_durable_resistance: raw.zone_19_durable_resistance,
            zone_19_armor: raw.zone_19_armor,
            zone_19_health: raw.zone_19_health,
            zone_19_constitution: raw.zone_19_constitution,
            zone_19_downs_on_death: raw.zone_19_downs_on_death,
            zone_19_fatal: raw.zone_19_fatal,
            zone_19_affects_main_health: raw.zone_19_affects_main_health,
            zone_19_affected_by_explosions: raw.zone_19_affected_by_explosions,
            zone_19_explosive_damage_percentage: raw.zone_19_explosive_damage_percentage,
            zone_19_main_health_capped: raw.zone_19_main_health_capped,
            zone_20_durable_resistance: raw.zone_20_durable_resistance,
            zone_20_armor: raw.zone_20_armor,
            zone_20_health: raw.zone_20_health,
            zone_20_constitution: raw.zone_20_constitution,
            zone_20_downs_on_death: raw.zone_20_downs_on_death,
            zone_20_fatal: raw.zone_20_fatal,
            zone_20_affects_main_health: raw.zone_20_affects_main_health,
            zone_20_affected_by_explosions: raw.zone_20_affected_by_explosions,
            zone_20_explosive_damage_percentage: raw.zone_20_explosive_damage_percentage,
            zone_20_main_health_capped: raw.zone_20_main_health_capped,
            zone_21_durable_resistance: raw.zone_21_durable_resistance,
            zone_21_armor: raw.zone_21_armor,
            zone_21_health: raw.zone_21_health,
            zone_21_constitution: raw.zone_21_constitution,
            zone_21_downs_on_death: raw.zone_21_downs_on_death,
            zone_21_fatal: raw.zone_21_fatal,
            zone_21_affects_main_health: raw.zone_21_affects_main_health,
            zone_21_affected_by_explosions: raw.zone_21_affected_by_explosions,
            zone_21_explosive_damage_percentage: raw.zone_21_explosive_damage_percentage,
            zone_21_main_health_capped: raw.zone_21_main_health_capped,
            zone_22_durable_resistance: raw.zone_22_durable_resistance,
            zone_22_armor: raw.zone_22_armor,
            zone_22_health: raw.zone_22_health,
            zone_22_constitution: raw.zone_22_constitution,
            zone_22_downs_on_death: raw.zone_22_downs_on_death,
            zone_22_fatal: raw.zone_22_fatal,
            zone_22_affects_main_health: raw.zone_22_affects_main_health,
            zone_22_affected_by_explosions: raw.zone_22_affected_by_explosions,
            zone_22_explosive_damage_percentage: raw.zone_22_explosive_damage_percentage,
            zone_22_main_health_capped: raw.zone_22_main_health_capped,
            zone_23_durable_resistance: raw.zone_23_durable_resistance,
            zone_23_armor: raw.zone_23_armor,
            zone_23_health: raw.zone_23_health,
            zone_23_constitution: raw.zone_23_constitution,
            zone_23_downs_on_death: raw.zone_23_downs_on_death,
            zone_23_fatal: raw.zone_23_fatal,
            zone_23_affects_main_health: raw.zone_23_affects_main_health,
            zone_23_affected_by_explosions: raw.zone_23_affected_by_explosions,
            zone_23_explosive_damage_percentage: raw.zone_23_explosive_damage_percentage,
            zone_23_main_health_capped: raw.zone_23_main_health_capped,
            zone_24_durable_resistance: raw.zone_24_durable_resistance,
            zone_24_armor: raw.zone_24_armor,
            zone_24_health: raw.zone_24_health,
            zone_24_constitution: raw.zone_24_constitution,
            zone_24_downs_on_death: raw.zone_24_downs_on_death,
            zone_24_fatal: raw.zone_24_fatal,
            zone_24_affects_main_health: raw.zone_24_affects_main_health,
            zone_24_affected_by_explosions: raw.zone_24_affected_by_explosions,
            zone_24_explosive_damage_percentage: raw.zone_24_explosive_damage_percentage,
            zone_24_main_health_capped: raw.zone_24_main_health_capped,
            zone_25_durable_resistance: raw.zone_25_durable_resistance,
            zone_25_armor: raw.zone_25_armor,
            zone_25_health: raw.zone_25_health,
            zone_25_constitution: raw.zone_25_constitution,
            zone_25_downs_on_death: raw.zone_25_downs_on_death,
            zone_25_fatal: raw.zone_25_fatal,
            zone_25_affects_main_health: raw.zone_25_affects_main_health,
            zone_25_affected_by_explosions: raw.zone_25_affected_by_explosions,
            zone_25_explosive_damage_percentage: raw.zone_25_explosive_damage_percentage,
            zone_25_main_health_capped: raw.zone_25_main_health_capped,
            zone_26_durable_resistance: raw.zone_26_durable_resistance,
            zone_26_armor: raw.zone_26_armor,
            zone_26_health: raw.zone_26_health,
            zone_26_constitution: raw.zone_26_constitution,
            zone_26_downs_on_death: raw.zone_26_downs_on_death,
            zone_26_fatal: raw.zone_26_fatal,
            zone_26_affects_main_health: raw.zone_26_affects_main_health,
            zone_26_affected_by_explosions: raw.zone_26_affected_by_explosions,
            zone_26_explosive_damage_percentage: raw.zone_26_explosive_damage_percentage,
            zone_26_main_health_capped: raw.zone_26_main_health_capped,
            zone_27_durable_resistance: raw.zone_27_durable_resistance,
            zone_27_armor: raw.zone_27_armor,
            zone_27_health: raw.zone_27_health,
            zone_27_constitution: raw.zone_27_constitution,
            zone_27_downs_on_death: raw.zone_27_downs_on_death,
            zone_27_fatal: raw.zone_27_fatal,
            zone_27_affects_main_health: raw.zone_27_affects_main_health,
            zone_27_affected_by_explosions: raw.zone_27_affected_by_explosions,
            zone_27_explosive_damage_percentage: raw.zone_27_explosive_damage_percentage,
            zone_27_main_health_capped: raw.zone_27_main_health_capped,
            zone_28_durable_resistance: raw.zone_28_durable_resistance,
            zone_28_armor: raw.zone_28_armor,
            zone_28_health: raw.zone_28_health,
            zone_28_constitution: raw.zone_28_constitution,
            zone_28_downs_on_death: raw.zone_28_downs_on_death,
            zone_28_fatal: raw.zone_28_fatal,
            zone_28_affects_main_health: raw.zone_28_affects_main_health,
            zone_28_affected_by_explosions: raw.zone_28_affected_by_explosions,
            zone_28_explosive_damage_percentage: raw.zone_28_explosive_damage_percentage,
            zone_28_main_health_capped: raw.zone_28_main_health_capped,
            zone_29_durable_resistance: raw.zone_29_durable_resistance,
            zone_29_armor: raw.zone_29_armor,
            zone_29_health: raw.zone_29_health,
            zone_29_constitution: raw.zone_29_constitution,
            zone_29_downs_on_death: raw.zone_29_downs_on_death,
            zone_29_fatal: raw.zone_29_fatal,
            zone_29_affects_main_health: raw.zone_29_affects_main_health,
            zone_29_affected_by_explosions: raw.zone_29_affected_by_explosions,
            zone_29_explosive_damage_percentage: raw.zone_29_explosive_damage_percentage,
            zone_29_main_health_capped: raw.zone_29_main_health_capped,
            zone_30_durable_resistance: raw.zone_30_durable_resistance,
            zone_30_armor: raw.zone_30_armor,
            zone_30_health: raw.zone_30_health,
            zone_30_constitution: raw.zone_30_constitution,
            zone_30_downs_on_death: raw.zone_30_downs_on_death,
            zone_30_fatal: raw.zone_30_fatal,
            zone_30_affects_main_health: raw.zone_30_affects_main_health,
            zone_30_affected_by_explosions: raw.zone_30_affected_by_explosions,
            zone_30_explosive_damage_percentage: raw.zone_30_explosive_damage_percentage,
            zone_30_main_health_capped: raw.zone_30_main_health_capped,
            zone_31_durable_resistance: raw.zone_31_durable_resistance,
            zone_31_armor: raw.zone_31_armor,
            zone_31_health: raw.zone_31_health,
            zone_31_constitution: raw.zone_31_constitution,
            zone_31_downs_on_death: raw.zone_31_downs_on_death,
            zone_31_fatal: raw.zone_31_fatal,
            zone_31_affects_main_health: raw.zone_31_affects_main_health,
            zone_31_affected_by_explosions: raw.zone_31_affected_by_explosions,
            zone_31_explosive_damage_percentage: raw.zone_31_explosive_damage_percentage,
            zone_31_main_health_capped: raw.zone_31_main_health_capped,
            zone_32_durable_resistance: raw.zone_32_durable_resistance,
            zone_32_armor: raw.zone_32_armor,
            zone_32_health: raw.zone_32_health,
            zone_32_constitution: raw.zone_32_constitution,
            zone_32_downs_on_death: raw.zone_32_downs_on_death,
            zone_32_fatal: raw.zone_32_fatal,
            zone_32_affects_main_health: raw.zone_32_affects_main_health,
            zone_32_affected_by_explosions: raw.zone_32_affected_by_explosions,
            zone_32_explosive_damage_percentage: raw.zone_32_explosive_damage_percentage,
            zone_32_main_health_capped: raw.zone_32_main_health_capped,
            zone_33_durable_resistance: raw.zone_33_durable_resistance,
            zone_33_armor: raw.zone_33_armor,
            zone_33_health: raw.zone_33_health,
            zone_33_constitution: raw.zone_33_constitution,
            zone_33_downs_on_death: raw.zone_33_downs_on_death,
            zone_33_fatal: raw.zone_33_fatal,
            zone_33_affects_main_health: raw.zone_33_affects_main_health,
            zone_33_affected_by_explosions: raw.zone_33_affected_by_explosions,
            zone_33_explosive_damage_percentage: raw.zone_33_explosive_damage_percentage,
            zone_33_main_health_capped: raw.zone_33_main_health_capped,
            zone_34_durable_resistance: raw.zone_34_durable_resistance,
            zone_34_armor: raw.zone_34_armor,
            zone_34_health: raw.zone_34_health,
            zone_34_constitution: raw.zone_34_constitution,
            zone_34_downs_on_death: raw.zone_34_downs_on_death,
            zone_34_fatal: raw.zone_34_fatal,
            zone_34_affects_main_health: raw.zone_34_affects_main_health,
            zone_34_affected_by_explosions: raw.zone_34_affected_by_explosions,
            zone_34_explosive_damage_percentage: raw.zone_34_explosive_damage_percentage,
            zone_34_main_health_capped: raw.zone_34_main_health_capped,
            zone_35_durable_resistance: raw.zone_35_durable_resistance,
            zone_35_armor: raw.zone_35_armor,
            zone_35_health: raw.zone_35_health,
            zone_35_constitution: raw.zone_35_constitution,
            zone_35_downs_on_death: raw.zone_35_downs_on_death,
            zone_35_fatal: raw.zone_35_fatal,
            zone_35_affects_main_health: raw.zone_35_affects_main_health,
            zone_35_explosive_damage_percentage: raw.zone_35_explosive_damage_percentage,
            zone_35_main_health_capped: raw.zone_35_main_health_capped,
            zone_36_durable_resistance: raw.zone_36_durable_resistance,
            zone_36_armor: raw.zone_36_armor,
            zone_36_health: raw.zone_36_health,
            zone_36_constitution: raw.zone_36_constitution,
            zone_36_downs_on_death: raw.zone_36_downs_on_death,
            zone_36_fatal: raw.zone_36_fatal,
            zone_36_affects_main_health: raw.zone_36_affects_main_health,
            zone_36_explosive_damage_percentage: raw.zone_36_explosive_damage_percentage,
            zone_36_main_health_capped: raw.zone_36_main_health_capped,
            zone_37_durable_resistance: raw.zone_37_durable_resistance,
            zone_37_armor: raw.zone_37_armor,
            zone_37_health: raw.zone_37_health,
            zone_37_constitution: raw.zone_37_constitution,
            zone_37_downs_on_death: raw.zone_37_downs_on_death,
            zone_37_fatal: raw.zone_37_fatal,
            zone_37_affects_main_health: raw.zone_37_affects_main_health,
            zone_37_explosive_damage_percentage: raw.zone_37_explosive_damage_percentage,
            zone_37_main_health_capped: raw.zone_37_main_health_capped,
            element_0_type: raw.element_0_type,
            element_0_multiplier: raw.element_0_multiplier,
            element_1_type: raw.element_1_type,
            element_1_multiplier: raw.element_1_multiplier,
            element_2_type: raw.element_2_type,
            element_2_multiplier: raw.element_2_multiplier,
            element_3_type: raw.element_3_type,
            element_3_multiplier: raw.element_3_multiplier,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.health = self.health;
        raw.health_change_rate = self.health_change_rate;
        raw.health_change_rate_disabled = self.health_change_rate_disabled;
        raw.regeneration_cooldown = self.regeneration_cooldown;
        raw.regeneration_segments = self.regeneration_segments;
        raw.regeneration_change_rate = self.regeneration_change_rate;
        raw.constitution = self.constitution;
        raw.constitution_rate = self.constitution_rate;
        raw.zone_bleedout_change_rate = self.zone_bleedout_change_rate;
        raw.durable_resistance_7 = self.durable_resistance_7;
        raw.armor_118 = self.armor_118;
        raw.explosive_damage_percentage = self.explosive_damage_percentage;
        raw.damage_multiplier_4 = self.damage_multiplier_4;
        raw.damage_multiplier_dps_4 = self.damage_multiplier_dps_4;
        raw.durable_resistance_4 = self.durable_resistance_4;
        raw.armor = self.armor;
        raw.health_2f0 = self.health_2f0;
        raw.zone_0_constitution = self.zone_0_constitution;
        raw.zone_0_downs_on_death = self.zone_0_downs_on_death;
        raw.zone_0_fatal = self.zone_0_fatal;
        raw.affects_main_health = self.affects_main_health;
        raw.zone_0_affected_by_explosions = self.zone_0_affected_by_explosions;
        raw.zone_0_explosive_damage_percentage = self.zone_0_explosive_damage_percentage;
        raw.zone_0_main_health_capped = self.zone_0_main_health_capped;
        raw.damage_multiplier_3 = self.damage_multiplier_3;
        raw.damage_multiplier_dps_3 = self.damage_multiplier_dps_3;
        raw.durable_resistance_3 = self.durable_resistance_3;
        raw.armor_2 = self.armor_2;
        raw.health_2 = self.health_2;
        raw.zone_1_constitution = self.zone_1_constitution;
        raw.zone_1_downs_on_death = self.zone_1_downs_on_death;
        raw.zone_1_fatal = self.zone_1_fatal;
        raw.zone_1_affects_main_health = self.zone_1_affects_main_health;
        raw.zone_1_affected_by_explosions = self.zone_1_affected_by_explosions;
        raw.zone_1_explosive_damage_percentage = self.zone_1_explosive_damage_percentage;
        raw.zone_1_main_health_capped = self.zone_1_main_health_capped;
        raw.damage_multiplier = self.damage_multiplier;
        raw.damage_multiplier_dps = self.damage_multiplier_dps;
        raw.durable_resistance = self.durable_resistance;
        raw.zone_2_armor = self.zone_2_armor;
        raw.zone_2_health = self.zone_2_health;
        raw.zone_2_constitution = self.zone_2_constitution;
        raw.zone_2_downs_on_death = self.zone_2_downs_on_death;
        raw.zone_2_fatal = self.zone_2_fatal;
        raw.zone_2_affects_main_health = self.zone_2_affects_main_health;
        raw.zone_2_affected_by_explosions = self.zone_2_affected_by_explosions;
        raw.zone_2_explosive_damage_percentage = self.zone_2_explosive_damage_percentage;
        raw.zone_2_main_health_capped = self.zone_2_main_health_capped;
        raw.damage_multiplier_2 = self.damage_multiplier_2;
        raw.damage_multiplier_dps_2 = self.damage_multiplier_dps_2;
        raw.durable_resistance_2 = self.durable_resistance_2;
        raw.zone_3_armor = self.zone_3_armor;
        raw.zone_3_health = self.zone_3_health;
        raw.zone_3_constitution = self.zone_3_constitution;
        raw.zone_3_downs_on_death = self.zone_3_downs_on_death;
        raw.zone_3_fatal = self.zone_3_fatal;
        raw.zone_3_affects_main_health = self.zone_3_affects_main_health;
        raw.zone_3_affected_by_explosions = self.zone_3_affected_by_explosions;
        raw.zone_3_explosive_damage_percentage = self.zone_3_explosive_damage_percentage;
        raw.zone_3_main_health_capped = self.zone_3_main_health_capped;
        raw.damage_multiplier_5 = self.damage_multiplier_5;
        raw.damage_multiplier_dps_5 = self.damage_multiplier_dps_5;
        raw.durable_resistance_5 = self.durable_resistance_5;
        raw.zone_4_armor = self.zone_4_armor;
        raw.zone_4_health = self.zone_4_health;
        raw.zone_4_constitution = self.zone_4_constitution;
        raw.zone_4_downs_on_death = self.zone_4_downs_on_death;
        raw.zone_4_fatal = self.zone_4_fatal;
        raw.zone_4_affects_main_health = self.zone_4_affects_main_health;
        raw.zone_4_affected_by_explosions = self.zone_4_affected_by_explosions;
        raw.zone_4_explosive_damage_percentage = self.zone_4_explosive_damage_percentage;
        raw.zone_4_main_health_capped = self.zone_4_main_health_capped;
        raw.damage_multiplier_6 = self.damage_multiplier_6;
        raw.damage_multiplier_dps_6 = self.damage_multiplier_dps_6;
        raw.durable_resistance_6 = self.durable_resistance_6;
        raw.zone_5_armor = self.zone_5_armor;
        raw.zone_5_health = self.zone_5_health;
        raw.zone_5_constitution = self.zone_5_constitution;
        raw.zone_5_downs_on_death = self.zone_5_downs_on_death;
        raw.zone_5_fatal = self.zone_5_fatal;
        raw.zone_5_affects_main_health = self.zone_5_affects_main_health;
        raw.zone_5_affected_by_explosions = self.zone_5_affected_by_explosions;
        raw.zone_5_explosive_damage_percentage = self.zone_5_explosive_damage_percentage;
        raw.zone_5_main_health_capped = self.zone_5_main_health_capped;
        raw.zone_6_durable_resistance = self.zone_6_durable_resistance;
        raw.zone_6_armor = self.zone_6_armor;
        raw.zone_6_health = self.zone_6_health;
        raw.zone_6_constitution = self.zone_6_constitution;
        raw.zone_6_downs_on_death = self.zone_6_downs_on_death;
        raw.zone_6_fatal = self.zone_6_fatal;
        raw.zone_6_affects_main_health = self.zone_6_affects_main_health;
        raw.zone_6_affected_by_explosions = self.zone_6_affected_by_explosions;
        raw.zone_6_explosive_damage_percentage = self.zone_6_explosive_damage_percentage;
        raw.zone_6_main_health_capped = self.zone_6_main_health_capped;
        raw.zone_7_durable_resistance = self.zone_7_durable_resistance;
        raw.zone_7_armor = self.zone_7_armor;
        raw.zone_7_health = self.zone_7_health;
        raw.zone_7_constitution = self.zone_7_constitution;
        raw.zone_7_downs_on_death = self.zone_7_downs_on_death;
        raw.zone_7_fatal = self.zone_7_fatal;
        raw.zone_7_affects_main_health = self.zone_7_affects_main_health;
        raw.zone_7_affected_by_explosions = self.zone_7_affected_by_explosions;
        raw.zone_7_explosive_damage_percentage = self.zone_7_explosive_damage_percentage;
        raw.zone_7_main_health_capped = self.zone_7_main_health_capped;
        raw.zone_8_durable_resistance = self.zone_8_durable_resistance;
        raw.zone_8_armor = self.zone_8_armor;
        raw.zone_8_health = self.zone_8_health;
        raw.zone_8_constitution = self.zone_8_constitution;
        raw.zone_8_downs_on_death = self.zone_8_downs_on_death;
        raw.zone_8_fatal = self.zone_8_fatal;
        raw.zone_8_affects_main_health = self.zone_8_affects_main_health;
        raw.zone_8_affected_by_explosions = self.zone_8_affected_by_explosions;
        raw.zone_8_explosive_damage_percentage = self.zone_8_explosive_damage_percentage;
        raw.zone_8_main_health_capped = self.zone_8_main_health_capped;
        raw.zone_9_durable_resistance = self.zone_9_durable_resistance;
        raw.zone_9_armor = self.zone_9_armor;
        raw.zone_9_health = self.zone_9_health;
        raw.zone_9_constitution = self.zone_9_constitution;
        raw.zone_9_downs_on_death = self.zone_9_downs_on_death;
        raw.zone_9_fatal = self.zone_9_fatal;
        raw.zone_9_affects_main_health = self.zone_9_affects_main_health;
        raw.zone_9_affected_by_explosions = self.zone_9_affected_by_explosions;
        raw.zone_9_explosive_damage_percentage = self.zone_9_explosive_damage_percentage;
        raw.zone_9_main_health_capped = self.zone_9_main_health_capped;
        raw.zone_10_durable_resistance = self.zone_10_durable_resistance;
        raw.zone_10_armor = self.zone_10_armor;
        raw.zone_10_health = self.zone_10_health;
        raw.zone_10_constitution = self.zone_10_constitution;
        raw.zone_10_downs_on_death = self.zone_10_downs_on_death;
        raw.zone_10_fatal = self.zone_10_fatal;
        raw.zone_10_affects_main_health = self.zone_10_affects_main_health;
        raw.zone_10_affected_by_explosions = self.zone_10_affected_by_explosions;
        raw.zone_10_explosive_damage_percentage = self.zone_10_explosive_damage_percentage;
        raw.zone_10_main_health_capped = self.zone_10_main_health_capped;
        raw.zone_11_durable_resistance = self.zone_11_durable_resistance;
        raw.zone_11_armor = self.zone_11_armor;
        raw.zone_11_health = self.zone_11_health;
        raw.zone_11_constitution = self.zone_11_constitution;
        raw.zone_11_downs_on_death = self.zone_11_downs_on_death;
        raw.zone_11_fatal = self.zone_11_fatal;
        raw.zone_11_affects_main_health = self.zone_11_affects_main_health;
        raw.zone_11_affected_by_explosions = self.zone_11_affected_by_explosions;
        raw.zone_11_explosive_damage_percentage = self.zone_11_explosive_damage_percentage;
        raw.zone_11_main_health_capped = self.zone_11_main_health_capped;
        raw.zone_12_durable_resistance = self.zone_12_durable_resistance;
        raw.zone_12_armor = self.zone_12_armor;
        raw.zone_12_health = self.zone_12_health;
        raw.zone_12_constitution = self.zone_12_constitution;
        raw.zone_12_downs_on_death = self.zone_12_downs_on_death;
        raw.zone_12_fatal = self.zone_12_fatal;
        raw.zone_12_affects_main_health = self.zone_12_affects_main_health;
        raw.zone_12_affected_by_explosions = self.zone_12_affected_by_explosions;
        raw.zone_12_explosive_damage_percentage = self.zone_12_explosive_damage_percentage;
        raw.zone_12_main_health_capped = self.zone_12_main_health_capped;
        raw.zone_13_durable_resistance = self.zone_13_durable_resistance;
        raw.zone_13_armor = self.zone_13_armor;
        raw.zone_13_health = self.zone_13_health;
        raw.zone_13_constitution = self.zone_13_constitution;
        raw.zone_13_downs_on_death = self.zone_13_downs_on_death;
        raw.zone_13_fatal = self.zone_13_fatal;
        raw.zone_13_affects_main_health = self.zone_13_affects_main_health;
        raw.zone_13_affected_by_explosions = self.zone_13_affected_by_explosions;
        raw.zone_13_explosive_damage_percentage = self.zone_13_explosive_damage_percentage;
        raw.zone_13_main_health_capped = self.zone_13_main_health_capped;
        raw.zone_14_durable_resistance = self.zone_14_durable_resistance;
        raw.zone_14_armor = self.zone_14_armor;
        raw.zone_14_health = self.zone_14_health;
        raw.zone_14_constitution = self.zone_14_constitution;
        raw.zone_14_downs_on_death = self.zone_14_downs_on_death;
        raw.zone_14_fatal = self.zone_14_fatal;
        raw.zone_14_affects_main_health = self.zone_14_affects_main_health;
        raw.zone_14_affected_by_explosions = self.zone_14_affected_by_explosions;
        raw.zone_14_explosive_damage_percentage = self.zone_14_explosive_damage_percentage;
        raw.zone_14_main_health_capped = self.zone_14_main_health_capped;
        raw.zone_15_durable_resistance = self.zone_15_durable_resistance;
        raw.zone_15_armor = self.zone_15_armor;
        raw.zone_15_health = self.zone_15_health;
        raw.zone_15_constitution = self.zone_15_constitution;
        raw.zone_15_downs_on_death = self.zone_15_downs_on_death;
        raw.zone_15_fatal = self.zone_15_fatal;
        raw.zone_15_affects_main_health = self.zone_15_affects_main_health;
        raw.zone_15_affected_by_explosions = self.zone_15_affected_by_explosions;
        raw.zone_15_explosive_damage_percentage = self.zone_15_explosive_damage_percentage;
        raw.zone_15_main_health_capped = self.zone_15_main_health_capped;
        raw.zone_16_durable_resistance = self.zone_16_durable_resistance;
        raw.zone_16_armor = self.zone_16_armor;
        raw.zone_16_health = self.zone_16_health;
        raw.zone_16_constitution = self.zone_16_constitution;
        raw.zone_16_downs_on_death = self.zone_16_downs_on_death;
        raw.zone_16_fatal = self.zone_16_fatal;
        raw.zone_16_affects_main_health = self.zone_16_affects_main_health;
        raw.zone_16_affected_by_explosions = self.zone_16_affected_by_explosions;
        raw.zone_16_explosive_damage_percentage = self.zone_16_explosive_damage_percentage;
        raw.zone_16_main_health_capped = self.zone_16_main_health_capped;
        raw.zone_17_durable_resistance = self.zone_17_durable_resistance;
        raw.zone_17_armor = self.zone_17_armor;
        raw.zone_17_health = self.zone_17_health;
        raw.zone_17_constitution = self.zone_17_constitution;
        raw.zone_17_downs_on_death = self.zone_17_downs_on_death;
        raw.zone_17_fatal = self.zone_17_fatal;
        raw.zone_17_affects_main_health = self.zone_17_affects_main_health;
        raw.zone_17_affected_by_explosions = self.zone_17_affected_by_explosions;
        raw.zone_17_explosive_damage_percentage = self.zone_17_explosive_damage_percentage;
        raw.zone_17_main_health_capped = self.zone_17_main_health_capped;
        raw.zone_18_durable_resistance = self.zone_18_durable_resistance;
        raw.zone_18_armor = self.zone_18_armor;
        raw.zone_18_health = self.zone_18_health;
        raw.zone_18_constitution = self.zone_18_constitution;
        raw.zone_18_downs_on_death = self.zone_18_downs_on_death;
        raw.zone_18_fatal = self.zone_18_fatal;
        raw.zone_18_affects_main_health = self.zone_18_affects_main_health;
        raw.zone_18_affected_by_explosions = self.zone_18_affected_by_explosions;
        raw.zone_18_explosive_damage_percentage = self.zone_18_explosive_damage_percentage;
        raw.zone_18_main_health_capped = self.zone_18_main_health_capped;
        raw.zone_19_durable_resistance = self.zone_19_durable_resistance;
        raw.zone_19_armor = self.zone_19_armor;
        raw.zone_19_health = self.zone_19_health;
        raw.zone_19_constitution = self.zone_19_constitution;
        raw.zone_19_downs_on_death = self.zone_19_downs_on_death;
        raw.zone_19_fatal = self.zone_19_fatal;
        raw.zone_19_affects_main_health = self.zone_19_affects_main_health;
        raw.zone_19_affected_by_explosions = self.zone_19_affected_by_explosions;
        raw.zone_19_explosive_damage_percentage = self.zone_19_explosive_damage_percentage;
        raw.zone_19_main_health_capped = self.zone_19_main_health_capped;
        raw.zone_20_durable_resistance = self.zone_20_durable_resistance;
        raw.zone_20_armor = self.zone_20_armor;
        raw.zone_20_health = self.zone_20_health;
        raw.zone_20_constitution = self.zone_20_constitution;
        raw.zone_20_downs_on_death = self.zone_20_downs_on_death;
        raw.zone_20_fatal = self.zone_20_fatal;
        raw.zone_20_affects_main_health = self.zone_20_affects_main_health;
        raw.zone_20_affected_by_explosions = self.zone_20_affected_by_explosions;
        raw.zone_20_explosive_damage_percentage = self.zone_20_explosive_damage_percentage;
        raw.zone_20_main_health_capped = self.zone_20_main_health_capped;
        raw.zone_21_durable_resistance = self.zone_21_durable_resistance;
        raw.zone_21_armor = self.zone_21_armor;
        raw.zone_21_health = self.zone_21_health;
        raw.zone_21_constitution = self.zone_21_constitution;
        raw.zone_21_downs_on_death = self.zone_21_downs_on_death;
        raw.zone_21_fatal = self.zone_21_fatal;
        raw.zone_21_affects_main_health = self.zone_21_affects_main_health;
        raw.zone_21_affected_by_explosions = self.zone_21_affected_by_explosions;
        raw.zone_21_explosive_damage_percentage = self.zone_21_explosive_damage_percentage;
        raw.zone_21_main_health_capped = self.zone_21_main_health_capped;
        raw.zone_22_durable_resistance = self.zone_22_durable_resistance;
        raw.zone_22_armor = self.zone_22_armor;
        raw.zone_22_health = self.zone_22_health;
        raw.zone_22_constitution = self.zone_22_constitution;
        raw.zone_22_downs_on_death = self.zone_22_downs_on_death;
        raw.zone_22_fatal = self.zone_22_fatal;
        raw.zone_22_affects_main_health = self.zone_22_affects_main_health;
        raw.zone_22_affected_by_explosions = self.zone_22_affected_by_explosions;
        raw.zone_22_explosive_damage_percentage = self.zone_22_explosive_damage_percentage;
        raw.zone_22_main_health_capped = self.zone_22_main_health_capped;
        raw.zone_23_durable_resistance = self.zone_23_durable_resistance;
        raw.zone_23_armor = self.zone_23_armor;
        raw.zone_23_health = self.zone_23_health;
        raw.zone_23_constitution = self.zone_23_constitution;
        raw.zone_23_downs_on_death = self.zone_23_downs_on_death;
        raw.zone_23_fatal = self.zone_23_fatal;
        raw.zone_23_affects_main_health = self.zone_23_affects_main_health;
        raw.zone_23_affected_by_explosions = self.zone_23_affected_by_explosions;
        raw.zone_23_explosive_damage_percentage = self.zone_23_explosive_damage_percentage;
        raw.zone_23_main_health_capped = self.zone_23_main_health_capped;
        raw.zone_24_durable_resistance = self.zone_24_durable_resistance;
        raw.zone_24_armor = self.zone_24_armor;
        raw.zone_24_health = self.zone_24_health;
        raw.zone_24_constitution = self.zone_24_constitution;
        raw.zone_24_downs_on_death = self.zone_24_downs_on_death;
        raw.zone_24_fatal = self.zone_24_fatal;
        raw.zone_24_affects_main_health = self.zone_24_affects_main_health;
        raw.zone_24_affected_by_explosions = self.zone_24_affected_by_explosions;
        raw.zone_24_explosive_damage_percentage = self.zone_24_explosive_damage_percentage;
        raw.zone_24_main_health_capped = self.zone_24_main_health_capped;
        raw.zone_25_durable_resistance = self.zone_25_durable_resistance;
        raw.zone_25_armor = self.zone_25_armor;
        raw.zone_25_health = self.zone_25_health;
        raw.zone_25_constitution = self.zone_25_constitution;
        raw.zone_25_downs_on_death = self.zone_25_downs_on_death;
        raw.zone_25_fatal = self.zone_25_fatal;
        raw.zone_25_affects_main_health = self.zone_25_affects_main_health;
        raw.zone_25_affected_by_explosions = self.zone_25_affected_by_explosions;
        raw.zone_25_explosive_damage_percentage = self.zone_25_explosive_damage_percentage;
        raw.zone_25_main_health_capped = self.zone_25_main_health_capped;
        raw.zone_26_durable_resistance = self.zone_26_durable_resistance;
        raw.zone_26_armor = self.zone_26_armor;
        raw.zone_26_health = self.zone_26_health;
        raw.zone_26_constitution = self.zone_26_constitution;
        raw.zone_26_downs_on_death = self.zone_26_downs_on_death;
        raw.zone_26_fatal = self.zone_26_fatal;
        raw.zone_26_affects_main_health = self.zone_26_affects_main_health;
        raw.zone_26_affected_by_explosions = self.zone_26_affected_by_explosions;
        raw.zone_26_explosive_damage_percentage = self.zone_26_explosive_damage_percentage;
        raw.zone_26_main_health_capped = self.zone_26_main_health_capped;
        raw.zone_27_durable_resistance = self.zone_27_durable_resistance;
        raw.zone_27_armor = self.zone_27_armor;
        raw.zone_27_health = self.zone_27_health;
        raw.zone_27_constitution = self.zone_27_constitution;
        raw.zone_27_downs_on_death = self.zone_27_downs_on_death;
        raw.zone_27_fatal = self.zone_27_fatal;
        raw.zone_27_affects_main_health = self.zone_27_affects_main_health;
        raw.zone_27_affected_by_explosions = self.zone_27_affected_by_explosions;
        raw.zone_27_explosive_damage_percentage = self.zone_27_explosive_damage_percentage;
        raw.zone_27_main_health_capped = self.zone_27_main_health_capped;
        raw.zone_28_durable_resistance = self.zone_28_durable_resistance;
        raw.zone_28_armor = self.zone_28_armor;
        raw.zone_28_health = self.zone_28_health;
        raw.zone_28_constitution = self.zone_28_constitution;
        raw.zone_28_downs_on_death = self.zone_28_downs_on_death;
        raw.zone_28_fatal = self.zone_28_fatal;
        raw.zone_28_affects_main_health = self.zone_28_affects_main_health;
        raw.zone_28_affected_by_explosions = self.zone_28_affected_by_explosions;
        raw.zone_28_explosive_damage_percentage = self.zone_28_explosive_damage_percentage;
        raw.zone_28_main_health_capped = self.zone_28_main_health_capped;
        raw.zone_29_durable_resistance = self.zone_29_durable_resistance;
        raw.zone_29_armor = self.zone_29_armor;
        raw.zone_29_health = self.zone_29_health;
        raw.zone_29_constitution = self.zone_29_constitution;
        raw.zone_29_downs_on_death = self.zone_29_downs_on_death;
        raw.zone_29_fatal = self.zone_29_fatal;
        raw.zone_29_affects_main_health = self.zone_29_affects_main_health;
        raw.zone_29_affected_by_explosions = self.zone_29_affected_by_explosions;
        raw.zone_29_explosive_damage_percentage = self.zone_29_explosive_damage_percentage;
        raw.zone_29_main_health_capped = self.zone_29_main_health_capped;
        raw.zone_30_durable_resistance = self.zone_30_durable_resistance;
        raw.zone_30_armor = self.zone_30_armor;
        raw.zone_30_health = self.zone_30_health;
        raw.zone_30_constitution = self.zone_30_constitution;
        raw.zone_30_downs_on_death = self.zone_30_downs_on_death;
        raw.zone_30_fatal = self.zone_30_fatal;
        raw.zone_30_affects_main_health = self.zone_30_affects_main_health;
        raw.zone_30_affected_by_explosions = self.zone_30_affected_by_explosions;
        raw.zone_30_explosive_damage_percentage = self.zone_30_explosive_damage_percentage;
        raw.zone_30_main_health_capped = self.zone_30_main_health_capped;
        raw.zone_31_durable_resistance = self.zone_31_durable_resistance;
        raw.zone_31_armor = self.zone_31_armor;
        raw.zone_31_health = self.zone_31_health;
        raw.zone_31_constitution = self.zone_31_constitution;
        raw.zone_31_downs_on_death = self.zone_31_downs_on_death;
        raw.zone_31_fatal = self.zone_31_fatal;
        raw.zone_31_affects_main_health = self.zone_31_affects_main_health;
        raw.zone_31_affected_by_explosions = self.zone_31_affected_by_explosions;
        raw.zone_31_explosive_damage_percentage = self.zone_31_explosive_damage_percentage;
        raw.zone_31_main_health_capped = self.zone_31_main_health_capped;
        raw.zone_32_durable_resistance = self.zone_32_durable_resistance;
        raw.zone_32_armor = self.zone_32_armor;
        raw.zone_32_health = self.zone_32_health;
        raw.zone_32_constitution = self.zone_32_constitution;
        raw.zone_32_downs_on_death = self.zone_32_downs_on_death;
        raw.zone_32_fatal = self.zone_32_fatal;
        raw.zone_32_affects_main_health = self.zone_32_affects_main_health;
        raw.zone_32_affected_by_explosions = self.zone_32_affected_by_explosions;
        raw.zone_32_explosive_damage_percentage = self.zone_32_explosive_damage_percentage;
        raw.zone_32_main_health_capped = self.zone_32_main_health_capped;
        raw.zone_33_durable_resistance = self.zone_33_durable_resistance;
        raw.zone_33_armor = self.zone_33_armor;
        raw.zone_33_health = self.zone_33_health;
        raw.zone_33_constitution = self.zone_33_constitution;
        raw.zone_33_downs_on_death = self.zone_33_downs_on_death;
        raw.zone_33_fatal = self.zone_33_fatal;
        raw.zone_33_affects_main_health = self.zone_33_affects_main_health;
        raw.zone_33_affected_by_explosions = self.zone_33_affected_by_explosions;
        raw.zone_33_explosive_damage_percentage = self.zone_33_explosive_damage_percentage;
        raw.zone_33_main_health_capped = self.zone_33_main_health_capped;
        raw.zone_34_durable_resistance = self.zone_34_durable_resistance;
        raw.zone_34_armor = self.zone_34_armor;
        raw.zone_34_health = self.zone_34_health;
        raw.zone_34_constitution = self.zone_34_constitution;
        raw.zone_34_downs_on_death = self.zone_34_downs_on_death;
        raw.zone_34_fatal = self.zone_34_fatal;
        raw.zone_34_affects_main_health = self.zone_34_affects_main_health;
        raw.zone_34_affected_by_explosions = self.zone_34_affected_by_explosions;
        raw.zone_34_explosive_damage_percentage = self.zone_34_explosive_damage_percentage;
        raw.zone_34_main_health_capped = self.zone_34_main_health_capped;
        raw.zone_35_durable_resistance = self.zone_35_durable_resistance;
        raw.zone_35_armor = self.zone_35_armor;
        raw.zone_35_health = self.zone_35_health;
        raw.zone_35_constitution = self.zone_35_constitution;
        raw.zone_35_downs_on_death = self.zone_35_downs_on_death;
        raw.zone_35_fatal = self.zone_35_fatal;
        raw.zone_35_affects_main_health = self.zone_35_affects_main_health;
        raw.zone_35_explosive_damage_percentage = self.zone_35_explosive_damage_percentage;
        raw.zone_35_main_health_capped = self.zone_35_main_health_capped;
        raw.zone_36_durable_resistance = self.zone_36_durable_resistance;
        raw.zone_36_armor = self.zone_36_armor;
        raw.zone_36_health = self.zone_36_health;
        raw.zone_36_constitution = self.zone_36_constitution;
        raw.zone_36_downs_on_death = self.zone_36_downs_on_death;
        raw.zone_36_fatal = self.zone_36_fatal;
        raw.zone_36_affects_main_health = self.zone_36_affects_main_health;
        raw.zone_36_explosive_damage_percentage = self.zone_36_explosive_damage_percentage;
        raw.zone_36_main_health_capped = self.zone_36_main_health_capped;
        raw.zone_37_durable_resistance = self.zone_37_durable_resistance;
        raw.zone_37_armor = self.zone_37_armor;
        raw.zone_37_health = self.zone_37_health;
        raw.zone_37_constitution = self.zone_37_constitution;
        raw.zone_37_downs_on_death = self.zone_37_downs_on_death;
        raw.zone_37_fatal = self.zone_37_fatal;
        raw.zone_37_affects_main_health = self.zone_37_affects_main_health;
        raw.zone_37_explosive_damage_percentage = self.zone_37_explosive_damage_percentage;
        raw.zone_37_main_health_capped = self.zone_37_main_health_capped;
        raw.element_0_type = self.element_0_type;
        raw.element_0_multiplier = self.element_0_multiplier;
        raw.element_1_type = self.element_1_type;
        raw.element_1_multiplier = self.element_1_multiplier;
        raw.element_2_type = self.element_2_type;
        raw.element_2_multiplier = self.element_2_multiplier;
        raw.element_3_type = self.element_3_type;
        raw.element_3_multiplier = self.element_3_multiplier;
    }
}

/// `JumppackComponentData` (component 264, 280-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Jumppack {
    /// jump.vertical_launch_velocity (unverified) `[respawn?]`
    pub vertical_launch_velocity: f32,
    /// jump.launch_duration (unverified) `[respawn?]`
    pub launch_duration: f32,
    /// jump.launch_forward_ratio (unverified) `[respawn?]`
    pub launch_forward_ratio: f32,
    /// jump.sustain_thrust (unverified) `[respawn?]`
    pub sustain_thrust: f32,
    /// jump.sustain_duration (unverified) `[respawn?]`
    pub sustain_duration: f32,
    /// jump.sustain_forward_ratio (unverified) `[respawn?]`
    pub sustain_forward_ratio: f32,
    /// jump.sustain_start_delay (unverified) `[respawn?]`
    pub sustain_start_delay: f32,
    /// jump.sustain_start_speed (unverified) `[respawn?]`
    pub sustain_start_speed: f32,
    /// jump.sustain_cutoff_speed (unverified) `[respawn?]`
    pub sustain_cutoff_speed: f32,
    /// jump.air_control_acceleration (unverified) `[respawn?]`
    pub air_control_acceleration: f32,
    /// hover.duration (unverified) `[respawn?]`
    pub duration: f32,
    /// hover.vertical_acceleration_low_speed (unverified) `[respawn?]`
    pub vertical_acceleration_low_speed: f32,
    /// hover.vertical_acceleration_high_speed (unverified) `[respawn?]`
    pub vertical_acceleration_high_speed: f32,
    /// jump.air_control_max_speed (unverified) `[respawn?]`
    pub air_control_max_speed: f32,
    /// hover.max_vertical_speed (unverified) `[respawn?]`
    pub max_vertical_speed: f32,
    /// hover.vertical_speed_range_end (unverified) `[respawn?]`
    pub vertical_speed_range_end: f32,
    /// hover.fuel_rate_low_speed (unverified) `[respawn?]`
    pub fuel_rate_low_speed: f32,
    /// hover.fuel_rate_high_speed (unverified) `[respawn?]`
    pub fuel_rate_high_speed: f32,
    /// jump.takeoff_forward_speed (unverified) `[respawn?]`
    pub takeoff_forward_speed: f32,
    /// jump.takeoff_speed (unverified) `[respawn?]`
    pub takeoff_speed: f32,
    /// jump.takeoff_speed_alternate_stance (unverified) `[respawn?]`
    pub takeoff_speed_alternate_stance: f32,
}

unsafe impl Component for Jumppack {
    type Raw = HfJumppack;

    const NAME: &'static str = "JumppackComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            vertical_launch_velocity: raw.vertical_launch_velocity,
            launch_duration: raw.launch_duration,
            launch_forward_ratio: raw.launch_forward_ratio,
            sustain_thrust: raw.sustain_thrust,
            sustain_duration: raw.sustain_duration,
            sustain_forward_ratio: raw.sustain_forward_ratio,
            sustain_start_delay: raw.sustain_start_delay,
            sustain_start_speed: raw.sustain_start_speed,
            sustain_cutoff_speed: raw.sustain_cutoff_speed,
            air_control_acceleration: raw.air_control_acceleration,
            duration: raw.duration,
            vertical_acceleration_low_speed: raw.vertical_acceleration_low_speed,
            vertical_acceleration_high_speed: raw.vertical_acceleration_high_speed,
            air_control_max_speed: raw.air_control_max_speed,
            max_vertical_speed: raw.max_vertical_speed,
            vertical_speed_range_end: raw.vertical_speed_range_end,
            fuel_rate_low_speed: raw.fuel_rate_low_speed,
            fuel_rate_high_speed: raw.fuel_rate_high_speed,
            takeoff_forward_speed: raw.takeoff_forward_speed,
            takeoff_speed: raw.takeoff_speed,
            takeoff_speed_alternate_stance: raw.takeoff_speed_alternate_stance,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.vertical_launch_velocity = self.vertical_launch_velocity;
        raw.launch_duration = self.launch_duration;
        raw.launch_forward_ratio = self.launch_forward_ratio;
        raw.sustain_thrust = self.sustain_thrust;
        raw.sustain_duration = self.sustain_duration;
        raw.sustain_forward_ratio = self.sustain_forward_ratio;
        raw.sustain_start_delay = self.sustain_start_delay;
        raw.sustain_start_speed = self.sustain_start_speed;
        raw.sustain_cutoff_speed = self.sustain_cutoff_speed;
        raw.air_control_acceleration = self.air_control_acceleration;
        raw.duration = self.duration;
        raw.vertical_acceleration_low_speed = self.vertical_acceleration_low_speed;
        raw.vertical_acceleration_high_speed = self.vertical_acceleration_high_speed;
        raw.air_control_max_speed = self.air_control_max_speed;
        raw.max_vertical_speed = self.max_vertical_speed;
        raw.vertical_speed_range_end = self.vertical_speed_range_end;
        raw.fuel_rate_low_speed = self.fuel_rate_low_speed;
        raw.fuel_rate_high_speed = self.fuel_rate_high_speed;
        raw.takeoff_forward_speed = self.takeoff_forward_speed;
        raw.takeoff_speed = self.takeoff_speed;
        raw.takeoff_speed_alternate_stance = self.takeoff_speed_alternate_stance;
    }
}

/// `RechargeComponentData` (component 99, 4-byte records): (from the stats
/// schema).
#[derive(Clone, Copy, Debug)]
pub struct Recharge {
    /// recharge.time (unverified) `[respawn?]`
    pub time: f32,
}

unsafe impl Component for Recharge {
    type Raw = HfRecharge;

    const NAME: &'static str = "RechargeComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self { time: raw.time }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.time = self.time;
    }
}

/// `ShieldComponentData` (component 94, 344-byte records): (from the stats
/// schema).
#[derive(Clone, Copy, Debug)]
pub struct Shield {
    /// shield.radius (unverified) `[respawn?]`
    pub radius: f32,
    /// shield.durability (unverified) `[now?]`
    pub durability: f32,
    /// Armor (unverified) `[respawn?]`
    pub armor: f32,
    /// shield.recharge_delay (unverified) `[now?]`
    pub recharge_delay: f32,
    /// shield.broken_recharge_delay (unverified) `[now?]`
    pub broken_recharge_delay: f32,
    /// shield.recharge_rate (unverified) `[now?]`
    pub recharge_rate: f32,
    /// Stops grenades (unverified) `[now]`
    pub blocks_grenades: u8,
    /// Stops enemies (unverified) `[now?]`
    pub blocks_enemies: u8,
}

unsafe impl Component for Shield {
    type Raw = HfShield;

    const NAME: &'static str = "ShieldComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            radius: raw.radius,
            durability: raw.durability,
            armor: raw.armor,
            recharge_delay: raw.recharge_delay,
            broken_recharge_delay: raw.broken_recharge_delay,
            recharge_rate: raw.recharge_rate,
            blocks_grenades: raw.blocks_grenades,
            blocks_enemies: raw.blocks_enemies,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.radius = self.radius;
        raw.durability = self.durability;
        raw.armor = self.armor;
        raw.recharge_delay = self.recharge_delay;
        raw.broken_recharge_delay = self.broken_recharge_delay;
        raw.recharge_rate = self.recharge_rate;
        raw.blocks_grenades = self.blocks_grenades;
        raw.blocks_enemies = self.blocks_enemies;
    }
}

/// `HellpodPayloadComponentData` (component 164, 12-byte records): (from
/// the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct HellpodPayload {
    /// Deployed lifetime (seconds) (unverified) `[respawn?]`
    pub lifetime: f32,
}

unsafe impl Component for HellpodPayload {
    type Raw = HfHellpodPayload;

    const NAME: &'static str = "HellpodPayloadComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            lifetime: raw.lifetime,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.lifetime = self.lifetime;
    }
}

/// `SensorEyeComponentData` (component 191, 44-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct SensorEye {
    /// Targeting range (meters) (unverified) `[respawn?]`
    pub range: f32,
    /// Side targeting range (meters) (unverified) `[respawn?]`
    pub side_range: f32,
    /// Rear targeting range (meters) (unverified) `[respawn?]`
    pub rear_range: f32,
}

unsafe impl Component for SensorEye {
    type Raw = HfSensorEye;

    const NAME: &'static str = "SensorEyeComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            range: raw.range,
            side_range: raw.side_range,
            rear_range: raw.rear_range,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.range = self.range;
        raw.side_range = self.side_range;
        raw.rear_range = self.rear_range;
    }
}

/// `TurretComponentData` (component 248, 76-byte records): (from the stats
/// schema).
#[derive(Clone, Copy, Debug)]
pub struct Turret {
    /// Vertical turn speed (degrees_per_second) (unverified) `[respawn?]`
    pub pitch_speed: f32,
    /// Horizontal turn speed (degrees_per_second) (unverified) `[respawn?]`
    pub yaw_speed: f32,
    /// Pitch slowdown while turning (exponent) (unverified) `[respawn?]`
    pub pitch_yaw_coupling: f32,
    /// Lowest aim angle (degrees) (unverified) `[respawn?]`
    pub pitch_min: f32,
    /// Highest aim angle (degrees) (unverified) `[respawn?]`
    pub pitch_max: f32,
    /// Left traverse limit (degrees) (unverified) `[respawn?]`
    pub yaw_min: f32,
    /// Right traverse limit (degrees) (unverified) `[respawn?]`
    pub yaw_max: f32,
}

unsafe impl Component for Turret {
    type Raw = HfTurret;

    const NAME: &'static str = "TurretComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            pitch_speed: raw.pitch_speed,
            yaw_speed: raw.yaw_speed,
            pitch_yaw_coupling: raw.pitch_yaw_coupling,
            pitch_min: raw.pitch_min,
            pitch_max: raw.pitch_max,
            yaw_min: raw.yaw_min,
            yaw_max: raw.yaw_max,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.pitch_speed = self.pitch_speed;
        raw.yaw_speed = self.yaw_speed;
        raw.pitch_yaw_coupling = self.pitch_yaw_coupling;
        raw.pitch_min = self.pitch_min;
        raw.pitch_max = self.pitch_max;
        raw.yaw_min = self.yaw_min;
        raw.yaw_max = self.yaw_max;
    }
}

/// `WeaponWindUpComponentData` (component 70, 36-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct WeaponWindUp {
    /// Wind-up time (seconds) (unverified) `[respawn?]`
    pub wind_up_seconds: f32,
    /// Wind-down time (seconds) (unverified) `[respawn?]`
    pub wind_down_seconds: f32,
}

unsafe impl Component for WeaponWindUp {
    type Raw = HfWeaponWindUp;

    const NAME: &'static str = "WeaponWindUpComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            wind_up_seconds: raw.wind_up_seconds,
            wind_down_seconds: raw.wind_down_seconds,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.wind_up_seconds = self.wind_up_seconds;
        raw.wind_down_seconds = self.wind_down_seconds;
    }
}

/// `BeamWeaponComponentData` (component 270, 120-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct BeamWeapon {
    /// Beam fire mode (unverified) `[respawn?]`
    pub fire_mode: u32,
    /// Beam fire rate (rpm) (unverified) `[respawn?]`
    pub fire_rate: i32,
    /// Beams per pulse (unverified) `[respawn?]`
    pub pulse_beams: i32,
    /// Pulse duration (limits the fire rate) (unverified) `[respawn?]`
    pub pulse_seconds: f32,
}

unsafe impl Component for BeamWeapon {
    type Raw = HfBeamWeapon;

    const NAME: &'static str = "BeamWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            fire_mode: raw.fire_mode,
            fire_rate: raw.fire_rate,
            pulse_beams: raw.pulse_beams,
            pulse_seconds: raw.pulse_seconds,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.fire_mode = self.fire_mode;
        raw.fire_rate = self.fire_rate;
        raw.pulse_beams = self.pulse_beams;
        raw.pulse_seconds = self.pulse_seconds;
    }
}

/// `WeaponHeatComponentData` (component 266, 592-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct WeaponHeat {
    /// Heat level 1 threshold (heat_units) (unverified) `[respawn?]`
    pub level_1_threshold: f32,
    /// the projectile a shot at heat level 1 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_1_projectile: u32,
    /// Heat level 1 status on the wielder (unverified) `[respawn?]`
    pub level_1_self_status: u32,
    /// Heat level 2 threshold (heat_units) (unverified) `[respawn?]`
    pub level_2_threshold: f32,
    /// the projectile a shot at heat level 2 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_2_projectile: u32,
    /// Heat level 2 status on the wielder (unverified) `[respawn?]`
    pub level_2_self_status: u32,
    /// Heat level 3 threshold (heat_units) (unverified) `[respawn?]`
    pub level_3_threshold: f32,
    /// the projectile a shot at heat level 3 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_3_projectile: u32,
    /// Heat level 3 status on the wielder (unverified) `[respawn?]`
    pub level_3_self_status: u32,
    /// Fire rate multiplier at maximum heat (multiplier) (unverified)
    /// `[respawn?]`
    pub fire_rate_multiplier_max: f32,
    /// Heat fire rate curve exponent (factor) (unverified) `[respawn?]`
    pub fire_rate_curve_exponent: f32,
    /// Locks at maximum heat (unverified) `[respawn?]`
    pub overheat_lock: u8,
    /// Starting heatsinks (heatsinks) (unverified) `[respawn?]`
    pub starting: u32,
    /// Heatsinks from supply (heatsinks) (unverified) `[respawn?]`
    pub from_supply: u32,
    /// Spare heatsinks (heatsinks) (unverified) `[respawn?]`
    pub spare: u32,
    /// Overheat threshold (heat_units) (unverified) `[respawn?]`
    pub capacity: f32,
    /// Overheat release threshold (heat_units) (unverified) `[respawn?]`
    pub overheat_release_threshold: f32,
    /// Heat per shot (heat_units_per_shot) (unverified) `[respawn?]`
    pub heat_per_shot: f32,
    /// Heat per second (heat_units_per_second) (unverified) `[respawn?]`
    pub heat_per_second: f32,
    /// Cooling rate (heat_units_per_second) (unverified) `[respawn?]`
    pub cool_per_second: f32,
    /// Hot environment cooling multiplier (multiplier) (unverified)
    /// `[respawn?]`
    pub cooling_multiplier_hot: f32,
    /// Cold environment cooling multiplier (multiplier) (unverified)
    /// `[respawn?]`
    pub cooling_multiplier_cold: f32,
    /// Cooling while charging or overheated (heat_units_per_second)
    /// (unverified) `[respawn?]`
    pub cool_per_second_overheated: f32,
    /// Prevent cooling while charging or overheated (unverified) `[respawn?]`
    pub prevent_overheat_cooling: u8,
    /// Wind-up: charge needed to fire (charge) (unverified) `[respawn?]`
    pub firing_charge: f32,
    /// Wind-up: charge gained per second (charge_per_second) (unverified)
    /// `[respawn?]`
    pub charge_gain_per_second: f32,
    /// Wind-up: charge lost per second (charge_per_second) (unverified)
    /// `[respawn?]`
    pub charge_loss_per_second: f32,
    /// Wind-up: charge resets after each shot (unverified) `[respawn?]`
    pub reset_charge_after_shot: u8,
}

unsafe impl Component for WeaponHeat {
    type Raw = HfWeaponHeat;

    const NAME: &'static str = "WeaponHeatComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            level_1_threshold: raw.level_1_threshold,
            level_1_projectile: raw.level_1_projectile,
            level_1_self_status: raw.level_1_self_status,
            level_2_threshold: raw.level_2_threshold,
            level_2_projectile: raw.level_2_projectile,
            level_2_self_status: raw.level_2_self_status,
            level_3_threshold: raw.level_3_threshold,
            level_3_projectile: raw.level_3_projectile,
            level_3_self_status: raw.level_3_self_status,
            fire_rate_multiplier_max: raw.fire_rate_multiplier_max,
            fire_rate_curve_exponent: raw.fire_rate_curve_exponent,
            overheat_lock: raw.overheat_lock,
            starting: raw.starting,
            from_supply: raw.from_supply,
            spare: raw.spare,
            capacity: raw.capacity,
            overheat_release_threshold: raw.overheat_release_threshold,
            heat_per_shot: raw.heat_per_shot,
            heat_per_second: raw.heat_per_second,
            cool_per_second: raw.cool_per_second,
            cooling_multiplier_hot: raw.cooling_multiplier_hot,
            cooling_multiplier_cold: raw.cooling_multiplier_cold,
            cool_per_second_overheated: raw.cool_per_second_overheated,
            prevent_overheat_cooling: raw.prevent_overheat_cooling,
            firing_charge: raw.firing_charge,
            charge_gain_per_second: raw.charge_gain_per_second,
            charge_loss_per_second: raw.charge_loss_per_second,
            reset_charge_after_shot: raw.reset_charge_after_shot,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.level_1_threshold = self.level_1_threshold;
        raw.level_1_projectile = self.level_1_projectile;
        raw.level_1_self_status = self.level_1_self_status;
        raw.level_2_threshold = self.level_2_threshold;
        raw.level_2_projectile = self.level_2_projectile;
        raw.level_2_self_status = self.level_2_self_status;
        raw.level_3_threshold = self.level_3_threshold;
        raw.level_3_projectile = self.level_3_projectile;
        raw.level_3_self_status = self.level_3_self_status;
        raw.fire_rate_multiplier_max = self.fire_rate_multiplier_max;
        raw.fire_rate_curve_exponent = self.fire_rate_curve_exponent;
        raw.overheat_lock = self.overheat_lock;
        raw.starting = self.starting;
        raw.from_supply = self.from_supply;
        raw.spare = self.spare;
        raw.capacity = self.capacity;
        raw.overheat_release_threshold = self.overheat_release_threshold;
        raw.heat_per_shot = self.heat_per_shot;
        raw.heat_per_second = self.heat_per_second;
        raw.cool_per_second = self.cool_per_second;
        raw.cooling_multiplier_hot = self.cooling_multiplier_hot;
        raw.cooling_multiplier_cold = self.cooling_multiplier_cold;
        raw.cool_per_second_overheated = self.cool_per_second_overheated;
        raw.prevent_overheat_cooling = self.prevent_overheat_cooling;
        raw.firing_charge = self.firing_charge;
        raw.charge_gain_per_second = self.charge_gain_per_second;
        raw.charge_loss_per_second = self.charge_loss_per_second;
        raw.reset_charge_after_shot = self.reset_charge_after_shot;
    }
}

/// `EagleComponentData` (component 320, 152-byte records): (from the stats
/// schema).
#[derive(Clone, Copy, Debug)]
pub struct Eagle {
    /// Bomb landing pattern (pattern) (unverified) `[respawn?]`
    pub airstrike_pattern: i32,
    /// Approach angle (degrees) (unverified) `[respawn?]`
    pub attack_angle: f32,
    /// Target search radius (meters) (unverified) `[respawn?]`
    pub target_radius: f32,
    /// Attack duration (seconds) (unverified) `[respawn?]`
    pub fire_duration: f32,
    /// Time between bomb releases (seconds) (unverified) `[respawn?]`
    pub drop_interval: f32,
    /// Strafe sweep length (meters) (unverified) `[respawn?]`
    pub attack_sweep_length: f32,
}

unsafe impl Component for Eagle {
    type Raw = HfEagle;

    const NAME: &'static str = "EagleComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            airstrike_pattern: raw.airstrike_pattern,
            attack_angle: raw.attack_angle,
            target_radius: raw.target_radius,
            fire_duration: raw.fire_duration,
            drop_interval: raw.drop_interval,
            attack_sweep_length: raw.attack_sweep_length,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.airstrike_pattern = self.airstrike_pattern;
        raw.attack_angle = self.attack_angle;
        raw.target_radius = self.target_radius;
        raw.fire_duration = self.fire_duration;
        raw.drop_interval = self.drop_interval;
        raw.attack_sweep_length = self.attack_sweep_length;
    }
}

/// `ThrowerComponentData` (component 258, 752-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Thrower {
    /// Mine salvos (count) (unverified) `[respawn?]`
    pub salvos: u32,
    /// Mines per salvo (count) (unverified) `[respawn?]`
    pub mines_per_salvo: u32,
}

unsafe impl Component for Thrower {
    type Raw = HfThrower;

    const NAME: &'static str = "ThrowerComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            salvos: raw.salvos,
            mines_per_salvo: raw.mines_per_salvo,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.salvos = self.salvos;
        raw.mines_per_salvo = self.mines_per_salvo;
    }
}

/// `BombardmentComponentData` (component 193, 192-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Bombardment {
    /// Shells per salvo (count) (unverified) `[respawn?]`
    pub shells_per_salvo: u32,
    /// Time between shells (seconds) (unverified) `[respawn?]`
    pub shell_interval: f32,
    /// Time between shells (random part) (seconds) (unverified) `[respawn?]`
    pub shell_interval_random: f32,
    /// Random aim step minimum (unverified) `[respawn?]`
    pub aim_step_min: f32,
    /// Random aim step maximum (unverified) `[respawn?]`
    pub aim_step_max: f32,
    /// Salvos (count) (unverified) `[respawn?]`
    pub salvos: u32,
    /// Time between salvos (seconds) (unverified) `[respawn?]`
    pub salvo_interval: f32,
    /// Time between salvos (random part) (seconds) (unverified) `[respawn?]`
    pub salvo_interval_random: f32,
    /// Shell scatter (record_units) (unverified) `[respawn?]`
    pub scatter: f32,
    /// Salvo-centre scatter (record_units) (unverified) `[respawn?]`
    pub salvo_scatter: f32,
    /// projectile types of its shells, fired in turn; keep them packed (the
    /// game counts the non-zero ones when the barrage starts) `[respawn?]`
    pub shells: [u32; 8],
    /// Walking speed (0 disables) (unverified) `[respawn?]`
    pub walking_speed: f32,
}

unsafe impl Component for Bombardment {
    type Raw = HfBombardment;

    const NAME: &'static str = "BombardmentComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            shells_per_salvo: raw.shells_per_salvo,
            shell_interval: raw.shell_interval,
            shell_interval_random: raw.shell_interval_random,
            aim_step_min: raw.aim_step_min,
            aim_step_max: raw.aim_step_max,
            salvos: raw.salvos,
            salvo_interval: raw.salvo_interval,
            salvo_interval_random: raw.salvo_interval_random,
            scatter: raw.scatter,
            salvo_scatter: raw.salvo_scatter,
            shells: raw.shells,
            walking_speed: raw.walking_speed,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.shells_per_salvo = self.shells_per_salvo;
        raw.shell_interval = self.shell_interval;
        raw.shell_interval_random = self.shell_interval_random;
        raw.aim_step_min = self.aim_step_min;
        raw.aim_step_max = self.aim_step_max;
        raw.salvos = self.salvos;
        raw.salvo_interval = self.salvo_interval;
        raw.salvo_interval_random = self.salvo_interval_random;
        raw.scatter = self.scatter;
        raw.salvo_scatter = self.salvo_scatter;
        raw.shells = self.shells;
        raw.walking_speed = self.walking_speed;
    }
}

/// `ExplosiveComponentData` (component 255, 360-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Explosive {
    /// Arming delay (seconds) (unverified) `[respawn?]`
    pub arming_delay: f32,
    /// Fuse (explosion delay) (seconds) (unverified) `[respawn?]`
    pub explosion_delay: f32,
    /// Explosion payload (unverified) `[respawn?]`
    pub explosion: u32,
    /// the explosion where it hits something (0: none; the Solo Silo missile
    /// 420) (unverified) `[respawn?]`
    pub impact_explosion: u32,
    /// the ability it runs once it is set off (the Solo Silo missile: 2088,
    /// its launch) `[respawn?]`
    pub armed_ability: u32,
}

unsafe impl Component for Explosive {
    type Raw = HfExplosive;

    const NAME: &'static str = "ExplosiveComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            arming_delay: raw.arming_delay,
            explosion_delay: raw.explosion_delay,
            explosion: raw.explosion,
            impact_explosion: raw.impact_explosion,
            armed_ability: raw.armed_ability,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.arming_delay = self.arming_delay;
        raw.explosion_delay = self.explosion_delay;
        raw.explosion = self.explosion;
        raw.impact_explosion = self.impact_explosion;
        raw.armed_ability = self.armed_ability;
    }
}

/// `ThrowableComponentData` (component 259, 360-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Throwable {
    /// Launch curve minimum distance (meters) (unverified) `[respawn?]`
    pub launch_distance_min: f32,
    /// Launch curve maximum distance (meters) (unverified) `[respawn?]`
    pub launch_distance_max: f32,
    /// Spin min X (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_min_x: f32,
    /// Spin min Y (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_min_y: f32,
    /// Spin min Z (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_min_z: f32,
    /// Spin max X (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_max_x: f32,
    /// Spin max Y (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_max_y: f32,
    /// Spin max Z (native_angular_velocity) (unverified) `[respawn?]`
    pub spin_max_z: f32,
    /// Forward movement throw-strength bonus (strength) (unverified)
    /// `[respawn?]`
    pub forward_strength_bonus: f32,
    /// Backward movement throw-strength penalty (strength) (unverified)
    /// `[respawn?]`
    pub backward_strength_penalty: f32,
    /// Starting count (throwables) (unverified) `[respawn?]`
    pub starting_count: u32,
    /// Maximum carried (throwables) (unverified) `[respawn?]`
    pub max_count: u32,
    /// Count from supply (throwables) (unverified) `[respawn?]`
    pub count_from_supply: u32,
    /// Launch speed override (0 uses curve) (meters_per_second) (unverified)
    /// `[respawn?]`
    pub launch_speed_override: f32,
}

unsafe impl Component for Throwable {
    type Raw = HfThrowable;

    const NAME: &'static str = "ThrowableComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            launch_distance_min: raw.launch_distance_min,
            launch_distance_max: raw.launch_distance_max,
            spin_min_x: raw.spin_min_x,
            spin_min_y: raw.spin_min_y,
            spin_min_z: raw.spin_min_z,
            spin_max_x: raw.spin_max_x,
            spin_max_y: raw.spin_max_y,
            spin_max_z: raw.spin_max_z,
            forward_strength_bonus: raw.forward_strength_bonus,
            backward_strength_penalty: raw.backward_strength_penalty,
            starting_count: raw.starting_count,
            max_count: raw.max_count,
            count_from_supply: raw.count_from_supply,
            launch_speed_override: raw.launch_speed_override,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.launch_distance_min = self.launch_distance_min;
        raw.launch_distance_max = self.launch_distance_max;
        raw.spin_min_x = self.spin_min_x;
        raw.spin_min_y = self.spin_min_y;
        raw.spin_min_z = self.spin_min_z;
        raw.spin_max_x = self.spin_max_x;
        raw.spin_max_y = self.spin_max_y;
        raw.spin_max_z = self.spin_max_z;
        raw.forward_strength_bonus = self.forward_strength_bonus;
        raw.backward_strength_penalty = self.backward_strength_penalty;
        raw.starting_count = self.starting_count;
        raw.max_count = self.max_count;
        raw.count_from_supply = self.count_from_supply;
        raw.launch_speed_override = self.launch_speed_override;
    }
}

/// `VehicleMotionComponentData` (component 225, 456-byte records): (from
/// the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct VehicleMotion {
    /// vehicle.steering_response_speed (unverified) `[respawn?]`
    pub steering_response_speed: f32,
}

unsafe impl Component for VehicleMotion {
    type Raw = HfVehicleMotion;

    const NAME: &'static str = "VehicleMotionComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            steering_response_speed: raw.steering_response_speed,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.steering_response_speed = self.steering_response_speed;
    }
}

/// `WeaponChargeComponentData` (component 204, 216-byte records): (from
/// the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct WeaponCharge {
    /// Minimum charge time (seconds) (unverified) `[respawn?]`
    pub level_1: f32,
    /// the projectile a release at charge level 1 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_1_projectile: u32,
    /// Full charge time (seconds) (unverified) `[respawn?]`
    pub level_2: f32,
    /// the projectile a release at charge level 2 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_2_projectile: u32,
    /// Overcharge time (seconds) (unverified) `[respawn?]`
    pub level_3: f32,
    /// the projectile a release at charge level 3 fires (passed to the fire
    /// function as its explicit type) (unverified) `[respawn?]`
    pub level_3_projectile: u32,
    /// Projectile speed multiplier at minimum charge (deprecated id)
    /// (multiplier) (unverified) `[respawn?]`
    pub minimum_seconds: f32,
    /// Projectile speed multiplier at full overcharge (deprecated id)
    /// (multiplier) (unverified) `[respawn?]`
    pub maximum_seconds: f32,
    /// Damage multiplier at minimum charge (multiplier) (unverified)
    /// `[respawn?]`
    pub damage_multiplier_min: f32,
    /// Damage multiplier at full overcharge (multiplier) (unverified)
    /// `[respawn?]`
    pub damage_multiplier_overcharge: f32,
    /// Armor-penetration multiplier at minimum charge (multiplier)
    /// (unverified) `[respawn?]`
    pub penetration_multiplier_min: f32,
    /// Armor-penetration multiplier at full overcharge (multiplier)
    /// (unverified) `[respawn?]`
    pub penetration_multiplier_overcharge: f32,
    /// Arc distance multiplier at minimum charge (multiplier) (unverified)
    /// `[respawn?]`
    pub arc_distance_multiplier_min: f32,
    /// Arc distance multiplier at full overcharge (multiplier) (unverified)
    /// `[respawn?]`
    pub arc_distance_multiplier_overcharge: f32,
    /// Fire automatically at full charge (unverified) `[respawn?]`
    pub auto_fire_at_full: u8,
    /// Explode when the overcharge time is reached (unverified) `[respawn?]`
    pub explode_at_overcharge: u8,
    /// Shots per charge (shots) (unverified) `[respawn?]`
    pub burst_shots: u32,
    /// Delay between shots of one charge (seconds) (unverified) `[respawn?]`
    pub burst_interval_seconds: f32,
    /// Overcharge explosion (unverified) `[respawn?]`
    pub overcharge_explosion: u32,
    /// Overcharge hold limit (seconds) (unverified) `[respawn?]`
    pub overcharge_limit_seconds: f32,
}

unsafe impl Component for WeaponCharge {
    type Raw = HfWeaponCharge;

    const NAME: &'static str = "WeaponChargeComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            level_1: raw.level_1,
            level_1_projectile: raw.level_1_projectile,
            level_2: raw.level_2,
            level_2_projectile: raw.level_2_projectile,
            level_3: raw.level_3,
            level_3_projectile: raw.level_3_projectile,
            minimum_seconds: raw.minimum_seconds,
            maximum_seconds: raw.maximum_seconds,
            damage_multiplier_min: raw.damage_multiplier_min,
            damage_multiplier_overcharge: raw.damage_multiplier_overcharge,
            penetration_multiplier_min: raw.penetration_multiplier_min,
            penetration_multiplier_overcharge: raw.penetration_multiplier_overcharge,
            arc_distance_multiplier_min: raw.arc_distance_multiplier_min,
            arc_distance_multiplier_overcharge: raw.arc_distance_multiplier_overcharge,
            auto_fire_at_full: raw.auto_fire_at_full,
            explode_at_overcharge: raw.explode_at_overcharge,
            burst_shots: raw.burst_shots,
            burst_interval_seconds: raw.burst_interval_seconds,
            overcharge_explosion: raw.overcharge_explosion,
            overcharge_limit_seconds: raw.overcharge_limit_seconds,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.level_1 = self.level_1;
        raw.level_1_projectile = self.level_1_projectile;
        raw.level_2 = self.level_2;
        raw.level_2_projectile = self.level_2_projectile;
        raw.level_3 = self.level_3;
        raw.level_3_projectile = self.level_3_projectile;
        raw.minimum_seconds = self.minimum_seconds;
        raw.maximum_seconds = self.maximum_seconds;
        raw.damage_multiplier_min = self.damage_multiplier_min;
        raw.damage_multiplier_overcharge = self.damage_multiplier_overcharge;
        raw.penetration_multiplier_min = self.penetration_multiplier_min;
        raw.penetration_multiplier_overcharge = self.penetration_multiplier_overcharge;
        raw.arc_distance_multiplier_min = self.arc_distance_multiplier_min;
        raw.arc_distance_multiplier_overcharge = self.arc_distance_multiplier_overcharge;
        raw.auto_fire_at_full = self.auto_fire_at_full;
        raw.explode_at_overcharge = self.explode_at_overcharge;
        raw.burst_shots = self.burst_shots;
        raw.burst_interval_seconds = self.burst_interval_seconds;
        raw.overcharge_explosion = self.overcharge_explosion;
        raw.overcharge_limit_seconds = self.overcharge_limit_seconds;
    }
}

/// `WeaponReloadComponentData` (component 113, 80-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct WeaponReload {
    /// 1: a jam is cleared by hand (unverified) `[respawn?]`
    pub manual_clearing: u8,
    /// 1: may move while reloading `[respawn?]`
    pub allow_move: u8,
    /// the reload ability, which times the reload (2785 Adjudicator, 2739
    /// Liberator) `[respawn?]`
    pub ability: u32,
    /// reload animation 0's kind: 1 normal, 3 fast `[respawn?]`
    pub event_type_0: u32,
    /// reload animation 0: the weapon's own state machine event (reload)
    /// `[respawn?]`
    pub weapon_event_0: u32,
    /// reload animation 0: the Helldiver's animation event
    /// (reload_battlerifle) `[respawn?]`
    pub wielder_event_0: u32,
    /// reload animation 1's kind: 1 normal, 3 fast `[respawn?]`
    pub event_type_1: u32,
    /// reload animation 1: the weapon's own state machine event (reload)
    /// `[respawn?]`
    pub weapon_event_1: u32,
    /// reload animation 1: the Helldiver's animation event
    /// (reload_battlerifle) `[respawn?]`
    pub wielder_event_1: u32,
    /// reload animation 2's kind: 1 normal, 3 fast (unverified) `[respawn?]`
    pub event_type_2: u32,
    /// reload animation 2: the weapon's own state machine event (reload)
    /// (unverified) `[respawn?]`
    pub weapon_event_2: u32,
    /// reload animation 2: the Helldiver's animation event
    /// (reload_battlerifle) (unverified) `[respawn?]`
    pub wielder_event_2: u32,
    /// reload animation 3's kind: 1 normal, 3 fast (unverified) `[respawn?]`
    pub event_type_3: u32,
    /// reload animation 3: the weapon's own state machine event (reload)
    /// (unverified) `[respawn?]`
    pub weapon_event_3: u32,
    /// reload animation 3: the Helldiver's animation event
    /// (reload_battlerifle) (unverified) `[respawn?]`
    pub wielder_event_3: u32,
    /// Reload duration override (0 = native) (seconds) (unverified)
    /// `[respawn?]`
    pub duration: f32,
    /// 1: reloads from a shared ammunition deposit (unverified) `[respawn?]`
    pub has_shared_deposit: u8,
    /// voice line event of a reload `[respawn?]`
    pub vo_normal: u32,
    /// voice line event of the last magazine `[respawn?]`
    pub vo_last_magazine: u32,
    /// voice line event with no magazines left `[respawn?]`
    pub vo_no_magazines: u32,
    /// voice line event with no magazines and no backpack (unverified)
    /// `[respawn?]`
    pub vo_no_magazines_no_backpack: u32,
}

unsafe impl Component for WeaponReload {
    type Raw = HfWeaponReload;

    const NAME: &'static str = "WeaponReloadComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            manual_clearing: raw.manual_clearing,
            allow_move: raw.allow_move,
            ability: raw.ability,
            event_type_0: raw.event_type_0,
            weapon_event_0: raw.weapon_event_0,
            wielder_event_0: raw.wielder_event_0,
            event_type_1: raw.event_type_1,
            weapon_event_1: raw.weapon_event_1,
            wielder_event_1: raw.wielder_event_1,
            event_type_2: raw.event_type_2,
            weapon_event_2: raw.weapon_event_2,
            wielder_event_2: raw.wielder_event_2,
            event_type_3: raw.event_type_3,
            weapon_event_3: raw.weapon_event_3,
            wielder_event_3: raw.wielder_event_3,
            duration: raw.duration,
            has_shared_deposit: raw.has_shared_deposit,
            vo_normal: raw.vo_normal,
            vo_last_magazine: raw.vo_last_magazine,
            vo_no_magazines: raw.vo_no_magazines,
            vo_no_magazines_no_backpack: raw.vo_no_magazines_no_backpack,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.manual_clearing = self.manual_clearing;
        raw.allow_move = self.allow_move;
        raw.ability = self.ability;
        raw.event_type_0 = self.event_type_0;
        raw.weapon_event_0 = self.weapon_event_0;
        raw.wielder_event_0 = self.wielder_event_0;
        raw.event_type_1 = self.event_type_1;
        raw.weapon_event_1 = self.weapon_event_1;
        raw.wielder_event_1 = self.wielder_event_1;
        raw.event_type_2 = self.event_type_2;
        raw.weapon_event_2 = self.weapon_event_2;
        raw.wielder_event_2 = self.wielder_event_2;
        raw.event_type_3 = self.event_type_3;
        raw.weapon_event_3 = self.weapon_event_3;
        raw.wielder_event_3 = self.wielder_event_3;
        raw.duration = self.duration;
        raw.has_shared_deposit = self.has_shared_deposit;
        raw.vo_normal = self.vo_normal;
        raw.vo_last_magazine = self.vo_last_magazine;
        raw.vo_no_magazines = self.vo_no_magazines;
        raw.vo_no_magazines_no_backpack = self.vo_no_magazines_no_backpack;
    }
}

/// `WeaponRoundsComponentData` (component 117, 136-byte records): (from
/// the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct WeaponRounds {
    /// the projectile type its primary rounds fire `[respawn?]`
    pub primary_projectile: u32,
    /// the projectile type its alternate rounds fire (unverified) `[respawn?]`
    pub alternate_projectile: u32,
    /// Feed 1 capacity (rounds) (unverified) `[respawn?]`
    pub feed_capacity_1: f32,
    /// Feed 2 capacity (rounds) (unverified) `[respawn?]`
    pub feed_capacity_2: f32,
    /// Spare rounds (rounds) (unverified) `[respawn?]`
    pub spare_rounds: u32,
    /// Rounds from supply (rounds) (unverified) `[respawn?]`
    pub rounds_from_supply: u32,
    /// Starting rounds (rounds) (unverified) `[respawn?]`
    pub starting_rounds: u32,
    /// Rounds each reload step loads into the feed and takes from the spare
    /// rounds (1: one by one; the AC-8 Autocannon's clip 5) `[respawn?]`
    pub rounds_per_reload: u32,
}

unsafe impl Component for WeaponRounds {
    type Raw = HfWeaponRounds;

    const NAME: &'static str = "WeaponRoundsComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            primary_projectile: raw.primary_projectile,
            alternate_projectile: raw.alternate_projectile,
            feed_capacity_1: raw.feed_capacity_1,
            feed_capacity_2: raw.feed_capacity_2,
            spare_rounds: raw.spare_rounds,
            rounds_from_supply: raw.rounds_from_supply,
            starting_rounds: raw.starting_rounds,
            rounds_per_reload: raw.rounds_per_reload,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.primary_projectile = self.primary_projectile;
        raw.alternate_projectile = self.alternate_projectile;
        raw.feed_capacity_1 = self.feed_capacity_1;
        raw.feed_capacity_2 = self.feed_capacity_2;
        raw.spare_rounds = self.spare_rounds;
        raw.rounds_from_supply = self.rounds_from_supply;
        raw.starting_rounds = self.starting_rounds;
        raw.rounds_per_reload = self.rounds_per_reload;
    }
}

/// `ArcWeaponComponentData` (component 265, 80-byte records): (from the
/// stats schema).
#[derive(Clone, Copy, Debug)]
pub struct ArcWeapon {
    /// Fire rate (rpm) (unverified) `[respawn?]`
    pub fire_rate: f32,
}

unsafe impl Component for ArcWeapon {
    type Raw = HfArcWeapon;

    const NAME: &'static str = "ArcWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            fire_rate: raw.fire_rate,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.fire_rate = self.fire_rate;
    }
}

/// `SprayWeaponComponentData` (component 315, 224-byte records): a spray
/// weapon (flamethrowers, the Sterilizer, enemy sprays): the damage its
/// spray deals and the projectiles an enemy spray throws, all in the
/// weapon's own record (no shared settings row).
#[derive(Clone, Copy, Debug)]
pub struct SprayWeapon {
    /// Radius of the capsule joining consecutive spray projectiles (metres; 0:
    /// none, as on every player flamer) (unverified) `[respawn?]`
    pub link_radius: f32,
    /// the projectile type an enemy spray throws (0 on every player flamer:
    /// the spray is its particle effect) `[respawn?]`
    pub projectile: u32,
    /// the damage id its spray deals (DamageInfo; 0 on enemy sprays, whose
    /// projectile deals it) `[respawn?]`
    pub damage: u32,
}

unsafe impl Component for SprayWeapon {
    type Raw = HfSprayWeapon;

    const NAME: &'static str = "SprayWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            link_radius: raw.link_radius,
            projectile: raw.projectile,
            damage: raw.damage,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.link_radius = self.link_radius;
        raw.projectile = self.projectile;
        raw.damage = self.damage;
    }
}

/// `HiveMindComponentData` (component 212, 1084-byte records): a mission's
/// enemy director: the mission's authored launch timer (HD2Runtime's
/// domains/missions.lua).
#[derive(Clone, Copy, Debug)]
pub struct HiveMind {
    /// Mission timer in seconds (60 to 2500; the game cuts longer countdowns
    /// to 2500). Set it aboard the ship before launch (unverified)
    /// `[respawn?]`
    pub mission_duration: f32,
    /// Patrol clock rate players 1 (unverified) `[respawn?]`
    pub patrol_clock_rate_players_1: f32,
    /// Patrol clock rate players 2 (unverified) `[respawn?]`
    pub patrol_clock_rate_players_2: f32,
    /// Patrol clock rate players 3 (unverified) `[respawn?]`
    pub patrol_clock_rate_players_3: f32,
    /// Patrol clock rate players 4 (unverified) `[respawn?]`
    pub patrol_clock_rate_players_4: f32,
    /// Queue limit progress 1 (unverified) `[respawn?]`
    pub queue_limit_progress_1: f32,
    /// Queue limit progress 2 (unverified) `[respawn?]`
    pub queue_limit_progress_2: f32,
    /// Queue limit progress 3 (unverified) `[respawn?]`
    pub queue_limit_progress_3: f32,
    /// Queue limit progress 4 (unverified) `[respawn?]`
    pub queue_limit_progress_4: f32,
    /// Queue limit progress 5 (unverified) `[respawn?]`
    pub queue_limit_progress_5: f32,
    /// Queue limit players 1 (unverified) `[respawn?]`
    pub queue_limit_players_1: f32,
    /// Queue limit players 2 (unverified) `[respawn?]`
    pub queue_limit_players_2: f32,
    /// Queue limit players 3 (unverified) `[respawn?]`
    pub queue_limit_players_3: f32,
    /// Queue limit players 4 (unverified) `[respawn?]`
    pub queue_limit_players_4: f32,
    /// Queue limit conditional state (unverified) `[respawn?]`
    pub queue_limit_conditional_state: f32,
    /// Queue limit secondary progress 1 (unverified) `[respawn?]`
    pub queue_limit_secondary_progress_1: f32,
    /// Queue limit secondary progress 2 (unverified) `[respawn?]`
    pub queue_limit_secondary_progress_2: f32,
    /// Queue limit secondary progress 3 (unverified) `[respawn?]`
    pub queue_limit_secondary_progress_3: f32,
    /// Queue limit secondary progress 4 (unverified) `[respawn?]`
    pub queue_limit_secondary_progress_4: f32,
    /// Queue limit secondary progress 5 (unverified) `[respawn?]`
    pub queue_limit_secondary_progress_5: f32,
    /// Refill clock rate progress 1 (unverified) `[respawn?]`
    pub refill_clock_rate_progress_1: f32,
    /// Refill clock rate progress 2 (unverified) `[respawn?]`
    pub refill_clock_rate_progress_2: f32,
    /// Refill clock rate progress 3 (unverified) `[respawn?]`
    pub refill_clock_rate_progress_3: f32,
    /// Refill clock rate progress 4 (unverified) `[respawn?]`
    pub refill_clock_rate_progress_4: f32,
    /// Refill clock rate progress 5 (unverified) `[respawn?]`
    pub refill_clock_rate_progress_5: f32,
    /// Refill clock rate players 1 (unverified) `[respawn?]`
    pub refill_clock_rate_players_1: f32,
    /// Refill clock rate players 2 (unverified) `[respawn?]`
    pub refill_clock_rate_players_2: f32,
    /// Refill clock rate players 3 (unverified) `[respawn?]`
    pub refill_clock_rate_players_3: f32,
    /// Refill clock rate players 4 (unverified) `[respawn?]`
    pub refill_clock_rate_players_4: f32,
    /// Refill clock rate conditional state (unverified) `[respawn?]`
    pub refill_clock_rate_conditional_state: f32,
    /// Refill clock rate secondary progress 1 (unverified) `[respawn?]`
    pub refill_clock_rate_secondary_progress_1: f32,
    /// Refill clock rate secondary progress 2 (unverified) `[respawn?]`
    pub refill_clock_rate_secondary_progress_2: f32,
    /// Refill clock rate secondary progress 3 (unverified) `[respawn?]`
    pub refill_clock_rate_secondary_progress_3: f32,
    /// Refill clock rate secondary progress 4 (unverified) `[respawn?]`
    pub refill_clock_rate_secondary_progress_4: f32,
    /// Refill clock rate secondary progress 5 (unverified) `[respawn?]`
    pub refill_clock_rate_secondary_progress_5: f32,
    /// Batch size progress 1 (unverified) `[respawn?]`
    pub batch_size_progress_1: f32,
    /// Batch size progress 2 (unverified) `[respawn?]`
    pub batch_size_progress_2: f32,
    /// Batch size progress 3 (unverified) `[respawn?]`
    pub batch_size_progress_3: f32,
    /// Batch size progress 4 (unverified) `[respawn?]`
    pub batch_size_progress_4: f32,
    /// Batch size progress 5 (unverified) `[respawn?]`
    pub batch_size_progress_5: f32,
    /// Batch size players 1 (unverified) `[respawn?]`
    pub batch_size_players_1: f32,
    /// Batch size players 2 (unverified) `[respawn?]`
    pub batch_size_players_2: f32,
    /// Batch size players 3 (unverified) `[respawn?]`
    pub batch_size_players_3: f32,
    /// Batch size players 4 (unverified) `[respawn?]`
    pub batch_size_players_4: f32,
    /// Batch size conditional state (unverified) `[respawn?]`
    pub batch_size_conditional_state: f32,
    /// Batch size secondary progress 1 (unverified) `[respawn?]`
    pub batch_size_secondary_progress_1: f32,
    /// Batch size secondary progress 2 (unverified) `[respawn?]`
    pub batch_size_secondary_progress_2: f32,
    /// Batch size secondary progress 3 (unverified) `[respawn?]`
    pub batch_size_secondary_progress_3: f32,
    /// Batch size secondary progress 4 (unverified) `[respawn?]`
    pub batch_size_secondary_progress_4: f32,
    /// Batch size secondary progress 5 (unverified) `[respawn?]`
    pub batch_size_secondary_progress_5: f32,
    /// Minimum batch size progress 1 (unverified) `[respawn?]`
    pub minimum_batch_size_progress_1: f32,
    /// Minimum batch size progress 2 (unverified) `[respawn?]`
    pub minimum_batch_size_progress_2: f32,
    /// Minimum batch size progress 3 (unverified) `[respawn?]`
    pub minimum_batch_size_progress_3: f32,
    /// Minimum batch size progress 4 (unverified) `[respawn?]`
    pub minimum_batch_size_progress_4: f32,
    /// Minimum batch size progress 5 (unverified) `[respawn?]`
    pub minimum_batch_size_progress_5: f32,
    /// Minimum batch size players 1 (unverified) `[respawn?]`
    pub minimum_batch_size_players_1: f32,
    /// Minimum batch size players 2 (unverified) `[respawn?]`
    pub minimum_batch_size_players_2: f32,
    /// Minimum batch size players 3 (unverified) `[respawn?]`
    pub minimum_batch_size_players_3: f32,
    /// Minimum batch size players 4 (unverified) `[respawn?]`
    pub minimum_batch_size_players_4: f32,
    /// Minimum batch size conditional state (unverified) `[respawn?]`
    pub minimum_batch_size_conditional_state: f32,
    /// Minimum batch size secondary progress 1 (unverified) `[respawn?]`
    pub minimum_batch_size_secondary_progress_1: f32,
    /// Minimum batch size secondary progress 2 (unverified) `[respawn?]`
    pub minimum_batch_size_secondary_progress_2: f32,
    /// Minimum batch size secondary progress 3 (unverified) `[respawn?]`
    pub minimum_batch_size_secondary_progress_3: f32,
    /// Minimum batch size secondary progress 4 (unverified) `[respawn?]`
    pub minimum_batch_size_secondary_progress_4: f32,
    /// Minimum batch size secondary progress 5 (unverified) `[respawn?]`
    pub minimum_batch_size_secondary_progress_5: f32,
    /// Release clock rate progress 1 (unverified) `[respawn?]`
    pub release_clock_rate_progress_1: f32,
    /// Release clock rate progress 2 (unverified) `[respawn?]`
    pub release_clock_rate_progress_2: f32,
    /// Release clock rate progress 3 (unverified) `[respawn?]`
    pub release_clock_rate_progress_3: f32,
    /// Release clock rate progress 4 (unverified) `[respawn?]`
    pub release_clock_rate_progress_4: f32,
    /// Release clock rate progress 5 (unverified) `[respawn?]`
    pub release_clock_rate_progress_5: f32,
    /// Release clock rate players 1 (unverified) `[respawn?]`
    pub release_clock_rate_players_1: f32,
    /// Release clock rate players 2 (unverified) `[respawn?]`
    pub release_clock_rate_players_2: f32,
    /// Release clock rate players 3 (unverified) `[respawn?]`
    pub release_clock_rate_players_3: f32,
    /// Release clock rate players 4 (unverified) `[respawn?]`
    pub release_clock_rate_players_4: f32,
    /// Release clock rate conditional state (unverified) `[respawn?]`
    pub release_clock_rate_conditional_state: f32,
    /// Release clock rate secondary progress 1 (unverified) `[respawn?]`
    pub release_clock_rate_secondary_progress_1: f32,
    /// Release clock rate secondary progress 2 (unverified) `[respawn?]`
    pub release_clock_rate_secondary_progress_2: f32,
    /// Release clock rate secondary progress 3 (unverified) `[respawn?]`
    pub release_clock_rate_secondary_progress_3: f32,
    /// Release clock rate secondary progress 4 (unverified) `[respawn?]`
    pub release_clock_rate_secondary_progress_4: f32,
    /// Release clock rate secondary progress 5 (unverified) `[respawn?]`
    pub release_clock_rate_secondary_progress_5: f32,
    /// Shared cooldown duration progress 1 (unverified) `[respawn?]`
    pub shared_cooldown_duration_progress_1: f32,
    /// Shared cooldown duration progress 2 (unverified) `[respawn?]`
    pub shared_cooldown_duration_progress_2: f32,
    /// Shared cooldown duration progress 3 (unverified) `[respawn?]`
    pub shared_cooldown_duration_progress_3: f32,
    /// Shared cooldown duration progress 4 (unverified) `[respawn?]`
    pub shared_cooldown_duration_progress_4: f32,
    /// Shared cooldown duration progress 5 (unverified) `[respawn?]`
    pub shared_cooldown_duration_progress_5: f32,
    /// Shared cooldown duration players 1 (unverified) `[respawn?]`
    pub shared_cooldown_duration_players_1: f32,
    /// Shared cooldown duration players 2 (unverified) `[respawn?]`
    pub shared_cooldown_duration_players_2: f32,
    /// Shared cooldown duration players 3 (unverified) `[respawn?]`
    pub shared_cooldown_duration_players_3: f32,
    /// Shared cooldown duration players 4 (unverified) `[respawn?]`
    pub shared_cooldown_duration_players_4: f32,
    /// Shared cooldown duration conditional state (unverified) `[respawn?]`
    pub shared_cooldown_duration_conditional_state: f32,
    /// Shared cooldown duration secondary progress 1 (unverified) `[respawn?]`
    pub shared_cooldown_duration_secondary_progress_1: f32,
    /// Shared cooldown duration secondary progress 2 (unverified) `[respawn?]`
    pub shared_cooldown_duration_secondary_progress_2: f32,
    /// Shared cooldown duration secondary progress 3 (unverified) `[respawn?]`
    pub shared_cooldown_duration_secondary_progress_3: f32,
    /// Shared cooldown duration secondary progress 4 (unverified) `[respawn?]`
    pub shared_cooldown_duration_secondary_progress_4: f32,
    /// Shared cooldown duration secondary progress 5 (unverified) `[respawn?]`
    pub shared_cooldown_duration_secondary_progress_5: f32,
}

unsafe impl Component for HiveMind {
    type Raw = HfHiveMind;

    const NAME: &'static str = "HiveMindComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            mission_duration: raw.mission_duration,
            patrol_clock_rate_players_1: raw.patrol_clock_rate_players_1,
            patrol_clock_rate_players_2: raw.patrol_clock_rate_players_2,
            patrol_clock_rate_players_3: raw.patrol_clock_rate_players_3,
            patrol_clock_rate_players_4: raw.patrol_clock_rate_players_4,
            queue_limit_progress_1: raw.queue_limit_progress_1,
            queue_limit_progress_2: raw.queue_limit_progress_2,
            queue_limit_progress_3: raw.queue_limit_progress_3,
            queue_limit_progress_4: raw.queue_limit_progress_4,
            queue_limit_progress_5: raw.queue_limit_progress_5,
            queue_limit_players_1: raw.queue_limit_players_1,
            queue_limit_players_2: raw.queue_limit_players_2,
            queue_limit_players_3: raw.queue_limit_players_3,
            queue_limit_players_4: raw.queue_limit_players_4,
            queue_limit_conditional_state: raw.queue_limit_conditional_state,
            queue_limit_secondary_progress_1: raw.queue_limit_secondary_progress_1,
            queue_limit_secondary_progress_2: raw.queue_limit_secondary_progress_2,
            queue_limit_secondary_progress_3: raw.queue_limit_secondary_progress_3,
            queue_limit_secondary_progress_4: raw.queue_limit_secondary_progress_4,
            queue_limit_secondary_progress_5: raw.queue_limit_secondary_progress_5,
            refill_clock_rate_progress_1: raw.refill_clock_rate_progress_1,
            refill_clock_rate_progress_2: raw.refill_clock_rate_progress_2,
            refill_clock_rate_progress_3: raw.refill_clock_rate_progress_3,
            refill_clock_rate_progress_4: raw.refill_clock_rate_progress_4,
            refill_clock_rate_progress_5: raw.refill_clock_rate_progress_5,
            refill_clock_rate_players_1: raw.refill_clock_rate_players_1,
            refill_clock_rate_players_2: raw.refill_clock_rate_players_2,
            refill_clock_rate_players_3: raw.refill_clock_rate_players_3,
            refill_clock_rate_players_4: raw.refill_clock_rate_players_4,
            refill_clock_rate_conditional_state: raw.refill_clock_rate_conditional_state,
            refill_clock_rate_secondary_progress_1: raw.refill_clock_rate_secondary_progress_1,
            refill_clock_rate_secondary_progress_2: raw.refill_clock_rate_secondary_progress_2,
            refill_clock_rate_secondary_progress_3: raw.refill_clock_rate_secondary_progress_3,
            refill_clock_rate_secondary_progress_4: raw.refill_clock_rate_secondary_progress_4,
            refill_clock_rate_secondary_progress_5: raw.refill_clock_rate_secondary_progress_5,
            batch_size_progress_1: raw.batch_size_progress_1,
            batch_size_progress_2: raw.batch_size_progress_2,
            batch_size_progress_3: raw.batch_size_progress_3,
            batch_size_progress_4: raw.batch_size_progress_4,
            batch_size_progress_5: raw.batch_size_progress_5,
            batch_size_players_1: raw.batch_size_players_1,
            batch_size_players_2: raw.batch_size_players_2,
            batch_size_players_3: raw.batch_size_players_3,
            batch_size_players_4: raw.batch_size_players_4,
            batch_size_conditional_state: raw.batch_size_conditional_state,
            batch_size_secondary_progress_1: raw.batch_size_secondary_progress_1,
            batch_size_secondary_progress_2: raw.batch_size_secondary_progress_2,
            batch_size_secondary_progress_3: raw.batch_size_secondary_progress_3,
            batch_size_secondary_progress_4: raw.batch_size_secondary_progress_4,
            batch_size_secondary_progress_5: raw.batch_size_secondary_progress_5,
            minimum_batch_size_progress_1: raw.minimum_batch_size_progress_1,
            minimum_batch_size_progress_2: raw.minimum_batch_size_progress_2,
            minimum_batch_size_progress_3: raw.minimum_batch_size_progress_3,
            minimum_batch_size_progress_4: raw.minimum_batch_size_progress_4,
            minimum_batch_size_progress_5: raw.minimum_batch_size_progress_5,
            minimum_batch_size_players_1: raw.minimum_batch_size_players_1,
            minimum_batch_size_players_2: raw.minimum_batch_size_players_2,
            minimum_batch_size_players_3: raw.minimum_batch_size_players_3,
            minimum_batch_size_players_4: raw.minimum_batch_size_players_4,
            minimum_batch_size_conditional_state: raw.minimum_batch_size_conditional_state,
            minimum_batch_size_secondary_progress_1: raw.minimum_batch_size_secondary_progress_1,
            minimum_batch_size_secondary_progress_2: raw.minimum_batch_size_secondary_progress_2,
            minimum_batch_size_secondary_progress_3: raw.minimum_batch_size_secondary_progress_3,
            minimum_batch_size_secondary_progress_4: raw.minimum_batch_size_secondary_progress_4,
            minimum_batch_size_secondary_progress_5: raw.minimum_batch_size_secondary_progress_5,
            release_clock_rate_progress_1: raw.release_clock_rate_progress_1,
            release_clock_rate_progress_2: raw.release_clock_rate_progress_2,
            release_clock_rate_progress_3: raw.release_clock_rate_progress_3,
            release_clock_rate_progress_4: raw.release_clock_rate_progress_4,
            release_clock_rate_progress_5: raw.release_clock_rate_progress_5,
            release_clock_rate_players_1: raw.release_clock_rate_players_1,
            release_clock_rate_players_2: raw.release_clock_rate_players_2,
            release_clock_rate_players_3: raw.release_clock_rate_players_3,
            release_clock_rate_players_4: raw.release_clock_rate_players_4,
            release_clock_rate_conditional_state: raw.release_clock_rate_conditional_state,
            release_clock_rate_secondary_progress_1: raw.release_clock_rate_secondary_progress_1,
            release_clock_rate_secondary_progress_2: raw.release_clock_rate_secondary_progress_2,
            release_clock_rate_secondary_progress_3: raw.release_clock_rate_secondary_progress_3,
            release_clock_rate_secondary_progress_4: raw.release_clock_rate_secondary_progress_4,
            release_clock_rate_secondary_progress_5: raw.release_clock_rate_secondary_progress_5,
            shared_cooldown_duration_progress_1: raw.shared_cooldown_duration_progress_1,
            shared_cooldown_duration_progress_2: raw.shared_cooldown_duration_progress_2,
            shared_cooldown_duration_progress_3: raw.shared_cooldown_duration_progress_3,
            shared_cooldown_duration_progress_4: raw.shared_cooldown_duration_progress_4,
            shared_cooldown_duration_progress_5: raw.shared_cooldown_duration_progress_5,
            shared_cooldown_duration_players_1: raw.shared_cooldown_duration_players_1,
            shared_cooldown_duration_players_2: raw.shared_cooldown_duration_players_2,
            shared_cooldown_duration_players_3: raw.shared_cooldown_duration_players_3,
            shared_cooldown_duration_players_4: raw.shared_cooldown_duration_players_4,
            shared_cooldown_duration_conditional_state: raw
                .shared_cooldown_duration_conditional_state,
            shared_cooldown_duration_secondary_progress_1: raw
                .shared_cooldown_duration_secondary_progress_1,
            shared_cooldown_duration_secondary_progress_2: raw
                .shared_cooldown_duration_secondary_progress_2,
            shared_cooldown_duration_secondary_progress_3: raw
                .shared_cooldown_duration_secondary_progress_3,
            shared_cooldown_duration_secondary_progress_4: raw
                .shared_cooldown_duration_secondary_progress_4,
            shared_cooldown_duration_secondary_progress_5: raw
                .shared_cooldown_duration_secondary_progress_5,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.mission_duration = self.mission_duration;
        raw.patrol_clock_rate_players_1 = self.patrol_clock_rate_players_1;
        raw.patrol_clock_rate_players_2 = self.patrol_clock_rate_players_2;
        raw.patrol_clock_rate_players_3 = self.patrol_clock_rate_players_3;
        raw.patrol_clock_rate_players_4 = self.patrol_clock_rate_players_4;
        raw.queue_limit_progress_1 = self.queue_limit_progress_1;
        raw.queue_limit_progress_2 = self.queue_limit_progress_2;
        raw.queue_limit_progress_3 = self.queue_limit_progress_3;
        raw.queue_limit_progress_4 = self.queue_limit_progress_4;
        raw.queue_limit_progress_5 = self.queue_limit_progress_5;
        raw.queue_limit_players_1 = self.queue_limit_players_1;
        raw.queue_limit_players_2 = self.queue_limit_players_2;
        raw.queue_limit_players_3 = self.queue_limit_players_3;
        raw.queue_limit_players_4 = self.queue_limit_players_4;
        raw.queue_limit_conditional_state = self.queue_limit_conditional_state;
        raw.queue_limit_secondary_progress_1 = self.queue_limit_secondary_progress_1;
        raw.queue_limit_secondary_progress_2 = self.queue_limit_secondary_progress_2;
        raw.queue_limit_secondary_progress_3 = self.queue_limit_secondary_progress_3;
        raw.queue_limit_secondary_progress_4 = self.queue_limit_secondary_progress_4;
        raw.queue_limit_secondary_progress_5 = self.queue_limit_secondary_progress_5;
        raw.refill_clock_rate_progress_1 = self.refill_clock_rate_progress_1;
        raw.refill_clock_rate_progress_2 = self.refill_clock_rate_progress_2;
        raw.refill_clock_rate_progress_3 = self.refill_clock_rate_progress_3;
        raw.refill_clock_rate_progress_4 = self.refill_clock_rate_progress_4;
        raw.refill_clock_rate_progress_5 = self.refill_clock_rate_progress_5;
        raw.refill_clock_rate_players_1 = self.refill_clock_rate_players_1;
        raw.refill_clock_rate_players_2 = self.refill_clock_rate_players_2;
        raw.refill_clock_rate_players_3 = self.refill_clock_rate_players_3;
        raw.refill_clock_rate_players_4 = self.refill_clock_rate_players_4;
        raw.refill_clock_rate_conditional_state = self.refill_clock_rate_conditional_state;
        raw.refill_clock_rate_secondary_progress_1 = self.refill_clock_rate_secondary_progress_1;
        raw.refill_clock_rate_secondary_progress_2 = self.refill_clock_rate_secondary_progress_2;
        raw.refill_clock_rate_secondary_progress_3 = self.refill_clock_rate_secondary_progress_3;
        raw.refill_clock_rate_secondary_progress_4 = self.refill_clock_rate_secondary_progress_4;
        raw.refill_clock_rate_secondary_progress_5 = self.refill_clock_rate_secondary_progress_5;
        raw.batch_size_progress_1 = self.batch_size_progress_1;
        raw.batch_size_progress_2 = self.batch_size_progress_2;
        raw.batch_size_progress_3 = self.batch_size_progress_3;
        raw.batch_size_progress_4 = self.batch_size_progress_4;
        raw.batch_size_progress_5 = self.batch_size_progress_5;
        raw.batch_size_players_1 = self.batch_size_players_1;
        raw.batch_size_players_2 = self.batch_size_players_2;
        raw.batch_size_players_3 = self.batch_size_players_3;
        raw.batch_size_players_4 = self.batch_size_players_4;
        raw.batch_size_conditional_state = self.batch_size_conditional_state;
        raw.batch_size_secondary_progress_1 = self.batch_size_secondary_progress_1;
        raw.batch_size_secondary_progress_2 = self.batch_size_secondary_progress_2;
        raw.batch_size_secondary_progress_3 = self.batch_size_secondary_progress_3;
        raw.batch_size_secondary_progress_4 = self.batch_size_secondary_progress_4;
        raw.batch_size_secondary_progress_5 = self.batch_size_secondary_progress_5;
        raw.minimum_batch_size_progress_1 = self.minimum_batch_size_progress_1;
        raw.minimum_batch_size_progress_2 = self.minimum_batch_size_progress_2;
        raw.minimum_batch_size_progress_3 = self.minimum_batch_size_progress_3;
        raw.minimum_batch_size_progress_4 = self.minimum_batch_size_progress_4;
        raw.minimum_batch_size_progress_5 = self.minimum_batch_size_progress_5;
        raw.minimum_batch_size_players_1 = self.minimum_batch_size_players_1;
        raw.minimum_batch_size_players_2 = self.minimum_batch_size_players_2;
        raw.minimum_batch_size_players_3 = self.minimum_batch_size_players_3;
        raw.minimum_batch_size_players_4 = self.minimum_batch_size_players_4;
        raw.minimum_batch_size_conditional_state = self.minimum_batch_size_conditional_state;
        raw.minimum_batch_size_secondary_progress_1 = self.minimum_batch_size_secondary_progress_1;
        raw.minimum_batch_size_secondary_progress_2 = self.minimum_batch_size_secondary_progress_2;
        raw.minimum_batch_size_secondary_progress_3 = self.minimum_batch_size_secondary_progress_3;
        raw.minimum_batch_size_secondary_progress_4 = self.minimum_batch_size_secondary_progress_4;
        raw.minimum_batch_size_secondary_progress_5 = self.minimum_batch_size_secondary_progress_5;
        raw.release_clock_rate_progress_1 = self.release_clock_rate_progress_1;
        raw.release_clock_rate_progress_2 = self.release_clock_rate_progress_2;
        raw.release_clock_rate_progress_3 = self.release_clock_rate_progress_3;
        raw.release_clock_rate_progress_4 = self.release_clock_rate_progress_4;
        raw.release_clock_rate_progress_5 = self.release_clock_rate_progress_5;
        raw.release_clock_rate_players_1 = self.release_clock_rate_players_1;
        raw.release_clock_rate_players_2 = self.release_clock_rate_players_2;
        raw.release_clock_rate_players_3 = self.release_clock_rate_players_3;
        raw.release_clock_rate_players_4 = self.release_clock_rate_players_4;
        raw.release_clock_rate_conditional_state = self.release_clock_rate_conditional_state;
        raw.release_clock_rate_secondary_progress_1 = self.release_clock_rate_secondary_progress_1;
        raw.release_clock_rate_secondary_progress_2 = self.release_clock_rate_secondary_progress_2;
        raw.release_clock_rate_secondary_progress_3 = self.release_clock_rate_secondary_progress_3;
        raw.release_clock_rate_secondary_progress_4 = self.release_clock_rate_secondary_progress_4;
        raw.release_clock_rate_secondary_progress_5 = self.release_clock_rate_secondary_progress_5;
        raw.shared_cooldown_duration_progress_1 = self.shared_cooldown_duration_progress_1;
        raw.shared_cooldown_duration_progress_2 = self.shared_cooldown_duration_progress_2;
        raw.shared_cooldown_duration_progress_3 = self.shared_cooldown_duration_progress_3;
        raw.shared_cooldown_duration_progress_4 = self.shared_cooldown_duration_progress_4;
        raw.shared_cooldown_duration_progress_5 = self.shared_cooldown_duration_progress_5;
        raw.shared_cooldown_duration_players_1 = self.shared_cooldown_duration_players_1;
        raw.shared_cooldown_duration_players_2 = self.shared_cooldown_duration_players_2;
        raw.shared_cooldown_duration_players_3 = self.shared_cooldown_duration_players_3;
        raw.shared_cooldown_duration_players_4 = self.shared_cooldown_duration_players_4;
        raw.shared_cooldown_duration_conditional_state =
            self.shared_cooldown_duration_conditional_state;
        raw.shared_cooldown_duration_secondary_progress_1 =
            self.shared_cooldown_duration_secondary_progress_1;
        raw.shared_cooldown_duration_secondary_progress_2 =
            self.shared_cooldown_duration_secondary_progress_2;
        raw.shared_cooldown_duration_secondary_progress_3 =
            self.shared_cooldown_duration_secondary_progress_3;
        raw.shared_cooldown_duration_secondary_progress_4 =
            self.shared_cooldown_duration_secondary_progress_4;
        raw.shared_cooldown_duration_secondary_progress_5 =
            self.shared_cooldown_duration_secondary_progress_5;
    }
}

/// `OrbitalAbilityComponentData` (component 308, 552-byte records):
/// OrbitalAbilityComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct OrbitalAbility {
    /// Orbital attack duration (unverified) `[respawn]`
    pub duration: f32,
    /// Orbital tracking speed (unverified) `[now]`
    pub movement_speed: f32,
    /// Orbital search radius (unverified) `[now?]`
    pub search_radius: f32,
    /// Orbital damage tick interval (unverified) `[now?]`
    pub tick_interval: f32,
    /// Shot delay (unverified) `[respawn?]`
    pub fire_delay: f32,
    /// Target re-search interval (unverified) `[now?]`
    pub retarget_interval: f32,
}

unsafe impl Component for OrbitalAbility {
    type Raw = HfOrbitalAbility;

    const NAME: &'static str = "OrbitalAbilityComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            duration: raw.duration,
            movement_speed: raw.movement_speed,
            search_radius: raw.search_radius,
            tick_interval: raw.tick_interval,
            fire_delay: raw.fire_delay,
            retarget_interval: raw.retarget_interval,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.duration = self.duration;
        raw.movement_speed = self.movement_speed;
        raw.search_radius = self.search_radius;
        raw.tick_interval = self.tick_interval;
        raw.fire_delay = self.fire_delay;
        raw.retarget_interval = self.retarget_interval;
    }
}

/// `RotationComponentData` (component 310, 312-byte records):
/// RotationComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Rotation {
    /// Turn speed (unverified) `[respawn?]`
    pub rotation_turn_speed: f32,
    /// Acceleration (unverified) `[respawn?]`
    pub rotation_acceleration: f32,
    /// Deceleration (unverified) `[respawn?]`
    pub rotation_deceleration: f32,
}

unsafe impl Component for Rotation {
    type Raw = HfRotation;

    const NAME: &'static str = "RotationComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            rotation_turn_speed: raw.rotation_turn_speed,
            rotation_acceleration: raw.rotation_acceleration,
            rotation_deceleration: raw.rotation_deceleration,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.rotation_turn_speed = self.rotation_turn_speed;
        raw.rotation_acceleration = self.rotation_acceleration;
        raw.rotation_deceleration = self.rotation_deceleration;
    }
}

/// `DisplacementComponentData` (component 274, 632-byte records):
/// DisplacementComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Displacement {
    /// warp.distance (unverified) `[respawn?]`
    pub distance: f32,
    /// warp.upward_bias (unverified) `[respawn?]`
    pub upward_bias: f32,
    /// warp.downward_bias (unverified) `[respawn?]`
    pub downward_bias: f32,
    /// warp.safe_heat_threshold (unverified) `[respawn?]`
    pub safe_heat_threshold: f32,
    /// warp.unsafe_heat_threshold (unverified) `[respawn?]`
    pub unsafe_heat_threshold: f32,
    /// warp.heat_per_use (unverified) `[respawn?]`
    pub heat_per_use: f32,
    /// warp.heat_cooldown_per_second (unverified) `[respawn?]`
    pub heat_cooldown_per_second: f32,
    /// warp.head_injury_damage (unverified) `[respawn?]`
    pub head_injury_damage: f32,
    /// warp.left_arm_injury_damage (unverified) `[respawn?]`
    pub left_arm_injury_damage: f32,
    /// warp.right_arm_injury_damage (unverified) `[respawn?]`
    pub right_arm_injury_damage: f32,
    /// warp.left_leg_injury_damage (unverified) `[respawn?]`
    pub left_leg_injury_damage: f32,
    /// warp.right_leg_injury_damage (unverified) `[respawn?]`
    pub right_leg_injury_damage: f32,
}

unsafe impl Component for Displacement {
    type Raw = HfDisplacement;

    const NAME: &'static str = "DisplacementComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            distance: raw.distance,
            upward_bias: raw.upward_bias,
            downward_bias: raw.downward_bias,
            safe_heat_threshold: raw.safe_heat_threshold,
            unsafe_heat_threshold: raw.unsafe_heat_threshold,
            heat_per_use: raw.heat_per_use,
            heat_cooldown_per_second: raw.heat_cooldown_per_second,
            head_injury_damage: raw.head_injury_damage,
            left_arm_injury_damage: raw.left_arm_injury_damage,
            right_arm_injury_damage: raw.right_arm_injury_damage,
            left_leg_injury_damage: raw.left_leg_injury_damage,
            right_leg_injury_damage: raw.right_leg_injury_damage,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.distance = self.distance;
        raw.upward_bias = self.upward_bias;
        raw.downward_bias = self.downward_bias;
        raw.safe_heat_threshold = self.safe_heat_threshold;
        raw.unsafe_heat_threshold = self.unsafe_heat_threshold;
        raw.heat_per_use = self.heat_per_use;
        raw.heat_cooldown_per_second = self.heat_cooldown_per_second;
        raw.head_injury_damage = self.head_injury_damage;
        raw.left_arm_injury_damage = self.left_arm_injury_damage;
        raw.right_arm_injury_damage = self.right_arm_injury_damage;
        raw.left_leg_injury_damage = self.left_leg_injury_damage;
        raw.right_leg_injury_damage = self.right_leg_injury_damage;
    }
}

/// `SeekingMissileComponentData` (component 196, 272-byte records):
/// SeekingMissileComponentData: a seeking missile's flight (speeds, turn
/// rates, guidance) and its spread.
#[derive(Clone, Copy, Debug)]
pub struct SeekingMissile {
    /// Function missile guidance delay (unverified) `[respawn?]`
    pub guidance_delay: f32,
    /// Missile max lifetime (unverified) `[respawn?]`
    pub max_lifetime: f32,
    /// Missile starting speed (unverified) `[respawn?]`
    pub starting_speed: f32,
    /// Missile minimum speed (unverified) `[respawn?]`
    pub minimum_speed: f32,
    /// Missile preferred speed (unverified) `[respawn?]`
    pub preferred_speed: f32,
    /// Missile acceleration (unverified) `[respawn?]`
    pub acceleration: f32,
    /// Missile turn blend angle (unverified) `[respawn?]`
    pub max_angle_to_target: f32,
    /// Missile turn rate at the blend angle (unverified) `[respawn?]`
    pub turn_rate_at_max_angle: f32,
    /// Missile turn rate on target (unverified) `[respawn?]`
    pub turn_rate_aligned: f32,
    /// 1: each missile spreads: it veers off its launch line, curves, then
    /// swings back onto its target (the deviation_* fields); 0: it flies
    /// straight at its target. The W.A.S.P. (both missiles), the Missile
    /// Pistol and the Warrant have it `[respawn?]`
    pub deviation_enabled: u8,
    /// which way a missile veers, in degrees around its flight line (0 up, 90
    /// / -90 a side, 180 down): each missile draws one between this and
    /// deviation_direction_max (the W.A.S.P. -75 to 75) `[respawn?]`
    pub deviation_direction_min: f32,
    /// the top of the veer direction (see deviation_direction_min)
    /// `[respawn?]`
    pub deviation_direction_max: f32,
    /// how far a missile turns off its launch line, in degrees: each missile
    /// draws an angle between this and deviation_angle_max (the W.A.S.P. 40 to
    /// 55) `[respawn?]`
    pub deviation_angle_min: f32,
    /// the top of the veer angle (see deviation_angle_min) `[respawn?]`
    pub deviation_angle_max: f32,
    /// the curve after the veer: pitch (x, positive up), roll (y, around the
    /// flight line) and yaw (z) in degrees, each drawn per missile between
    /// this and deviation_curve_max and turned every second (times
    /// deviation_curve_speed) until the return ends `[respawn?]`
    pub deviation_curve_min: [f32; 3],
    /// the top of the curve (see deviation_curve_min) `[respawn?]`
    pub deviation_curve_max: [f32; 3],
    /// 1: each of the curve's three angles gets a random sign (unverified)
    /// `[respawn?]`
    pub deviation_curve_either_way: u8,
    /// the curve's rate: its angles turn by this many times a second `[now?]`
    pub deviation_curve_speed: f32,
    /// seconds after launch when the veer is done (the missile turns evenly
    /// from deviation_veer_start); the curve and return start here `[now?]`
    pub deviation_veer_end: f32,
    /// seconds after launch when the missile starts to veer; until then it
    /// flies straight `[now?]`
    pub deviation_veer_start: f32,
    /// seconds after the veer the missile takes to swing fully back onto its
    /// target (its aim slides from the curve to the target over this time);
    /// then it homes as usual (unverified) `[now?]`
    pub deviation_return_time: f32,
    /// its turn rate while it swings back, as a multiple of the usual blended
    /// turn rate (+0x58 / +0x5C); past about 60 / that turn rate a step
    /// overshoots (the slerp fraction passes 1) and the missile swings wildly
    /// (unverified) `[now?]`
    pub deviation_return_turn_rate: f32,
}

unsafe impl Component for SeekingMissile {
    type Raw = HfSeekingMissile;

    const NAME: &'static str = "SeekingMissileComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            guidance_delay: raw.guidance_delay,
            max_lifetime: raw.max_lifetime,
            starting_speed: raw.starting_speed,
            minimum_speed: raw.minimum_speed,
            preferred_speed: raw.preferred_speed,
            acceleration: raw.acceleration,
            max_angle_to_target: raw.max_angle_to_target,
            turn_rate_at_max_angle: raw.turn_rate_at_max_angle,
            turn_rate_aligned: raw.turn_rate_aligned,
            deviation_enabled: raw.deviation_enabled,
            deviation_direction_min: raw.deviation_direction_min,
            deviation_direction_max: raw.deviation_direction_max,
            deviation_angle_min: raw.deviation_angle_min,
            deviation_angle_max: raw.deviation_angle_max,
            deviation_curve_min: raw.deviation_curve_min,
            deviation_curve_max: raw.deviation_curve_max,
            deviation_curve_either_way: raw.deviation_curve_either_way,
            deviation_curve_speed: raw.deviation_curve_speed,
            deviation_veer_end: raw.deviation_veer_end,
            deviation_veer_start: raw.deviation_veer_start,
            deviation_return_time: raw.deviation_return_time,
            deviation_return_turn_rate: raw.deviation_return_turn_rate,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.guidance_delay = self.guidance_delay;
        raw.max_lifetime = self.max_lifetime;
        raw.starting_speed = self.starting_speed;
        raw.minimum_speed = self.minimum_speed;
        raw.preferred_speed = self.preferred_speed;
        raw.acceleration = self.acceleration;
        raw.max_angle_to_target = self.max_angle_to_target;
        raw.turn_rate_at_max_angle = self.turn_rate_at_max_angle;
        raw.turn_rate_aligned = self.turn_rate_aligned;
        raw.deviation_enabled = self.deviation_enabled;
        raw.deviation_direction_min = self.deviation_direction_min;
        raw.deviation_direction_max = self.deviation_direction_max;
        raw.deviation_angle_min = self.deviation_angle_min;
        raw.deviation_angle_max = self.deviation_angle_max;
        raw.deviation_curve_min = self.deviation_curve_min;
        raw.deviation_curve_max = self.deviation_curve_max;
        raw.deviation_curve_either_way = self.deviation_curve_either_way;
        raw.deviation_curve_speed = self.deviation_curve_speed;
        raw.deviation_veer_end = self.deviation_veer_end;
        raw.deviation_veer_start = self.deviation_veer_start;
        raw.deviation_return_time = self.deviation_return_time;
        raw.deviation_return_turn_rate = self.deviation_return_turn_rate;
    }
}

/// `LoadoutEntryComponentData` (component 29, 32-byte records):
/// LoadoutEntryComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct LoadoutEntry {
    /// Trait 1 (unverified) `[respawn?]`
    pub traits_1: u32,
    /// Trait 2 (unverified) `[respawn?]`
    pub traits_2: u32,
    /// Trait 3 (unverified) `[respawn?]`
    pub traits_3: u32,
    /// Trait 4 (unverified) `[respawn?]`
    pub traits_4: u32,
    /// Trait 5 (unverified) `[respawn?]`
    pub traits_5: u32,
}

unsafe impl Component for LoadoutEntry {
    type Raw = HfLoadoutEntry;

    const NAME: &'static str = "LoadoutEntryComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            traits_1: raw.traits_1,
            traits_2: raw.traits_2,
            traits_3: raw.traits_3,
            traits_4: raw.traits_4,
            traits_5: raw.traits_5,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.traits_1 = self.traits_1;
        raw.traits_2 = self.traits_2;
        raw.traits_3 = self.traits_3;
        raw.traits_4 = self.traits_4;
        raw.traits_5 = self.traits_5;
    }
}

/// `HellpodRackComponentData` (component 155, 568-byte records): a
/// call-in's hellpod rack: eight 64-byte slots (the item each delivers),
/// and how many spawn (+556).
#[derive(Clone, Copy, Debug)]
pub struct HellpodRack {
    /// slot 0: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// `[respawn?]`
    pub slot0_item: u64,
    /// slot 1: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// `[respawn?]`
    pub slot1_item: u64,
    /// slot 2: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot2_item: u64,
    /// slot 3: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot3_item: u64,
    /// slot 4: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot4_item: u64,
    /// slot 5: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot5_item: u64,
    /// slot 6: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot6_item: u64,
    /// slot 7: the entity it delivers (0: none); a vanilla rack takes a
    /// reviewed pickup (mappings/references.json pickups) in slots 0-3
    /// (unverified) `[respawn?]`
    pub slot7_item: u64,
    /// Items spawned (unverified) `[respawn?]`
    pub spawn_count: u32,
}

unsafe impl Component for HellpodRack {
    type Raw = HfHellpodRack;

    const NAME: &'static str = "HellpodRackComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            slot0_item: raw.slot0_item,
            slot1_item: raw.slot1_item,
            slot2_item: raw.slot2_item,
            slot3_item: raw.slot3_item,
            slot4_item: raw.slot4_item,
            slot5_item: raw.slot5_item,
            slot6_item: raw.slot6_item,
            slot7_item: raw.slot7_item,
            spawn_count: raw.spawn_count,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.slot0_item = self.slot0_item;
        raw.slot1_item = self.slot1_item;
        raw.slot2_item = self.slot2_item;
        raw.slot3_item = self.slot3_item;
        raw.slot4_item = self.slot4_item;
        raw.slot5_item = self.slot5_item;
        raw.slot6_item = self.slot6_item;
        raw.slot7_item = self.slot7_item;
        raw.spawn_count = self.spawn_count;
    }
}

/// `AvatarComponentData` (component 232, 852-byte records):
/// AvatarComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Avatar {
    /// Strafe and backpedal factor (unverified) `[respawn?]`
    pub direction_factor: f32,
    /// Aiming (unverified) `[respawn?]`
    pub aim: f32,
    /// Walk (unverified) `[respawn?]`
    pub walk: f32,
    /// Jog (unverified) `[respawn?]`
    pub jog: f32,
    /// Sprint (unverified) `[respawn?]`
    pub sprint: f32,
    /// Sprint (exhausted) (unverified) `[respawn?]`
    pub sprint_exhausted: f32,
    /// Crouched, aiming (unverified) `[respawn?]`
    pub crouch_aim: f32,
    /// Crouched, walking (unverified) `[respawn?]`
    pub crouch_walk: f32,
    /// Crouched, jogging (unverified) `[respawn?]`
    pub crouch_jog: f32,
    /// Crouched, sprinting (unverified) `[respawn?]`
    pub crouch_sprint: f32,
    /// Prone (unverified) `[respawn?]`
    pub prone: f32,
    /// Swimming (unverified) `[respawn?]`
    pub swim: f32,
    /// Sprint duration (unverified) `[respawn?]`
    pub sprint_duration: f32,
    /// Recovery standing (unverified) `[respawn?]`
    pub recover_time_standing: f32,
    /// Recovery crouching (unverified) `[respawn?]`
    pub recover_time_crouching: f32,
    /// Recovery prone (unverified) `[respawn?]`
    pub recover_time_prone: f32,
    /// Recovery delay (unverified) `[respawn?]`
    pub recover_delay: f32,
    /// Cost of a jump (unverified) `[respawn?]`
    pub cost_jump: f32,
    /// Cost of a dive (unverified) `[respawn?]`
    pub cost_dodge: f32,
    /// Cost of a climb (unverified) `[respawn?]`
    pub cost_climb: f32,
    /// Cost of a slide (unverified) `[respawn?]`
    pub cost_slide: f32,
}

unsafe impl Component for Avatar {
    type Raw = HfAvatar;

    const NAME: &'static str = "AvatarComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            direction_factor: raw.direction_factor,
            aim: raw.aim,
            walk: raw.walk,
            jog: raw.jog,
            sprint: raw.sprint,
            sprint_exhausted: raw.sprint_exhausted,
            crouch_aim: raw.crouch_aim,
            crouch_walk: raw.crouch_walk,
            crouch_jog: raw.crouch_jog,
            crouch_sprint: raw.crouch_sprint,
            prone: raw.prone,
            swim: raw.swim,
            sprint_duration: raw.sprint_duration,
            recover_time_standing: raw.recover_time_standing,
            recover_time_crouching: raw.recover_time_crouching,
            recover_time_prone: raw.recover_time_prone,
            recover_delay: raw.recover_delay,
            cost_jump: raw.cost_jump,
            cost_dodge: raw.cost_dodge,
            cost_climb: raw.cost_climb,
            cost_slide: raw.cost_slide,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.direction_factor = self.direction_factor;
        raw.aim = self.aim;
        raw.walk = self.walk;
        raw.jog = self.jog;
        raw.sprint = self.sprint;
        raw.sprint_exhausted = self.sprint_exhausted;
        raw.crouch_aim = self.crouch_aim;
        raw.crouch_walk = self.crouch_walk;
        raw.crouch_jog = self.crouch_jog;
        raw.crouch_sprint = self.crouch_sprint;
        raw.prone = self.prone;
        raw.swim = self.swim;
        raw.sprint_duration = self.sprint_duration;
        raw.recover_time_standing = self.recover_time_standing;
        raw.recover_time_crouching = self.recover_time_crouching;
        raw.recover_time_prone = self.recover_time_prone;
        raw.recover_delay = self.recover_delay;
        raw.cost_jump = self.cost_jump;
        raw.cost_dodge = self.cost_dodge;
        raw.cost_climb = self.cost_climb;
        raw.cost_slide = self.cost_slide;
    }
}

/// `InventoryComponentData` (component 241, 144-byte records):
/// InventoryComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Inventory {
    /// Stims from supply (unverified) `[respawn?]`
    pub stims_from_supply: u32,
}

unsafe impl Component for Inventory {
    type Raw = HfInventory;

    const NAME: &'static str = "InventoryComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            stims_from_supply: raw.stims_from_supply,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.stims_from_supply = self.stims_from_supply;
    }
}

/// `MeleeWeaponComponentData` (component 268, 192-byte records):
/// MeleeWeaponComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct MeleeWeapon {
    /// Stamina cost per attack (unverified) `[respawn?]`
    pub stamina_cost: f32,
}

unsafe impl Component for MeleeWeapon {
    type Raw = HfMeleeWeapon;

    const NAME: &'static str = "MeleeWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            stamina_cost: raw.stamina_cost,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.stamina_cost = self.stamina_cost;
    }
}

/// `AbilityWeaponComponentData` (component 267, 88-byte records): an
/// ability weapon's two fire modes: the ability each starts on the weapon
/// when it fires (the C4 detonator's, the silo's targeting remote's).
#[derive(Clone, Copy, Debug)]
pub struct AbilityWeapon {
    /// fire mode 0: the ability it starts on the weapon when it fires (0:
    /// none) `[respawn?]`
    pub mode0_ability: u32,
    /// fire mode 0: 1, starting it spends a round (unverified) `[respawn?]`
    pub mode0_spends_round: u8,
    /// fire mode 0: 1, it starts whenever the weapon fires (else after a
    /// check) (unverified) `[respawn?]`
    pub mode0_always: u8,
    /// fire mode 1: the ability it starts on the weapon when it fires (0:
    /// none) `[respawn?]`
    pub mode1_ability: u32,
    /// fire mode 1: 1, starting it spends a round (unverified) `[respawn?]`
    pub mode1_spends_round: u8,
    /// fire mode 1: 1, it starts whenever the weapon fires (else after a
    /// check) (unverified) `[respawn?]`
    pub mode1_always: u8,
}

unsafe impl Component for AbilityWeapon {
    type Raw = HfAbilityWeapon;

    const NAME: &'static str = "AbilityWeaponComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            mode0_ability: raw.mode0_ability,
            mode0_spends_round: raw.mode0_spends_round,
            mode0_always: raw.mode0_always,
            mode1_ability: raw.mode1_ability,
            mode1_spends_round: raw.mode1_spends_round,
            mode1_always: raw.mode1_always,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.mode0_ability = self.mode0_ability;
        raw.mode0_spends_round = self.mode0_spends_round;
        raw.mode0_always = self.mode0_always;
        raw.mode1_ability = self.mode1_ability;
        raw.mode1_spends_round = self.mode1_spends_round;
        raw.mode1_always = self.mode1_always;
    }
}

/// `UnitComponentData` (component 88, 136-byte records): UnitComponentData
/// (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    /// its unit resource (name hash); add_weapon sets it from HfWeapon.unit
    /// `[respawn?]`
    pub unit: u64,
    /// Scale min (unverified) `[respawn?]`
    pub scale_min: f32,
    /// Radius (unverified) `[respawn?]`
    pub radius: f32,
}

unsafe impl Component for Unit {
    type Raw = HfUnit;

    const NAME: &'static str = "UnitComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            unit: raw.unit,
            scale_min: raw.scale_min,
            radius: raw.radius,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.unit = self.unit;
        raw.scale_min = self.scale_min;
        raw.radius = self.radius;
    }
}

/// `SquadTransportFormationComponentData` (component 122, 48-byte
/// records): SquadTransportFormationComponentData (fields from the stats
/// schema).
#[derive(Clone, Copy, Debug)]
pub struct SquadTransportFormation {
    /// Passenger formation 0 dimension 0 (unverified) `[respawn?]`
    pub passenger_formation_0_dimension_0: u32,
    /// Passenger formation 0 dimension 1 (unverified) `[respawn?]`
    pub passenger_formation_0_dimension_1: u32,
    /// Passenger formation 1 dimension 0 (unverified) `[respawn?]`
    pub passenger_formation_1_dimension_0: u32,
    /// Passenger formation 1 dimension 1 (unverified) `[respawn?]`
    pub passenger_formation_1_dimension_1: u32,
}

unsafe impl Component for SquadTransportFormation {
    type Raw = HfSquadTransportFormation;

    const NAME: &'static str = "SquadTransportFormationComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            passenger_formation_0_dimension_0: raw.passenger_formation_0_dimension_0,
            passenger_formation_0_dimension_1: raw.passenger_formation_0_dimension_1,
            passenger_formation_1_dimension_0: raw.passenger_formation_1_dimension_0,
            passenger_formation_1_dimension_1: raw.passenger_formation_1_dimension_1,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.passenger_formation_0_dimension_0 = self.passenger_formation_0_dimension_0;
        raw.passenger_formation_0_dimension_1 = self.passenger_formation_0_dimension_1;
        raw.passenger_formation_1_dimension_0 = self.passenger_formation_1_dimension_0;
        raw.passenger_formation_1_dimension_1 = self.passenger_formation_1_dimension_1;
    }
}

/// `SquadTransportComponentData` (component 97, 136-byte records):
/// SquadTransportComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct SquadTransport {
    /// Grid dimension 0 (unverified) `[respawn?]`
    pub grid_dimension_0: u32,
    /// Grid dimension 1 (unverified) `[respawn?]`
    pub grid_dimension_1: u32,
}

unsafe impl Component for SquadTransport {
    type Raw = HfSquadTransport;

    const NAME: &'static str = "SquadTransportComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            grid_dimension_0: raw.grid_dimension_0,
            grid_dimension_1: raw.grid_dimension_1,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.grid_dimension_0 = self.grid_dimension_0;
        raw.grid_dimension_1 = self.grid_dimension_1;
    }
}

/// `GoreComponentData` (component 230, 33488-byte records):
/// GoreComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Gore {
    /// Whole body gib damage (unverified) `[respawn?]`
    pub whole_body_gib_damage: f32,
}

unsafe impl Component for Gore {
    type Raw = HfGore;

    const NAME: &'static str = "GoreComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            whole_body_gib_damage: raw.whole_body_gib_damage,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.whole_body_gib_damage = self.whole_body_gib_damage;
    }
}

/// `AiSpawnerComponentData` (component 182, 196-byte records):
/// AiSpawnerComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct AiSpawner {
    /// Initial release delay (unverified) `[respawn?]`
    pub initial_release_delay: f32,
    /// Queue limit (unverified) `[respawn?]`
    pub queue_limit: u32,
    /// Batch size (unverified) `[respawn?]`
    pub batch_size: u32,
    /// Minimum batch size (unverified) `[respawn?]`
    pub minimum_batch_size: u32,
    /// Refill delay (unverified) `[respawn?]`
    pub refill_delay: f32,
    /// Release delay (unverified) `[respawn?]`
    pub release_delay: f32,
    /// Serialized release delay (unverified) `[respawn?]`
    pub serialized_release_delay: f32,
    /// Delay variance (unverified) `[respawn?]`
    pub delay_variance: f32,
    /// Alternate roster (unverified) `[respawn?]`
    pub alternate_roster: u8,
}

unsafe impl Component for AiSpawner {
    type Raw = HfAiSpawner;

    const NAME: &'static str = "AiSpawnerComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            initial_release_delay: raw.initial_release_delay,
            queue_limit: raw.queue_limit,
            batch_size: raw.batch_size,
            minimum_batch_size: raw.minimum_batch_size,
            refill_delay: raw.refill_delay,
            release_delay: raw.release_delay,
            serialized_release_delay: raw.serialized_release_delay,
            delay_variance: raw.delay_variance,
            alternate_roster: raw.alternate_roster,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.initial_release_delay = self.initial_release_delay;
        raw.queue_limit = self.queue_limit;
        raw.batch_size = self.batch_size;
        raw.minimum_batch_size = self.minimum_batch_size;
        raw.refill_delay = self.refill_delay;
        raw.release_delay = self.release_delay;
        raw.serialized_release_delay = self.serialized_release_delay;
        raw.delay_variance = self.delay_variance;
        raw.alternate_roster = self.alternate_roster;
    }
}

/// `StratagemBlockerComponentData` (component 25, 20-byte records):
/// StratagemBlockerComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct StratagemBlocker {
    /// Radius (unverified) `[respawn?]`
    pub radius: f32,
    /// Initially enabled (unverified) `[respawn?]`
    pub initially_enabled: u8,
}

unsafe impl Component for StratagemBlocker {
    type Raw = HfStratagemBlocker;

    const NAME: &'static str = "StratagemBlockerComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            radius: raw.radius,
            initially_enabled: raw.initially_enabled,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.radius = self.radius;
        raw.initially_enabled = self.initially_enabled;
    }
}

/// `BugholeComponentData` (component 216, 40-byte records):
/// BugholeComponentData (fields from the stats schema).
#[derive(Clone, Copy, Debug)]
pub struct Bughole {
    /// Emission radius (unverified) `[respawn?]`
    pub emission_radius: f32,
}

unsafe impl Component for Bughole {
    type Raw = HfBughole;

    const NAME: &'static str = "BugholeComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            emission_radius: raw.emission_radius,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.emission_radius = self.emission_radius;
    }
}

/// `EquipmentComponentData` (component 233, 232-byte records): how a held
/// item is wielded, holstered and dropped: nodes, timings, the Helldiver's
/// animations and grip.
#[derive(Clone, Copy, Debug)]
pub struct Equipment {
    /// the hand joint it is held at (thin hash of the name: attach_hand_r)
    /// `[respawn?]`
    pub wield_node: u32,
    /// rotation offset at the wield node (degrees) (unverified) `[respawn?]`
    pub wield_rotation: [f32; 3],
    /// position offset at the wield node (metres) (unverified) `[respawn?]`
    pub wield_position: [f32; 3],
    /// the joint it is holstered at (thin hash: sling) `[respawn?]`
    pub holster_node: u32,
    /// rotation offset at the holster node (degrees) `[respawn?]`
    pub holster_rotation: [f32; 3],
    /// position offset at the holster node (metres) `[respawn?]`
    pub holster_position: [f32; 3],
    /// seconds to holster `[respawn?]`
    pub holster_duration: f32,
    /// seconds to wield `[respawn?]`
    pub wield_duration: f32,
    /// seconds to pick up `[respawn?]`
    pub pickup_duration: f32,
    /// the Helldiver's wield animation event (thin hash: draw_primary)
    /// `[respawn?]`
    pub wield_animation: u32,
    /// the Helldiver's pickup animation event (pickup_weapon) `[respawn?]`
    pub pickup_animation: u32,
    /// the Helldiver's holster animation event (holster_primary) `[respawn?]`
    pub holster_animation: u32,
    /// the Helldiver's drop animation event (unverified) `[respawn?]`
    pub drop_animation: u32,
    /// the Helldiver's ammunition check animation event
    /// (ammocheck_marksmanrifle) `[respawn?]`
    pub ammocheck_animation: u32,
    /// seconds before it moves to the holster node `[respawn?]`
    pub holster_duration_attach: f32,
    /// seconds before it moves to the wield node `[respawn?]`
    pub wield_duration_attach: f32,
    /// seconds it blends between nodes `[respawn?]`
    pub attach_lerp_time: f32,
    /// its own state machine's wield event (draw) `[respawn?]`
    pub wield_animation_self: u32,
    /// its own state machine's pickup event (unverified) `[respawn?]`
    pub pickup_animation_self: u32,
    /// its own state machine's holster event (sheath) `[respawn?]`
    pub holster_animation_self: u32,
    /// equipment type (1 for arsenal weapons) `[respawn?]`
    pub equipment_type: u32,
    /// how it drops (1 for arsenal weapons) `[respawn?]`
    pub drop_mode: u32,
    /// the HUD icon of a dropped one (a resource name hash) `[respawn?]`
    pub drop_icon: u64,
    /// sound event on pickup (unverified) `[respawn?]`
    pub pickup_audio_event: u32,
    /// sound event when switched to `[respawn?]`
    pub switch_wield_audio_event: u32,
    /// sound event when switched away from `[respawn?]`
    pub switch_holster_audio_event: u32,
    /// ability run on pickup (93 for arsenal weapons) `[respawn?]`
    pub pickup_ability: u32,
    /// ability run on drop (unverified) `[respawn?]`
    pub drop_ability: u32,
    /// the Helldiver's grip: 10 rifle, 14 plasma rifle, 15 marksman rifle, 70
    /// PDW, 80 pump shotgun, 90 bullpup rifle `[respawn?]`
    pub grip_type: u32,
    /// 1: held in one hand (unverified) `[respawn?]`
    pub one_handed: u8,
    /// 1: may be held on the ship (unverified) `[respawn?]`
    pub allow_wield_on_ship: u8,
    /// 1: named in the pickup prompt `[respawn?]`
    pub show_in_pickup_widget: u8,
    /// a unit shown in its place when holstered (unverified) `[respawn?]`
    pub holster_unit: u64,
    /// its equipment sound switch index `[respawn?]`
    pub wwise_index: u32,
    /// the joint the left hand reaches for (thin hash: attach_hand_l)
    /// `[respawn?]`
    pub left_hand_node: u32,
}

unsafe impl Component for Equipment {
    type Raw = HfEquipment;

    const NAME: &'static str = "EquipmentComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            wield_node: raw.wield_node,
            wield_rotation: raw.wield_rotation,
            wield_position: raw.wield_position,
            holster_node: raw.holster_node,
            holster_rotation: raw.holster_rotation,
            holster_position: raw.holster_position,
            holster_duration: raw.holster_duration,
            wield_duration: raw.wield_duration,
            pickup_duration: raw.pickup_duration,
            wield_animation: raw.wield_animation,
            pickup_animation: raw.pickup_animation,
            holster_animation: raw.holster_animation,
            drop_animation: raw.drop_animation,
            ammocheck_animation: raw.ammocheck_animation,
            holster_duration_attach: raw.holster_duration_attach,
            wield_duration_attach: raw.wield_duration_attach,
            attach_lerp_time: raw.attach_lerp_time,
            wield_animation_self: raw.wield_animation_self,
            pickup_animation_self: raw.pickup_animation_self,
            holster_animation_self: raw.holster_animation_self,
            equipment_type: raw.equipment_type,
            drop_mode: raw.drop_mode,
            drop_icon: raw.drop_icon,
            pickup_audio_event: raw.pickup_audio_event,
            switch_wield_audio_event: raw.switch_wield_audio_event,
            switch_holster_audio_event: raw.switch_holster_audio_event,
            pickup_ability: raw.pickup_ability,
            drop_ability: raw.drop_ability,
            grip_type: raw.grip_type,
            one_handed: raw.one_handed,
            allow_wield_on_ship: raw.allow_wield_on_ship,
            show_in_pickup_widget: raw.show_in_pickup_widget,
            holster_unit: raw.holster_unit,
            wwise_index: raw.wwise_index,
            left_hand_node: raw.left_hand_node,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.wield_node = self.wield_node;
        raw.wield_rotation = self.wield_rotation;
        raw.wield_position = self.wield_position;
        raw.holster_node = self.holster_node;
        raw.holster_rotation = self.holster_rotation;
        raw.holster_position = self.holster_position;
        raw.holster_duration = self.holster_duration;
        raw.wield_duration = self.wield_duration;
        raw.pickup_duration = self.pickup_duration;
        raw.wield_animation = self.wield_animation;
        raw.pickup_animation = self.pickup_animation;
        raw.holster_animation = self.holster_animation;
        raw.drop_animation = self.drop_animation;
        raw.ammocheck_animation = self.ammocheck_animation;
        raw.holster_duration_attach = self.holster_duration_attach;
        raw.wield_duration_attach = self.wield_duration_attach;
        raw.attach_lerp_time = self.attach_lerp_time;
        raw.wield_animation_self = self.wield_animation_self;
        raw.pickup_animation_self = self.pickup_animation_self;
        raw.holster_animation_self = self.holster_animation_self;
        raw.equipment_type = self.equipment_type;
        raw.drop_mode = self.drop_mode;
        raw.drop_icon = self.drop_icon;
        raw.pickup_audio_event = self.pickup_audio_event;
        raw.switch_wield_audio_event = self.switch_wield_audio_event;
        raw.switch_holster_audio_event = self.switch_holster_audio_event;
        raw.pickup_ability = self.pickup_ability;
        raw.drop_ability = self.drop_ability;
        raw.grip_type = self.grip_type;
        raw.one_handed = self.one_handed;
        raw.allow_wield_on_ship = self.allow_wield_on_ship;
        raw.show_in_pickup_widget = self.show_in_pickup_widget;
        raw.holster_unit = self.holster_unit;
        raw.wwise_index = self.wwise_index;
        raw.left_hand_node = self.left_hand_node;
    }
}

/// `WieldableComponentData` (component 111, 32-byte records): aiming down
/// sights and the events of taking it in hand.
#[derive(Clone, Copy, Debug)]
pub struct Wieldable {
    /// 1: may aim down sights `[respawn?]`
    pub allow_ads: u8,
    /// the Helldiver's animation event when taken in hand (unverified)
    /// `[respawn?]`
    pub wielder_enter_event: u32,
    /// the Helldiver's animation event when put away (unverified) `[respawn?]`
    pub wielder_exit_event: u32,
    /// sound event of the wield state `[respawn?]`
    pub wield_state_audio_event: u32,
    /// its own state machine's event when taken in hand (unverified)
    /// `[respawn?]`
    pub self_enter_event: u32,
    /// its own state machine's event when put away (unverified) `[respawn?]`
    pub self_exit_event: u32,
}

unsafe impl Component for Wieldable {
    type Raw = HfWieldable;

    const NAME: &'static str = "WieldableComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            allow_ads: raw.allow_ads,
            wielder_enter_event: raw.wielder_enter_event,
            wielder_exit_event: raw.wielder_exit_event,
            wield_state_audio_event: raw.wield_state_audio_event,
            self_enter_event: raw.self_enter_event,
            self_exit_event: raw.self_exit_event,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.allow_ads = self.allow_ads;
        raw.wielder_enter_event = self.wielder_enter_event;
        raw.wielder_exit_event = self.wielder_exit_event;
        raw.wield_state_audio_event = self.wield_state_audio_event;
        raw.self_enter_event = self.self_enter_event;
        raw.self_exit_event = self.self_exit_event;
    }
}

/// `AttachableComponentData` (component 262, 64-byte records): how it
/// attaches to a Helldiver or other unit, and its physics actor.
#[derive(Clone, Copy, Debug)]
pub struct Attachable {
    /// the unit's physics actor used while it is loose (thin hash: collision)
    /// `[respawn?]`
    pub dynamic_actor: u32,
    /// the physics actor used while it is attached (unverified) `[respawn?]`
    pub attached_dynamic_actor: u32,
    /// 1: every physics actor of the unit (unverified) `[respawn?]`
    pub use_all_dynamic_actors: u8,
    /// position offset when attached (unverified) `[respawn?]`
    pub offset: [f32; 3],
    /// rotation offset when attached (unverified) `[respawn?]`
    pub rotation_offset: [f32; 3],
    /// the joint the offsets are from (unverified) `[respawn?]`
    pub offset_node: u32,
    /// its animation event on attach (unverified) `[respawn?]`
    pub attach_animation: u32,
    /// the parent's animation event on attach (unverified) `[respawn?]`
    pub parent_attach_animation: u32,
    /// its animation event on detach (unverified) `[respawn?]`
    pub detach_animation: u32,
    /// the parent's animation event on detach (unverified) `[respawn?]`
    pub parent_detach_animation: u32,
    /// 1: keeps the parent's spin when it comes loose `[respawn?]`
    pub inherit_angular_momentum: u8,
}

unsafe impl Component for Attachable {
    type Raw = HfAttachable;

    const NAME: &'static str = "AttachableComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            dynamic_actor: raw.dynamic_actor,
            attached_dynamic_actor: raw.attached_dynamic_actor,
            use_all_dynamic_actors: raw.use_all_dynamic_actors,
            offset: raw.offset,
            rotation_offset: raw.rotation_offset,
            offset_node: raw.offset_node,
            attach_animation: raw.attach_animation,
            parent_attach_animation: raw.parent_attach_animation,
            detach_animation: raw.detach_animation,
            parent_detach_animation: raw.parent_detach_animation,
            inherit_angular_momentum: raw.inherit_angular_momentum,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.dynamic_actor = self.dynamic_actor;
        raw.attached_dynamic_actor = self.attached_dynamic_actor;
        raw.use_all_dynamic_actors = self.use_all_dynamic_actors;
        raw.offset = self.offset;
        raw.rotation_offset = self.rotation_offset;
        raw.offset_node = self.offset_node;
        raw.attach_animation = self.attach_animation;
        raw.parent_attach_animation = self.parent_attach_animation;
        raw.detach_animation = self.detach_animation;
        raw.parent_detach_animation = self.parent_detach_animation;
        raw.inherit_angular_momentum = self.inherit_angular_momentum;
    }
}

/// `WeaponCustomizationComponentData` (component 271, 4872-byte records):
/// a weapon's attachment slots, default attachments and the attachment
/// units it names itself.
#[derive(Clone, Copy, Debug)]
pub struct WeaponCustomization {
    /// up to 10 default attachments, {slot, item id} pairs (slots: 1
    /// underbarrel, 2 optics, 3 paint, 4 muzzle, 5 magazine, 6 ammunition, 8
    /// internals, 9 triggers) `[respawn?]`
    pub defaults: [u32; 20],
    /// the slots the player may change in the armory (0: none) `[respawn?]`
    pub slots: [u32; 10],
    /// the optic unit spawned at attach_optic without an optic attachment
    /// (resource name hash; 0: none) (unverified) `[respawn?]`
    pub optics_unit: u64,
    /// the magazine unit spawned at attach_mag without a magazine attachment
    /// (the Adjudicator names its magazine here) `[respawn?]`
    pub magazine_unit: u64,
    /// a second magazine unit (unverified) `[respawn?]`
    pub magazine_secondary_unit: u64,
    /// the muzzle unit spawned at attach_muzzle without a muzzle attachment
    /// `[respawn?]`
    pub muzzle_unit: u64,
    /// the optic's crosshair parameters (unverified) `[respawn?]`
    pub optics_crosshair: [f32; 2],
    /// the underbarrel entity without an underbarrel attachment (unverified)
    /// `[respawn?]`
    pub underbarrel_entity: u64,
    /// trigger settings `[respawn?]`
    pub trigger_settings: [u32; 13],
    /// magazine joints shown one per remaining round (thin hashes:
    /// bullet_01..) `[respawn?]`
    pub magazine_adjusting_nodes: [u32; 24],
}

unsafe impl Component for WeaponCustomization {
    type Raw = HfWeaponCustomization;

    const NAME: &'static str = "WeaponCustomizationComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            defaults: raw.defaults,
            slots: raw.slots,
            optics_unit: raw.optics_unit,
            magazine_unit: raw.magazine_unit,
            magazine_secondary_unit: raw.magazine_secondary_unit,
            muzzle_unit: raw.muzzle_unit,
            optics_crosshair: raw.optics_crosshair,
            underbarrel_entity: raw.underbarrel_entity,
            trigger_settings: raw.trigger_settings,
            magazine_adjusting_nodes: raw.magazine_adjusting_nodes,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.defaults = self.defaults;
        raw.slots = self.slots;
        raw.optics_unit = self.optics_unit;
        raw.magazine_unit = self.magazine_unit;
        raw.magazine_secondary_unit = self.magazine_secondary_unit;
        raw.muzzle_unit = self.muzzle_unit;
        raw.optics_crosshair = self.optics_crosshair;
        raw.underbarrel_entity = self.underbarrel_entity;
        raw.trigger_settings = self.trigger_settings;
        raw.magazine_adjusting_nodes = self.magazine_adjusting_nodes;
    }
}

/// `AiEnemyComponentData` (component 302, 732-byte records): an enemy's AI
/// behaviours: each state's movement settings, its charge.
#[derive(Clone, Copy, Debug)]
pub struct AiEnemy {
    /// Patrol behaviour: move speed in m/s (used unless both random ends are
    /// above 0) (unverified) `[now?]`
    pub patrol_speed: f32,
    /// Patrol behaviour: random move speed, lowest (unverified) `[now?]`
    pub patrol_speed_min: f32,
    /// Patrol behaviour: random move speed, highest (unverified) `[now?]`
    pub patrol_speed_max: f32,
    /// Combat behaviour: move speed in m/s (used unless both random ends are
    /// above 0) (unverified) `[now?]`
    pub combat_speed: f32,
    /// Combat behaviour: random move speed, lowest (unverified) `[now?]`
    pub combat_speed_min: f32,
    /// Combat behaviour: random move speed, highest (unverified) `[now?]`
    pub combat_speed_max: f32,
    /// Strafe behaviour: move speed in m/s (used unless both random ends are
    /// above 0) (unverified) `[now?]`
    pub strafe_speed: f32,
    /// Strafe behaviour: random move speed, lowest (unverified) `[now?]`
    pub strafe_speed_min: f32,
    /// Strafe behaviour: random move speed, highest (unverified) `[now?]`
    pub strafe_speed_max: f32,
    /// Retreat behaviour: move speed in m/s (used unless both random ends are
    /// above 0) (unverified) `[now?]`
    pub retreat_speed: f32,
    /// Retreat behaviour: random move speed, lowest (unverified) `[now?]`
    pub retreat_speed_min: f32,
    /// Retreat behaviour: random move speed, highest (unverified) `[now?]`
    pub retreat_speed_max: f32,
    /// Charge behaviour: move speed in m/s (used unless both random ends are
    /// above 0) (unverified) `[now?]`
    pub charge_speed: f32,
    /// Charge behaviour: random move speed, lowest (unverified) `[now?]`
    pub charge_speed_min: f32,
    /// Charge behaviour: random move speed, highest (unverified) `[now?]`
    pub charge_speed_max: f32,
    /// locomotion acceleration while charging (m/s^2) (unverified) `[now?]`
    pub charge_acceleration: f32,
    /// it keeps homing while the target is within this many degrees of its
    /// facing (unverified) `[now?]`
    pub charge_tracking_angle: f32,
}

unsafe impl Component for AiEnemy {
    type Raw = HfAiEnemy;

    const NAME: &'static str = "AiEnemyComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            patrol_speed: raw.patrol_speed,
            patrol_speed_min: raw.patrol_speed_min,
            patrol_speed_max: raw.patrol_speed_max,
            combat_speed: raw.combat_speed,
            combat_speed_min: raw.combat_speed_min,
            combat_speed_max: raw.combat_speed_max,
            strafe_speed: raw.strafe_speed,
            strafe_speed_min: raw.strafe_speed_min,
            strafe_speed_max: raw.strafe_speed_max,
            retreat_speed: raw.retreat_speed,
            retreat_speed_min: raw.retreat_speed_min,
            retreat_speed_max: raw.retreat_speed_max,
            charge_speed: raw.charge_speed,
            charge_speed_min: raw.charge_speed_min,
            charge_speed_max: raw.charge_speed_max,
            charge_acceleration: raw.charge_acceleration,
            charge_tracking_angle: raw.charge_tracking_angle,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.patrol_speed = self.patrol_speed;
        raw.patrol_speed_min = self.patrol_speed_min;
        raw.patrol_speed_max = self.patrol_speed_max;
        raw.combat_speed = self.combat_speed;
        raw.combat_speed_min = self.combat_speed_min;
        raw.combat_speed_max = self.combat_speed_max;
        raw.strafe_speed = self.strafe_speed;
        raw.strafe_speed_min = self.strafe_speed_min;
        raw.strafe_speed_max = self.strafe_speed_max;
        raw.retreat_speed = self.retreat_speed;
        raw.retreat_speed_min = self.retreat_speed_min;
        raw.retreat_speed_max = self.retreat_speed_max;
        raw.charge_speed = self.charge_speed;
        raw.charge_speed_min = self.charge_speed_min;
        raw.charge_speed_max = self.charge_speed_max;
        raw.charge_acceleration = self.charge_acceleration;
        raw.charge_tracking_angle = self.charge_tracking_angle;
    }
}

/// `LocomotionComponentData` (component 311, 4624-byte records): how an
/// enemy's legs move it: eight locomotion sets (animation speed bands,
/// turn animations), its acceleration and deceleration.
#[derive(Clone, Copy, Debug)]
pub struct Locomotion {
    /// acceleration (m/s^2; -1 the default) (unverified) `[respawn?]`
    pub acceleration: f32,
    /// deceleration (m/s^2; -1 the default) (unverified) `[respawn?]`
    pub deceleration: f32,
}

unsafe impl Component for Locomotion {
    type Raw = HfLocomotion;

    const NAME: &'static str = "LocomotionComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            acceleration: raw.acceleration,
            deceleration: raw.deceleration,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.acceleration = self.acceleration;
        raw.deceleration = self.deceleration;
    }
}

/// `StatusEffectReceiverComponentData` (component 307, 46600-byte
/// records): the statuses an entity takes: 8 zones of 33 susceptibility
/// entries (0xB0 each, packed up to the first type 0; zone 0 at +8) and 8
/// duration multipliers at +0xB5C8.
#[derive(Clone, Copy, Debug)]
pub struct StatusEffectReceiver {
    /// zone 0 entry 0: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_0_type: u32,
    /// zone 0 entry 0: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_0_min_buildup: f32,
    /// zone 0 entry 0: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_0_sure_buildup: f32,
    /// zone 0 entry 0: tick damage multiplier (unverified) `[now?]`
    pub entry_0_damage_multiplier: f32,
    /// zone 0 entry 1: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_1_type: u32,
    /// zone 0 entry 1: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_1_min_buildup: f32,
    /// zone 0 entry 1: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_1_sure_buildup: f32,
    /// zone 0 entry 1: tick damage multiplier (unverified) `[now?]`
    pub entry_1_damage_multiplier: f32,
    /// zone 0 entry 2: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_2_type: u32,
    /// zone 0 entry 2: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_2_min_buildup: f32,
    /// zone 0 entry 2: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_2_sure_buildup: f32,
    /// zone 0 entry 2: tick damage multiplier (unverified) `[now?]`
    pub entry_2_damage_multiplier: f32,
    /// zone 0 entry 3: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_3_type: u32,
    /// zone 0 entry 3: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_3_min_buildup: f32,
    /// zone 0 entry 3: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_3_sure_buildup: f32,
    /// zone 0 entry 3: tick damage multiplier (unverified) `[now?]`
    pub entry_3_damage_multiplier: f32,
    /// zone 0 entry 4: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_4_type: u32,
    /// zone 0 entry 4: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_4_min_buildup: f32,
    /// zone 0 entry 4: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_4_sure_buildup: f32,
    /// zone 0 entry 4: tick damage multiplier (unverified) `[now?]`
    pub entry_4_damage_multiplier: f32,
    /// zone 0 entry 5: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_5_type: u32,
    /// zone 0 entry 5: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_5_min_buildup: f32,
    /// zone 0 entry 5: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_5_sure_buildup: f32,
    /// zone 0 entry 5: tick damage multiplier (unverified) `[now?]`
    pub entry_5_damage_multiplier: f32,
    /// zone 0 entry 6: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_6_type: u32,
    /// zone 0 entry 6: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_6_min_buildup: f32,
    /// zone 0 entry 6: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_6_sure_buildup: f32,
    /// zone 0 entry 6: tick damage multiplier (unverified) `[now?]`
    pub entry_6_damage_multiplier: f32,
    /// zone 0 entry 7: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_7_type: u32,
    /// zone 0 entry 7: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_7_min_buildup: f32,
    /// zone 0 entry 7: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_7_sure_buildup: f32,
    /// zone 0 entry 7: tick damage multiplier (unverified) `[now?]`
    pub entry_7_damage_multiplier: f32,
    /// zone 0 entry 8: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_8_type: u32,
    /// zone 0 entry 8: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_8_min_buildup: f32,
    /// zone 0 entry 8: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_8_sure_buildup: f32,
    /// zone 0 entry 8: tick damage multiplier (unverified) `[now?]`
    pub entry_8_damage_multiplier: f32,
    /// zone 0 entry 9: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_9_type: u32,
    /// zone 0 entry 9: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_9_min_buildup: f32,
    /// zone 0 entry 9: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_9_sure_buildup: f32,
    /// zone 0 entry 9: tick damage multiplier (unverified) `[now?]`
    pub entry_9_damage_multiplier: f32,
    /// zone 0 entry 10: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_10_type: u32,
    /// zone 0 entry 10: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_10_min_buildup: f32,
    /// zone 0 entry 10: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_10_sure_buildup: f32,
    /// zone 0 entry 10: tick damage multiplier (unverified) `[now?]`
    pub entry_10_damage_multiplier: f32,
    /// zone 0 entry 11: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_11_type: u32,
    /// zone 0 entry 11: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_11_min_buildup: f32,
    /// zone 0 entry 11: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_11_sure_buildup: f32,
    /// zone 0 entry 11: tick damage multiplier (unverified) `[now?]`
    pub entry_11_damage_multiplier: f32,
    /// zone 0 entry 12: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_12_type: u32,
    /// zone 0 entry 12: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_12_min_buildup: f32,
    /// zone 0 entry 12: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_12_sure_buildup: f32,
    /// zone 0 entry 12: tick damage multiplier (unverified) `[now?]`
    pub entry_12_damage_multiplier: f32,
    /// zone 0 entry 13: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_13_type: u32,
    /// zone 0 entry 13: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_13_min_buildup: f32,
    /// zone 0 entry 13: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_13_sure_buildup: f32,
    /// zone 0 entry 13: tick damage multiplier (unverified) `[now?]`
    pub entry_13_damage_multiplier: f32,
    /// zone 0 entry 14: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_14_type: u32,
    /// zone 0 entry 14: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_14_min_buildup: f32,
    /// zone 0 entry 14: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_14_sure_buildup: f32,
    /// zone 0 entry 14: tick damage multiplier (unverified) `[now?]`
    pub entry_14_damage_multiplier: f32,
    /// zone 0 entry 15: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_15_type: u32,
    /// zone 0 entry 15: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_15_min_buildup: f32,
    /// zone 0 entry 15: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_15_sure_buildup: f32,
    /// zone 0 entry 15: tick damage multiplier (unverified) `[now?]`
    pub entry_15_damage_multiplier: f32,
    /// zone 0 entry 16: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_16_type: u32,
    /// zone 0 entry 16: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_16_min_buildup: f32,
    /// zone 0 entry 16: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_16_sure_buildup: f32,
    /// zone 0 entry 16: tick damage multiplier (unverified) `[now?]`
    pub entry_16_damage_multiplier: f32,
    /// zone 0 entry 17: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_17_type: u32,
    /// zone 0 entry 17: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_17_min_buildup: f32,
    /// zone 0 entry 17: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_17_sure_buildup: f32,
    /// zone 0 entry 17: tick damage multiplier (unverified) `[now?]`
    pub entry_17_damage_multiplier: f32,
    /// zone 0 entry 18: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_18_type: u32,
    /// zone 0 entry 18: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_18_min_buildup: f32,
    /// zone 0 entry 18: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_18_sure_buildup: f32,
    /// zone 0 entry 18: tick damage multiplier (unverified) `[now?]`
    pub entry_18_damage_multiplier: f32,
    /// zone 0 entry 19: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_19_type: u32,
    /// zone 0 entry 19: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_19_min_buildup: f32,
    /// zone 0 entry 19: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_19_sure_buildup: f32,
    /// zone 0 entry 19: tick damage multiplier (unverified) `[now?]`
    pub entry_19_damage_multiplier: f32,
    /// zone 0 entry 20: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_20_type: u32,
    /// zone 0 entry 20: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_20_min_buildup: f32,
    /// zone 0 entry 20: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_20_sure_buildup: f32,
    /// zone 0 entry 20: tick damage multiplier (unverified) `[now?]`
    pub entry_20_damage_multiplier: f32,
    /// zone 0 entry 21: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_21_type: u32,
    /// zone 0 entry 21: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_21_min_buildup: f32,
    /// zone 0 entry 21: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_21_sure_buildup: f32,
    /// zone 0 entry 21: tick damage multiplier (unverified) `[now?]`
    pub entry_21_damage_multiplier: f32,
    /// zone 0 entry 22: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_22_type: u32,
    /// zone 0 entry 22: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_22_min_buildup: f32,
    /// zone 0 entry 22: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_22_sure_buildup: f32,
    /// zone 0 entry 22: tick damage multiplier (unverified) `[now?]`
    pub entry_22_damage_multiplier: f32,
    /// zone 0 entry 23: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_23_type: u32,
    /// zone 0 entry 23: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_23_min_buildup: f32,
    /// zone 0 entry 23: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_23_sure_buildup: f32,
    /// zone 0 entry 23: tick damage multiplier (unverified) `[now?]`
    pub entry_23_damage_multiplier: f32,
    /// zone 0 entry 24: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_24_type: u32,
    /// zone 0 entry 24: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_24_min_buildup: f32,
    /// zone 0 entry 24: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_24_sure_buildup: f32,
    /// zone 0 entry 24: tick damage multiplier (unverified) `[now?]`
    pub entry_24_damage_multiplier: f32,
    /// zone 0 entry 25: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_25_type: u32,
    /// zone 0 entry 25: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_25_min_buildup: f32,
    /// zone 0 entry 25: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_25_sure_buildup: f32,
    /// zone 0 entry 25: tick damage multiplier (unverified) `[now?]`
    pub entry_25_damage_multiplier: f32,
    /// zone 0 entry 26: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_26_type: u32,
    /// zone 0 entry 26: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_26_min_buildup: f32,
    /// zone 0 entry 26: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_26_sure_buildup: f32,
    /// zone 0 entry 26: tick damage multiplier (unverified) `[now?]`
    pub entry_26_damage_multiplier: f32,
    /// zone 0 entry 27: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_27_type: u32,
    /// zone 0 entry 27: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_27_min_buildup: f32,
    /// zone 0 entry 27: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_27_sure_buildup: f32,
    /// zone 0 entry 27: tick damage multiplier (unverified) `[now?]`
    pub entry_27_damage_multiplier: f32,
    /// zone 0 entry 28: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_28_type: u32,
    /// zone 0 entry 28: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_28_min_buildup: f32,
    /// zone 0 entry 28: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_28_sure_buildup: f32,
    /// zone 0 entry 28: tick damage multiplier (unverified) `[now?]`
    pub entry_28_damage_multiplier: f32,
    /// zone 0 entry 29: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_29_type: u32,
    /// zone 0 entry 29: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_29_min_buildup: f32,
    /// zone 0 entry 29: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_29_sure_buildup: f32,
    /// zone 0 entry 29: tick damage multiplier (unverified) `[now?]`
    pub entry_29_damage_multiplier: f32,
    /// zone 0 entry 30: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_30_type: u32,
    /// zone 0 entry 30: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_30_min_buildup: f32,
    /// zone 0 entry 30: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_30_sure_buildup: f32,
    /// zone 0 entry 30: tick damage multiplier (unverified) `[now?]`
    pub entry_30_damage_multiplier: f32,
    /// zone 0 entry 31: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_31_type: u32,
    /// zone 0 entry 31: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_31_min_buildup: f32,
    /// zone 0 entry 31: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_31_sure_buildup: f32,
    /// zone 0 entry 31: tick damage multiplier (unverified) `[now?]`
    pub entry_31_damage_multiplier: f32,
    /// zone 0 entry 32: susceptibility type (0 ends the list) (unverified)
    /// `[respawn?]`
    pub entry_32_type: u32,
    /// zone 0 entry 32: buildup below which it never applies (unverified)
    /// `[now?]`
    pub entry_32_min_buildup: f32,
    /// zone 0 entry 32: chance to apply = buildup / this (unverified) `[now?]`
    pub entry_32_sure_buildup: f32,
    /// zone 0 entry 32: tick damage multiplier (unverified) `[now?]`
    pub entry_32_damage_multiplier: f32,
    /// duration multiplier 0: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_0_type: u32,
    /// duration multiplier 0 (0 or less is ignored) (unverified) `[now?]`
    pub duration_0_multiplier: f32,
    /// duration multiplier 1: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_1_type: u32,
    /// duration multiplier 1 (0 or less is ignored) (unverified) `[now?]`
    pub duration_1_multiplier: f32,
    /// duration multiplier 2: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_2_type: u32,
    /// duration multiplier 2 (0 or less is ignored) (unverified) `[now?]`
    pub duration_2_multiplier: f32,
    /// duration multiplier 3: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_3_type: u32,
    /// duration multiplier 3 (0 or less is ignored) (unverified) `[now?]`
    pub duration_3_multiplier: f32,
    /// duration multiplier 4: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_4_type: u32,
    /// duration multiplier 4 (0 or less is ignored) (unverified) `[now?]`
    pub duration_4_multiplier: f32,
    /// duration multiplier 5: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_5_type: u32,
    /// duration multiplier 5 (0 or less is ignored) (unverified) `[now?]`
    pub duration_5_multiplier: f32,
    /// duration multiplier 6: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_6_type: u32,
    /// duration multiplier 6 (0 or less is ignored) (unverified) `[now?]`
    pub duration_6_multiplier: f32,
    /// duration multiplier 7: susceptibility type (0 ends the list)
    /// (unverified) `[now?]`
    pub duration_7_type: u32,
    /// duration multiplier 7 (0 or less is ignored) (unverified) `[now?]`
    pub duration_7_multiplier: f32,
}

unsafe impl Component for StatusEffectReceiver {
    type Raw = HfStatusEffectReceiver;

    const NAME: &'static str = "StatusEffectReceiverComponentData";

    fn from_raw(raw: &Self::Raw) -> Self {
        Self {
            entry_0_type: raw.entry_0_type,
            entry_0_min_buildup: raw.entry_0_min_buildup,
            entry_0_sure_buildup: raw.entry_0_sure_buildup,
            entry_0_damage_multiplier: raw.entry_0_damage_multiplier,
            entry_1_type: raw.entry_1_type,
            entry_1_min_buildup: raw.entry_1_min_buildup,
            entry_1_sure_buildup: raw.entry_1_sure_buildup,
            entry_1_damage_multiplier: raw.entry_1_damage_multiplier,
            entry_2_type: raw.entry_2_type,
            entry_2_min_buildup: raw.entry_2_min_buildup,
            entry_2_sure_buildup: raw.entry_2_sure_buildup,
            entry_2_damage_multiplier: raw.entry_2_damage_multiplier,
            entry_3_type: raw.entry_3_type,
            entry_3_min_buildup: raw.entry_3_min_buildup,
            entry_3_sure_buildup: raw.entry_3_sure_buildup,
            entry_3_damage_multiplier: raw.entry_3_damage_multiplier,
            entry_4_type: raw.entry_4_type,
            entry_4_min_buildup: raw.entry_4_min_buildup,
            entry_4_sure_buildup: raw.entry_4_sure_buildup,
            entry_4_damage_multiplier: raw.entry_4_damage_multiplier,
            entry_5_type: raw.entry_5_type,
            entry_5_min_buildup: raw.entry_5_min_buildup,
            entry_5_sure_buildup: raw.entry_5_sure_buildup,
            entry_5_damage_multiplier: raw.entry_5_damage_multiplier,
            entry_6_type: raw.entry_6_type,
            entry_6_min_buildup: raw.entry_6_min_buildup,
            entry_6_sure_buildup: raw.entry_6_sure_buildup,
            entry_6_damage_multiplier: raw.entry_6_damage_multiplier,
            entry_7_type: raw.entry_7_type,
            entry_7_min_buildup: raw.entry_7_min_buildup,
            entry_7_sure_buildup: raw.entry_7_sure_buildup,
            entry_7_damage_multiplier: raw.entry_7_damage_multiplier,
            entry_8_type: raw.entry_8_type,
            entry_8_min_buildup: raw.entry_8_min_buildup,
            entry_8_sure_buildup: raw.entry_8_sure_buildup,
            entry_8_damage_multiplier: raw.entry_8_damage_multiplier,
            entry_9_type: raw.entry_9_type,
            entry_9_min_buildup: raw.entry_9_min_buildup,
            entry_9_sure_buildup: raw.entry_9_sure_buildup,
            entry_9_damage_multiplier: raw.entry_9_damage_multiplier,
            entry_10_type: raw.entry_10_type,
            entry_10_min_buildup: raw.entry_10_min_buildup,
            entry_10_sure_buildup: raw.entry_10_sure_buildup,
            entry_10_damage_multiplier: raw.entry_10_damage_multiplier,
            entry_11_type: raw.entry_11_type,
            entry_11_min_buildup: raw.entry_11_min_buildup,
            entry_11_sure_buildup: raw.entry_11_sure_buildup,
            entry_11_damage_multiplier: raw.entry_11_damage_multiplier,
            entry_12_type: raw.entry_12_type,
            entry_12_min_buildup: raw.entry_12_min_buildup,
            entry_12_sure_buildup: raw.entry_12_sure_buildup,
            entry_12_damage_multiplier: raw.entry_12_damage_multiplier,
            entry_13_type: raw.entry_13_type,
            entry_13_min_buildup: raw.entry_13_min_buildup,
            entry_13_sure_buildup: raw.entry_13_sure_buildup,
            entry_13_damage_multiplier: raw.entry_13_damage_multiplier,
            entry_14_type: raw.entry_14_type,
            entry_14_min_buildup: raw.entry_14_min_buildup,
            entry_14_sure_buildup: raw.entry_14_sure_buildup,
            entry_14_damage_multiplier: raw.entry_14_damage_multiplier,
            entry_15_type: raw.entry_15_type,
            entry_15_min_buildup: raw.entry_15_min_buildup,
            entry_15_sure_buildup: raw.entry_15_sure_buildup,
            entry_15_damage_multiplier: raw.entry_15_damage_multiplier,
            entry_16_type: raw.entry_16_type,
            entry_16_min_buildup: raw.entry_16_min_buildup,
            entry_16_sure_buildup: raw.entry_16_sure_buildup,
            entry_16_damage_multiplier: raw.entry_16_damage_multiplier,
            entry_17_type: raw.entry_17_type,
            entry_17_min_buildup: raw.entry_17_min_buildup,
            entry_17_sure_buildup: raw.entry_17_sure_buildup,
            entry_17_damage_multiplier: raw.entry_17_damage_multiplier,
            entry_18_type: raw.entry_18_type,
            entry_18_min_buildup: raw.entry_18_min_buildup,
            entry_18_sure_buildup: raw.entry_18_sure_buildup,
            entry_18_damage_multiplier: raw.entry_18_damage_multiplier,
            entry_19_type: raw.entry_19_type,
            entry_19_min_buildup: raw.entry_19_min_buildup,
            entry_19_sure_buildup: raw.entry_19_sure_buildup,
            entry_19_damage_multiplier: raw.entry_19_damage_multiplier,
            entry_20_type: raw.entry_20_type,
            entry_20_min_buildup: raw.entry_20_min_buildup,
            entry_20_sure_buildup: raw.entry_20_sure_buildup,
            entry_20_damage_multiplier: raw.entry_20_damage_multiplier,
            entry_21_type: raw.entry_21_type,
            entry_21_min_buildup: raw.entry_21_min_buildup,
            entry_21_sure_buildup: raw.entry_21_sure_buildup,
            entry_21_damage_multiplier: raw.entry_21_damage_multiplier,
            entry_22_type: raw.entry_22_type,
            entry_22_min_buildup: raw.entry_22_min_buildup,
            entry_22_sure_buildup: raw.entry_22_sure_buildup,
            entry_22_damage_multiplier: raw.entry_22_damage_multiplier,
            entry_23_type: raw.entry_23_type,
            entry_23_min_buildup: raw.entry_23_min_buildup,
            entry_23_sure_buildup: raw.entry_23_sure_buildup,
            entry_23_damage_multiplier: raw.entry_23_damage_multiplier,
            entry_24_type: raw.entry_24_type,
            entry_24_min_buildup: raw.entry_24_min_buildup,
            entry_24_sure_buildup: raw.entry_24_sure_buildup,
            entry_24_damage_multiplier: raw.entry_24_damage_multiplier,
            entry_25_type: raw.entry_25_type,
            entry_25_min_buildup: raw.entry_25_min_buildup,
            entry_25_sure_buildup: raw.entry_25_sure_buildup,
            entry_25_damage_multiplier: raw.entry_25_damage_multiplier,
            entry_26_type: raw.entry_26_type,
            entry_26_min_buildup: raw.entry_26_min_buildup,
            entry_26_sure_buildup: raw.entry_26_sure_buildup,
            entry_26_damage_multiplier: raw.entry_26_damage_multiplier,
            entry_27_type: raw.entry_27_type,
            entry_27_min_buildup: raw.entry_27_min_buildup,
            entry_27_sure_buildup: raw.entry_27_sure_buildup,
            entry_27_damage_multiplier: raw.entry_27_damage_multiplier,
            entry_28_type: raw.entry_28_type,
            entry_28_min_buildup: raw.entry_28_min_buildup,
            entry_28_sure_buildup: raw.entry_28_sure_buildup,
            entry_28_damage_multiplier: raw.entry_28_damage_multiplier,
            entry_29_type: raw.entry_29_type,
            entry_29_min_buildup: raw.entry_29_min_buildup,
            entry_29_sure_buildup: raw.entry_29_sure_buildup,
            entry_29_damage_multiplier: raw.entry_29_damage_multiplier,
            entry_30_type: raw.entry_30_type,
            entry_30_min_buildup: raw.entry_30_min_buildup,
            entry_30_sure_buildup: raw.entry_30_sure_buildup,
            entry_30_damage_multiplier: raw.entry_30_damage_multiplier,
            entry_31_type: raw.entry_31_type,
            entry_31_min_buildup: raw.entry_31_min_buildup,
            entry_31_sure_buildup: raw.entry_31_sure_buildup,
            entry_31_damage_multiplier: raw.entry_31_damage_multiplier,
            entry_32_type: raw.entry_32_type,
            entry_32_min_buildup: raw.entry_32_min_buildup,
            entry_32_sure_buildup: raw.entry_32_sure_buildup,
            entry_32_damage_multiplier: raw.entry_32_damage_multiplier,
            duration_0_type: raw.duration_0_type,
            duration_0_multiplier: raw.duration_0_multiplier,
            duration_1_type: raw.duration_1_type,
            duration_1_multiplier: raw.duration_1_multiplier,
            duration_2_type: raw.duration_2_type,
            duration_2_multiplier: raw.duration_2_multiplier,
            duration_3_type: raw.duration_3_type,
            duration_3_multiplier: raw.duration_3_multiplier,
            duration_4_type: raw.duration_4_type,
            duration_4_multiplier: raw.duration_4_multiplier,
            duration_5_type: raw.duration_5_type,
            duration_5_multiplier: raw.duration_5_multiplier,
            duration_6_type: raw.duration_6_type,
            duration_6_multiplier: raw.duration_6_multiplier,
            duration_7_type: raw.duration_7_type,
            duration_7_multiplier: raw.duration_7_multiplier,
        }
    }

    fn write_to(&self, raw: &mut Self::Raw) {
        raw.entry_0_type = self.entry_0_type;
        raw.entry_0_min_buildup = self.entry_0_min_buildup;
        raw.entry_0_sure_buildup = self.entry_0_sure_buildup;
        raw.entry_0_damage_multiplier = self.entry_0_damage_multiplier;
        raw.entry_1_type = self.entry_1_type;
        raw.entry_1_min_buildup = self.entry_1_min_buildup;
        raw.entry_1_sure_buildup = self.entry_1_sure_buildup;
        raw.entry_1_damage_multiplier = self.entry_1_damage_multiplier;
        raw.entry_2_type = self.entry_2_type;
        raw.entry_2_min_buildup = self.entry_2_min_buildup;
        raw.entry_2_sure_buildup = self.entry_2_sure_buildup;
        raw.entry_2_damage_multiplier = self.entry_2_damage_multiplier;
        raw.entry_3_type = self.entry_3_type;
        raw.entry_3_min_buildup = self.entry_3_min_buildup;
        raw.entry_3_sure_buildup = self.entry_3_sure_buildup;
        raw.entry_3_damage_multiplier = self.entry_3_damage_multiplier;
        raw.entry_4_type = self.entry_4_type;
        raw.entry_4_min_buildup = self.entry_4_min_buildup;
        raw.entry_4_sure_buildup = self.entry_4_sure_buildup;
        raw.entry_4_damage_multiplier = self.entry_4_damage_multiplier;
        raw.entry_5_type = self.entry_5_type;
        raw.entry_5_min_buildup = self.entry_5_min_buildup;
        raw.entry_5_sure_buildup = self.entry_5_sure_buildup;
        raw.entry_5_damage_multiplier = self.entry_5_damage_multiplier;
        raw.entry_6_type = self.entry_6_type;
        raw.entry_6_min_buildup = self.entry_6_min_buildup;
        raw.entry_6_sure_buildup = self.entry_6_sure_buildup;
        raw.entry_6_damage_multiplier = self.entry_6_damage_multiplier;
        raw.entry_7_type = self.entry_7_type;
        raw.entry_7_min_buildup = self.entry_7_min_buildup;
        raw.entry_7_sure_buildup = self.entry_7_sure_buildup;
        raw.entry_7_damage_multiplier = self.entry_7_damage_multiplier;
        raw.entry_8_type = self.entry_8_type;
        raw.entry_8_min_buildup = self.entry_8_min_buildup;
        raw.entry_8_sure_buildup = self.entry_8_sure_buildup;
        raw.entry_8_damage_multiplier = self.entry_8_damage_multiplier;
        raw.entry_9_type = self.entry_9_type;
        raw.entry_9_min_buildup = self.entry_9_min_buildup;
        raw.entry_9_sure_buildup = self.entry_9_sure_buildup;
        raw.entry_9_damage_multiplier = self.entry_9_damage_multiplier;
        raw.entry_10_type = self.entry_10_type;
        raw.entry_10_min_buildup = self.entry_10_min_buildup;
        raw.entry_10_sure_buildup = self.entry_10_sure_buildup;
        raw.entry_10_damage_multiplier = self.entry_10_damage_multiplier;
        raw.entry_11_type = self.entry_11_type;
        raw.entry_11_min_buildup = self.entry_11_min_buildup;
        raw.entry_11_sure_buildup = self.entry_11_sure_buildup;
        raw.entry_11_damage_multiplier = self.entry_11_damage_multiplier;
        raw.entry_12_type = self.entry_12_type;
        raw.entry_12_min_buildup = self.entry_12_min_buildup;
        raw.entry_12_sure_buildup = self.entry_12_sure_buildup;
        raw.entry_12_damage_multiplier = self.entry_12_damage_multiplier;
        raw.entry_13_type = self.entry_13_type;
        raw.entry_13_min_buildup = self.entry_13_min_buildup;
        raw.entry_13_sure_buildup = self.entry_13_sure_buildup;
        raw.entry_13_damage_multiplier = self.entry_13_damage_multiplier;
        raw.entry_14_type = self.entry_14_type;
        raw.entry_14_min_buildup = self.entry_14_min_buildup;
        raw.entry_14_sure_buildup = self.entry_14_sure_buildup;
        raw.entry_14_damage_multiplier = self.entry_14_damage_multiplier;
        raw.entry_15_type = self.entry_15_type;
        raw.entry_15_min_buildup = self.entry_15_min_buildup;
        raw.entry_15_sure_buildup = self.entry_15_sure_buildup;
        raw.entry_15_damage_multiplier = self.entry_15_damage_multiplier;
        raw.entry_16_type = self.entry_16_type;
        raw.entry_16_min_buildup = self.entry_16_min_buildup;
        raw.entry_16_sure_buildup = self.entry_16_sure_buildup;
        raw.entry_16_damage_multiplier = self.entry_16_damage_multiplier;
        raw.entry_17_type = self.entry_17_type;
        raw.entry_17_min_buildup = self.entry_17_min_buildup;
        raw.entry_17_sure_buildup = self.entry_17_sure_buildup;
        raw.entry_17_damage_multiplier = self.entry_17_damage_multiplier;
        raw.entry_18_type = self.entry_18_type;
        raw.entry_18_min_buildup = self.entry_18_min_buildup;
        raw.entry_18_sure_buildup = self.entry_18_sure_buildup;
        raw.entry_18_damage_multiplier = self.entry_18_damage_multiplier;
        raw.entry_19_type = self.entry_19_type;
        raw.entry_19_min_buildup = self.entry_19_min_buildup;
        raw.entry_19_sure_buildup = self.entry_19_sure_buildup;
        raw.entry_19_damage_multiplier = self.entry_19_damage_multiplier;
        raw.entry_20_type = self.entry_20_type;
        raw.entry_20_min_buildup = self.entry_20_min_buildup;
        raw.entry_20_sure_buildup = self.entry_20_sure_buildup;
        raw.entry_20_damage_multiplier = self.entry_20_damage_multiplier;
        raw.entry_21_type = self.entry_21_type;
        raw.entry_21_min_buildup = self.entry_21_min_buildup;
        raw.entry_21_sure_buildup = self.entry_21_sure_buildup;
        raw.entry_21_damage_multiplier = self.entry_21_damage_multiplier;
        raw.entry_22_type = self.entry_22_type;
        raw.entry_22_min_buildup = self.entry_22_min_buildup;
        raw.entry_22_sure_buildup = self.entry_22_sure_buildup;
        raw.entry_22_damage_multiplier = self.entry_22_damage_multiplier;
        raw.entry_23_type = self.entry_23_type;
        raw.entry_23_min_buildup = self.entry_23_min_buildup;
        raw.entry_23_sure_buildup = self.entry_23_sure_buildup;
        raw.entry_23_damage_multiplier = self.entry_23_damage_multiplier;
        raw.entry_24_type = self.entry_24_type;
        raw.entry_24_min_buildup = self.entry_24_min_buildup;
        raw.entry_24_sure_buildup = self.entry_24_sure_buildup;
        raw.entry_24_damage_multiplier = self.entry_24_damage_multiplier;
        raw.entry_25_type = self.entry_25_type;
        raw.entry_25_min_buildup = self.entry_25_min_buildup;
        raw.entry_25_sure_buildup = self.entry_25_sure_buildup;
        raw.entry_25_damage_multiplier = self.entry_25_damage_multiplier;
        raw.entry_26_type = self.entry_26_type;
        raw.entry_26_min_buildup = self.entry_26_min_buildup;
        raw.entry_26_sure_buildup = self.entry_26_sure_buildup;
        raw.entry_26_damage_multiplier = self.entry_26_damage_multiplier;
        raw.entry_27_type = self.entry_27_type;
        raw.entry_27_min_buildup = self.entry_27_min_buildup;
        raw.entry_27_sure_buildup = self.entry_27_sure_buildup;
        raw.entry_27_damage_multiplier = self.entry_27_damage_multiplier;
        raw.entry_28_type = self.entry_28_type;
        raw.entry_28_min_buildup = self.entry_28_min_buildup;
        raw.entry_28_sure_buildup = self.entry_28_sure_buildup;
        raw.entry_28_damage_multiplier = self.entry_28_damage_multiplier;
        raw.entry_29_type = self.entry_29_type;
        raw.entry_29_min_buildup = self.entry_29_min_buildup;
        raw.entry_29_sure_buildup = self.entry_29_sure_buildup;
        raw.entry_29_damage_multiplier = self.entry_29_damage_multiplier;
        raw.entry_30_type = self.entry_30_type;
        raw.entry_30_min_buildup = self.entry_30_min_buildup;
        raw.entry_30_sure_buildup = self.entry_30_sure_buildup;
        raw.entry_30_damage_multiplier = self.entry_30_damage_multiplier;
        raw.entry_31_type = self.entry_31_type;
        raw.entry_31_min_buildup = self.entry_31_min_buildup;
        raw.entry_31_sure_buildup = self.entry_31_sure_buildup;
        raw.entry_31_damage_multiplier = self.entry_31_damage_multiplier;
        raw.entry_32_type = self.entry_32_type;
        raw.entry_32_min_buildup = self.entry_32_min_buildup;
        raw.entry_32_sure_buildup = self.entry_32_sure_buildup;
        raw.entry_32_damage_multiplier = self.entry_32_damage_multiplier;
        raw.duration_0_type = self.duration_0_type;
        raw.duration_0_multiplier = self.duration_0_multiplier;
        raw.duration_1_type = self.duration_1_type;
        raw.duration_1_multiplier = self.duration_1_multiplier;
        raw.duration_2_type = self.duration_2_type;
        raw.duration_2_multiplier = self.duration_2_multiplier;
        raw.duration_3_type = self.duration_3_type;
        raw.duration_3_multiplier = self.duration_3_multiplier;
        raw.duration_4_type = self.duration_4_type;
        raw.duration_4_multiplier = self.duration_4_multiplier;
        raw.duration_5_type = self.duration_5_type;
        raw.duration_5_multiplier = self.duration_5_multiplier;
        raw.duration_6_type = self.duration_6_type;
        raw.duration_6_multiplier = self.duration_6_multiplier;
        raw.duration_7_type = self.duration_7_type;
        raw.duration_7_multiplier = self.duration_7_multiplier;
    }
}

/// An entity's component record, as [`HellForgeApi::component_mut`] lends it.
///
/// Its edits are written back into the loader's record when it drops, leaving
/// the record's padding as it is.
pub struct ComponentMut<'a, T: Component> {
    value: T,
    record: &'a mut T::Raw,
}

impl<T: Component> Deref for ComponentMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: Component> DerefMut for ComponentMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T: Component> Drop for ComponentMut<'_, T> {
    fn drop(&mut self) {
        self.value.write_to(&mut *self.record);
    }
}

impl HellForgeApi {
    /// An entity's own record of component `T`, after
    /// `HF_EVENT_ENTITIES_READY`.
    ///
    /// Returns a copy of the record's named fields: `None` when the entity does
    /// not own the record, owns several, the loader is older than SDK 6, or its
    /// layout is unknown.
    pub fn component<T: Component>(&self, entity: HfRef) -> Option<T> {
        let record = self.record(entity, T::NAME, T::LAYOUT, size_of::<T::Raw>() as u32)?;

        Some(T::from_raw(unsafe { &*record.cast::<T::Raw>() }))
    }

    /// An entity's own record of component `T`, for writing.
    ///
    /// The returned guard's fields are written back into the loader's record
    /// when it drops.
    ///
    /// # Safety
    /// Only write the record of an entity a mod added: its records are
    /// writable. A vanilla entity's record is the game's read-only data, and
    /// writing through it crashes the game. The caller must also make sure no
    /// other reference or game code touches the record at the same time, and
    /// must call on the game thread. The guard must not outlive that update:
    /// it writes every named field back when it drops.
    pub unsafe fn component_mut<T: Component>(&self, entity: HfRef) -> Option<ComponentMut<'_, T>> {
        let record = self.record(entity, T::NAME, T::LAYOUT, size_of::<T::Raw>() as u32)?;
        let record = unsafe { &mut *record.cast::<T::Raw>() };

        Some(ComponentMut {
            value: T::from_raw(record),
            record,
        })
    }

    /// The record of component `T` that `resource` owns, after
    /// `HF_EVENT_ENTITIES_READY`.
    ///
    /// This is [`component_record`](Self::component_record) with the type
    /// applied: it returns a copy of the record's named fields and its stride,
    /// or `None` when the resource owns no such record, owns several, or shares
    /// it with another entity.
    ///
    /// Unlike [`component`](Self::component), this lookup has no layout or size
    /// check, so `T` must match the record the resource actually owns.
    pub fn shared_component<T: Component>(&self, resource: u64) -> Option<(T, u32)> {
        let (address, stride) = self.component_record(T::NAME, resource)?;

        Some((T::from_raw(unsafe { &*(address as *const T::Raw) }), stride))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_raw_layouts_still_match_the_header() {
        assert_eq!(size_of::<HfSprayWeapon>(), 224);
        assert_eq!(std::mem::offset_of!(HfSprayWeapon, link_radius), 16);
        assert_eq!(std::mem::offset_of!(HfSprayWeapon, projectile), 196);
        assert_eq!(std::mem::offset_of!(HfSprayWeapon, damage), 200);
    }

    #[test]
    fn every_component_is_mirrored() {
        assert_eq!(SprayWeapon::NAME, "SprayWeaponComponentData");
        assert_eq!(Health::NAME, "HealthComponentData");
        assert_eq!(Tag::NAME, "TagComponentData");
        assert_eq!(AiEnemy::NAME, "AiEnemyComponentData");
        assert_eq!(Locomotion::NAME, "LocomotionComponentData");
        assert_eq!(
            StatusEffectReceiver::NAME,
            "StatusEffectReceiverComponentData"
        );
    }

    #[test]
    fn a_copy_reads_the_named_fields() {
        let mut raw: HfSprayWeapon = unsafe { std::mem::zeroed() };
        raw.link_radius = 1.5;
        raw.projectile = 7;
        raw.damage = 9;

        let spray = SprayWeapon::from_raw(&raw);
        assert_eq!(spray.link_radius, 1.5);
        assert_eq!(spray.projectile, 7);
        assert_eq!(spray.damage, 9);
    }

    #[test]
    fn an_array_field_round_trips() {
        let mut raw: HfTag = unsafe { std::mem::zeroed() };
        raw.tags[0] = 11;
        raw.tags[63] = 12;
        raw.on_destroyed_tags[3] = 13;

        let mut tag = Tag::from_raw(&raw);
        assert_eq!(tag.tags[0], 11);
        assert_eq!(tag.tags[63], 12);
        assert_eq!(tag.on_destroyed_tags[3], 13);

        tag.tags[1] = 14;
        tag.write_to(&mut raw);
        let second = raw.tags[1];
        assert_eq!(second, 14);
    }

    #[test]
    fn writing_back_leaves_the_padding_alone() {
        let mut raw: HfSprayWeapon = unsafe { std::mem::zeroed() };
        raw._unknown_14 = [0xAB; 176];

        let mut spray = SprayWeapon::from_raw(&raw);
        spray.damage = 42;
        spray.write_to(&mut raw);

        let damage = raw.damage;
        let padding = raw._unknown_14;
        assert_eq!(damage, 42);
        assert_eq!(padding, [0xAB; 176]);
    }

    #[test]
    fn the_guard_writes_its_edits_back() {
        let mut raw: HfSprayWeapon = unsafe { std::mem::zeroed() };
        {
            let mut guard = ComponentMut {
                value: SprayWeapon::from_raw(&raw),
                record: &mut raw,
            };
            guard.damage = 3;
        }

        let damage = raw.damage;
        assert_eq!(damage, 3);
    }
}
