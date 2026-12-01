// Gameplay actions: healing, damage, statuses, movement, explosions, shots and
// the transport Pelican.

#![allow(dead_code)]

use super::HellForgeApi;
use crate::rust_ffi::{HfHoming, HfLimbState, HfPelicanCall, HfShotRule};
use std::mem::size_of;

/// A Helldiver's limb now (`limb_state`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimbState {
    /// The limb's health.
    pub health: i32,
    /// Its maximum health.
    pub max_health: i32,
    /// `1` when the limb is injured.
    pub injured: u32,
}

impl LimbState {
    fn from_raw(raw: &HfLimbState) -> Self {
        LimbState {
            health: raw.health,
            max_health: raw.max_health,
            injured: raw.injured,
        }
    }
}

/// A transport Pelican called in (`spawn_pelican`).
///
/// It flies in from the approach point, hovers over the position and leaves
/// after [`hover_seconds`](Self::hover_seconds) once released (0: at once).
/// Host; solo for the hover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PelicanCall {
    /// Where it hovers.
    pub position: [f32; 3],
    /// How long it hovers after release, 0 .. 120.
    pub hover_seconds: f32,
    /// How far back it starts; 0 is 250 m.
    pub approach_distance: f32,
    /// How high it starts; 0 is 80 m.
    pub approach_height: f32,
    /// Its heading (x, y); `[0, 0]` is from the local Helldiver towards the
    /// position.
    pub facing: [f32; 2],
}

impl PelicanCall {
    /// A call hovering over `position`.
    pub fn new(position: [f32; 3]) -> Self {
        PelicanCall {
            position,
            hover_seconds: 0.0,
            approach_distance: 0.0,
            approach_height: 0.0,
            facing: [0.0, 0.0],
        }
    }

    /// How long it hovers after release, 0 .. 120.
    pub fn hover_seconds(mut self, seconds: f32) -> Self {
        self.hover_seconds = seconds;
        self
    }

    /// How far back it starts; 0 is 250 m.
    pub fn approach_distance(mut self, metres: f32) -> Self {
        self.approach_distance = metres;
        self
    }

    /// How high it starts; 0 is 80 m.
    pub fn approach_height(mut self, metres: f32) -> Self {
        self.approach_height = metres;
        self
    }

    /// Its heading (x, y); `[0, 0]` is from the local Helldiver towards the
    /// position.
    pub fn facing(mut self, facing: [f32; 2]) -> Self {
        self.facing = facing;
        self
    }

    fn raw(&self) -> HfPelicanCall {
        HfPelicanCall {
            size: size_of::<HfPelicanCall>() as u32,
            position: self.position,
            hover_seconds: self.hover_seconds,
            approach_distance: self.approach_distance,
            approach_height: self.approach_height,
            facing: self.facing,
        }
    }
}

/// A shot rule (`modify_shots`): this machine's player's own shots of one
/// projectile type, fired by the listed weapons.
///
/// Each shot is changed once, as it leaves; other weapons firing the same
/// projectile stay as they are. Without `HF_SHOT_MULTIPLAYER` only in a solo
/// game.
#[derive(Clone, Debug, PartialEq)]
pub struct ShotRule {
    /// Its `ProjectileSettings` type.
    pub projectile: u32,
    /// The weapons (entity resources); empty means any of the player's.
    pub sources: Vec<u64>,
    /// Damage multiplier, 1 for unchanged (0.01 .. 100).
    pub damage: f32,
    /// Armor-penetration multiplier, 1 for unchanged (0.1 .. 10).
    pub armor_penetration: f32,
    /// Speed multiplier, 1 for unchanged (0.1 .. 10).
    pub speed: f32,
    /// Gravity multiplier, 1 for unchanged (0 .. 20).
    pub gravity: f32,
    /// Drag multiplier, 1 for unchanged (0 .. 20).
    pub drag: f32,
    /// `HF_SHOT_MULTIPLAYER`.
    pub flags: u32,
}

impl ShotRule {
    /// A rule for `projectile` with every multiplier unchanged.
    pub fn new(projectile: u32) -> Self {
        ShotRule {
            projectile,
            sources: Vec::new(),
            damage: 1.0,
            armor_penetration: 1.0,
            speed: 1.0,
            gravity: 0.0,
            drag: 0.0,
            flags: 0,
        }
    }

    /// The weapons it applies to; empty means any of the player's.
    pub fn sources<I>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.sources = sources.into_iter().collect();
        self
    }

    /// Damage multiplier, 1 for unchanged.
    pub fn damage(mut self, multiplier: f32) -> Self {
        self.damage = multiplier;
        self
    }

    /// Armor-penetration multiplier, 1 for unchanged.
    pub fn armor_penetration(mut self, multiplier: f32) -> Self {
        self.armor_penetration = multiplier;
        self
    }

    /// Speed multiplier, 1 for unchanged.
    pub fn speed(mut self, multiplier: f32) -> Self {
        self.speed = multiplier;
        self
    }

    /// Gravity multiplier, 1 for unchanged.
    pub fn gravity(mut self, multiplier: f32) -> Self {
        self.gravity = multiplier;
        self
    }

    /// Drag multiplier, 1 for unchanged.
    pub fn drag(mut self, multiplier: f32) -> Self {
        self.drag = multiplier;
        self
    }

    /// `HF_SHOT_MULTIPLAYER`.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    fn raw(&self) -> RawShotRule {
        // The C list ends in 0; an empty list is a null pointer ("any").
        let mut sources = self.sources.clone();
        if !sources.is_empty() {
            sources.push(0);
        }
        let sources_ptr = if sources.is_empty() {
            std::ptr::null()
        } else {
            sources.as_ptr()
        };

        RawShotRule {
            raw: HfShotRule {
                size: size_of::<HfShotRule>() as u32,
                projectile: self.projectile,
                sources: sources_ptr,
                damage: self.damage,
                armor_penetration: self.armor_penetration,
                speed: self.speed,
                gravity: self.gravity,
                drag: self.drag,
                flags: self.flags,
            },
            _sources: sources,
        }
    }
}

/// Keeps a [`ShotRule`]'s sources alive for the call.
struct RawShotRule {
    raw: HfShotRule,
    _sources: Vec<u64>,
}

/// A homing rule (`homing`): this machine's player's own shots of one
/// projectile type, fired by the listed weapons.
#[derive(Clone, Debug, PartialEq)]
pub struct Homing {
    /// Its `ProjectileSettings` type.
    pub projectile: u32,
    /// The weapons (entity resources); empty means any of the player's.
    pub sources: Vec<u64>,
    /// Degrees a second, 1 .. 1440.
    pub turn_rate: f32,
    /// The half-angle it looks for targets in, 1 .. 180 degrees.
    pub cone: f32,
    /// Metres, 1 .. 500.
    pub range: f32,
    /// Metres flown before it steers, 0 .. 100.
    pub arm_distance: f32,
    /// Metres above the target's root, -5 .. 10.
    pub aim_height: f32,
    /// `HF_SHOT_MULTIPLAYER`, `HF_HOMING_*`.
    pub flags: u32,
}

impl Homing {
    /// A homing rule for `projectile`; set its ranges before using it.
    pub fn new(projectile: u32) -> Self {
        Homing {
            projectile,
            sources: Vec::new(),
            turn_rate: 0.0,
            cone: 0.0,
            range: 0.0,
            arm_distance: 0.0,
            aim_height: 0.0,
            flags: 0,
        }
    }

    /// The weapons it applies to; empty means any of the player's.
    pub fn sources<I>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.sources = sources.into_iter().collect();
        self
    }

    /// Degrees a second, 1 .. 1440.
    pub fn turn_rate(mut self, degrees: f32) -> Self {
        self.turn_rate = degrees;
        self
    }

    /// The half-angle it looks for targets in, 1 .. 180 degrees.
    pub fn cone(mut self, degrees: f32) -> Self {
        self.cone = degrees;
        self
    }

    /// Metres, 1 .. 500.
    pub fn range(mut self, metres: f32) -> Self {
        self.range = metres;
        self
    }

    /// Metres flown before it steers, 0 .. 100.
    pub fn arm_distance(mut self, metres: f32) -> Self {
        self.arm_distance = metres;
        self
    }

    /// Metres above the target's root, -5 .. 10.
    pub fn aim_height(mut self, metres: f32) -> Self {
        self.aim_height = metres;
        self
    }

    /// `HF_SHOT_MULTIPLAYER`, `HF_HOMING_*`.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    fn raw(&self) -> RawHoming {
        let mut sources = self.sources.clone();
        if !sources.is_empty() {
            sources.push(0);
        }
        let sources_ptr = if sources.is_empty() {
            std::ptr::null()
        } else {
            sources.as_ptr()
        };

        RawHoming {
            raw: HfHoming {
                size: size_of::<HfHoming>() as u32,
                projectile: self.projectile,
                sources: sources_ptr,
                turn_rate: self.turn_rate,
                cone: self.cone,
                range: self.range,
                arm_distance: self.arm_distance,
                aim_height: self.aim_height,
                flags: self.flags,
            },
            _sources: sources,
        }
    }
}

/// Keeps a [`Homing`]'s sources alive for the call.
struct RawHoming {
    raw: HfHoming,
    _sources: Vec<u64>,
}

impl HellForgeApi {
    /// Heals the local Helldiver by `amount`, up to its maximum.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn heal(&self, amount: f32) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(heal) = self.raw_api().heal else {
            return 0;
        };

        unsafe { heal(self.mod_handle(), amount) as u32 }
    }

    /// Heals one of the local Helldiver's limbs in full.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn heal_limb(&self, limb: u32) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(heal_limb) = self.raw_api().heal_limb else {
            return 0;
        };

        unsafe { heal_limb(self.mod_handle(), limb) as u32 }
    }

    /// Damages one of the local Helldiver's limbs.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn injure(&self, limb: u32, damage: i32) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(injure) = self.raw_api().injure else {
            return 0;
        };

        unsafe { injure(self.mod_handle(), limb, damage) as u32 }
    }

    /// A Helldiver's limb now.
    ///
    /// Returns `None` when the state cannot be read.
    pub fn limb_state(&self, entity: u32, limb: u32) -> Option<LimbState> {
        if !self.supports(11) {
            return None;
        }

        let limb_state = self.raw_api().limb_state?;
        let mut out: HfLimbState = unsafe { std::mem::zeroed() };

        (unsafe { limb_state(self.mod_handle(), entity, limb, &mut out) } != 0)
            .then(|| LimbState::from_raw(&out))
    }

    /// Applies a status (`HF_STATUS_*`) to an entity.
    ///
    /// `buildup` is 0 .. 1000 (100 is a full hit). Returns `HF_ACT_*`, or 0
    /// when refused.
    pub fn apply_status(&self, entity: u32, status: u32, buildup: f32) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(apply_status) = self.raw_api().apply_status else {
            return 0;
        };

        unsafe { apply_status(self.mod_handle(), entity, status, buildup) as u32 }
    }

    /// Adds to the local Helldiver's velocity (m/s, world space, Z up).
    ///
    /// Each part is capped at 25 and the result at 50. Returns `HF_ACT_*`, or
    /// 0 when refused.
    pub fn add_velocity(&self, delta: [f32; 3]) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(add_velocity) = self.raw_api().add_velocity else {
            return 0;
        };

        unsafe { add_velocity(self.mod_handle(), delta.as_ptr()) as u32 }
    }

    /// Makes the local Helldiver use its B-1 Supply Pack on itself.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn resupply_from_pack(&self) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(resupply) = self.raw_api().resupply_from_pack else {
            return 0;
        };

        unsafe { resupply(self.mod_handle()) as u32 }
    }

    /// Spawns an explosion at `position`.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn spawn_explosion(&self, explosion_type: u32, position: [f32; 3]) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(spawn_explosion) = self.raw_api().spawn_explosion else {
            return 0;
        };

        unsafe { spawn_explosion(self.mod_handle(), explosion_type, position.as_ptr()) as u32 }
    }

    /// Fires a projectile from `position` along `direction`.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn spawn_projectile(
        &self,
        projectile_type: u32,
        position: [f32; 3],
        direction: [f32; 3],
    ) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(spawn_projectile) = self.raw_api().spawn_projectile else {
            return 0;
        };

        unsafe {
            spawn_projectile(
                self.mod_handle(),
                projectile_type,
                position.as_ptr(),
                direction.as_ptr(),
            ) as u32
        }
    }

    /// Credits an entity's kills to its owner, this machine's player.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn credit_to_player(&self, entity: u32) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(credit_to_player) = self.raw_api().credit_to_player else {
            return 0;
        };

        unsafe { credit_to_player(self.mod_handle(), entity) as u32 }
    }

    /// Pauses (`true`) or resumes (`false`) the mission timer.
    ///
    /// Returns `HF_ACT_*`, or 0 when refused.
    pub fn freeze_mission_timer(&self, frozen: bool) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(freeze) = self.raw_api().freeze_mission_timer else {
            return 0;
        };

        unsafe { freeze(self.mod_handle(), frozen as i32) as u32 }
    }

    /// Calls in a transport Pelican.
    ///
    /// Returns its entity, or `None` when the call was refused or is still
    /// waiting (try again on the next click).
    pub fn spawn_pelican(&self, call: &PelicanCall) -> Option<u32> {
        if !self.supports(11) {
            return None;
        }

        let spawn_pelican = self.raw_api().spawn_pelican?;
        let raw = call.raw();
        let mut entity = 0u32;
        let status = unsafe { spawn_pelican(self.mod_handle(), &raw, &mut entity) };

        (status != 0).then_some(entity)
    }

    /// Adds a shot rule for the local player's shots of one projectile type.
    ///
    /// Returns the rule id (1 and up), or 0 when refused.
    pub fn modify_shots(&self, rule: &ShotRule) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(modify_shots) = self.raw_api().modify_shots else {
            return 0;
        };
        let raw = rule.raw();

        unsafe { modify_shots(self.mod_handle(), &raw.raw) }
    }

    /// Makes the local player's shots of one projectile type home in.
    ///
    /// Returns the rule id (1 and up), or 0 when refused.
    pub fn homing(&self, rule: &Homing) -> u32 {
        if !self.supports(11) {
            return 0;
        }

        let Some(homing) = self.raw_api().homing else {
            return 0;
        };
        let raw = rule.raw();

        unsafe { homing(self.mod_handle(), &raw.raw) }
    }

    /// Ends a shot or homing rule.
    ///
    /// Returns `true` when the rule was stopped, `false` when there was no such
    /// rule.
    pub fn stop_shots(&self, id: u32) -> bool {
        if !self.supports(11) {
            return false;
        }

        let Some(stop_shots) = self.raw_api().stop_shots else {
            return false;
        };

        unsafe { stop_shots(self.mod_handle(), id) == 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;

    #[test]
    fn pelican_call_sets_its_size_and_fields() {
        let call = PelicanCall::new([1.0, 2.0, 3.0])
            .hover_seconds(4.0)
            .approach_distance(5.0)
            .approach_height(6.0)
            .facing([7.0, 8.0]);
        let raw = call.raw();

        assert_eq!(raw.size, size_of::<HfPelicanCall>() as u32);
        assert_eq!(raw.position, [1.0, 2.0, 3.0]);
        assert_eq!(raw.hover_seconds, 4.0);
        assert_eq!(raw.approach_distance, 5.0);
        assert_eq!(raw.approach_height, 6.0);
        assert_eq!(raw.facing, [7.0, 8.0]);
    }

    #[test]
    fn shot_rule_terminates_its_sources() {
        let rule = ShotRule::new(351)
            .sources([1, 2])
            .damage(2.0)
            .armor_penetration(3.0)
            .speed(4.0)
            .gravity(5.0)
            .drag(6.0)
            .flags(7);
        let holder = rule.raw();
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfShotRule>() as u32);
        assert_eq!(raw.projectile, 351);
        assert_eq!(raw.damage, 2.0);
        assert_eq!(raw.armor_penetration, 3.0);
        assert_eq!(raw.speed, 4.0);
        assert_eq!(raw.gravity, 5.0);
        assert_eq!(raw.drag, 6.0);
        assert_eq!(raw.flags, 7);
        assert_eq!(unsafe { *raw.sources.add(2) }, 0);
    }

    #[test]
    fn an_empty_source_list_is_null() {
        let rule = ShotRule::new(1);
        let holder = rule.raw();

        assert!(holder.raw.sources.is_null());
        assert_eq!(rule.damage, 1.0);
        assert_eq!(rule.speed, 1.0);
    }

    #[test]
    fn homing_sets_its_fields_and_sources() {
        let rule = Homing::new(351)
            .sources([9])
            .turn_rate(1.0)
            .cone(2.0)
            .range(3.0)
            .arm_distance(4.0)
            .aim_height(5.0)
            .flags(6);
        let holder = rule.raw();
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfHoming>() as u32);
        assert_eq!(raw.projectile, 351);
        assert_eq!(raw.turn_rate, 1.0);
        assert_eq!(raw.cone, 2.0);
        assert_eq!(raw.range, 3.0);
        assert_eq!(raw.arm_distance, 4.0);
        assert_eq!(raw.aim_height, 5.0);
        assert_eq!(raw.flags, 6);
        assert_eq!(unsafe { *raw.sources.add(1) }, 0);
    }

    #[test]
    fn limb_state_copies_the_record() {
        let raw = HfLimbState {
            health: 1,
            max_health: 2,
            injured: 3,
        };
        let state = LimbState::from_raw(&raw);

        assert_eq!(
            state,
            LimbState {
                health: 1,
                max_health: 2,
                injured: 3,
            }
        );
    }

    #[test]
    fn raw_layouts_match_the_header() {
        assert_eq!(size_of::<HfLimbState>(), 12);
        assert_eq!(size_of::<HfPelicanCall>(), 36);
        assert_eq!(size_of::<HfShotRule>(), 40);
        assert_eq!(offset_of!(HfShotRule, sources), 8);
        assert_eq!(size_of::<HfHoming>(), 40);
    }
}
