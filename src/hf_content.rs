// Safe content registration types, from `native/mod-sdk/hellforge_mod.h`.
// (`hellforge_content.h`'s catalogue constants stay in `rust_ffi`.)
//
// `hf_api::content`'s `add_*` methods take these; each converts to the C
// struct, keeping its strings and arrays alive for the call. `Content` is the
// safe copy of the loader-owned `HfContent` record.

#![allow(dead_code)]

use crate::hf_api::HellForgeApi;
use crate::hf_api::util::{cstring, string_from_ptr, string_from_ptr_or_empty};
use crate::rust_ffi::{
    HfAbility, HfArc, HfBeam, HfBehaviour, HfContent, HfDamage, HfDifficulty, HfEditorEntity,
    HfEntity, HfEntityPart, HfExplosion, HfProjectile, HfStratagem, HfStratagemCategory, HfWeapon,
};
use std::ffi::CString;
use std::mem::size_of;
use std::os::raw::c_char;
use std::ptr;

/// The most payload entities a stratagem may name.
const STRATAGEM_PAYLOAD_MAX: usize = 8;

/// The most bytes a stratagem heading's title may take.
const STRATAGEM_CATEGORY_TITLE_MAX: usize = 192;

/// A new arsenal weapon (SDK 2, `add_weapon`).
///
/// ```ignore
/// Weapon::new(HF_ITEM_AR23_LIBERATOR, "yourname/mod/rifle_gold")
///     .designation("AR-23G")
///     .name("Liberator Gold")
///     .register(api);
/// ```
#[derive(Clone, Debug)]
pub struct Weapon {
    base: u32,
    unit: String,
    designation: Option<String>,
    name: Option<String>,
    description: Option<String>,
    own_components: Vec<String>,
    projectile: u32,
    sound_from: u32,
    own_all: bool,
    beam: u32,
    arc: u32,
    spray_damage: u32,
}

impl Weapon {
    /// A copy of vanilla weapon `base` with the mod's model `unit`.
    pub fn new(base: u32, unit: impl Into<String>) -> Self {
        Weapon {
            base,
            unit: unit.into(),
            designation: None,
            name: None,
            description: None,
            own_components: Vec::new(),
            projectile: 0,
            sound_from: 0,
            own_all: false,
            beam: 0,
            arc: 0,
            spray_damage: 0,
        }
    }

    /// Its short designation (`"AR-23G"`); absent keeps the base's.
    pub fn designation(mut self, text: impl Into<String>) -> Self {
        self.designation = Some(text.into());
        self
    }

    /// Its player-facing name; absent keeps the base's text.
    pub fn name(mut self, text: impl Into<String>) -> Self {
        self.name = Some(text.into());
        self
    }

    /// Its description; absent keeps the base's.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Components it gets records of its own in.
    pub fn own_components<I, S>(mut self, components: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.own_components = components.into_iter().map(Into::into).collect();
        self
    }

    /// The projectile it fires; 0 keeps the base's.
    pub fn projectile(mut self, projectile: u32) -> Self {
        self.projectile = projectile;
        self
    }

    /// A vanilla weapon whose firing sounds it makes; 0 keeps the base's.
    pub fn sound_from(mut self, weapon: u32) -> Self {
        self.sound_from = weapon;
        self
    }

    /// Whether it gets a record of its own in every component of its base.
    pub fn own_all(mut self, own_all: bool) -> Self {
        self.own_all = own_all;
        self
    }

    /// The beam it fires; 0 keeps the base's.
    pub fn beam(mut self, beam: u32) -> Self {
        self.beam = beam;
        self
    }

    /// The arc it fires; 0 keeps the base's.
    pub fn arc(mut self, arc: u32) -> Self {
        self.arc = arc;
        self
    }

    /// The damage its spray deals (SDK 20); 0 keeps the base's.
    pub fn spray_damage(mut self, damage: u32) -> Self {
        self.spray_damage = damage;
        self
    }

    fn valid(&self) -> bool {
        !self.unit.is_empty() && self.name.as_deref().is_none_or(|name| !name.is_empty())
    }

    pub(crate) fn raw(&self) -> Option<RawWeapon> {
        if !self.valid() {
            return None;
        }

        let unit = cstring(&self.unit)?;
        let designation = optional_cstring(self.designation.as_deref())?;
        let name = optional_cstring(self.name.as_deref())?;
        let description = optional_cstring(self.description.as_deref())?;
        let own_components = string_vec(&self.own_components)?;
        let own_components_ptrs = cstring_ptrs(&own_components);

        let raw = HfWeapon {
            size: size_of::<HfWeapon>() as u32,
            base: self.base,
            unit: unit.as_ptr(),
            designation: cstr_ptr(&designation),
            name: cstr_ptr(&name),
            description: cstr_ptr(&description),
            own_components: slice_ptr(&own_components_ptrs),
            projectile: self.projectile,
            sound_from: self.sound_from,
            own_all: self.own_all as u32,
            beam: self.beam,
            arc: self.arc,
            spray_damage: self.spray_damage,
        };

        Some(RawWeapon {
            raw,
            _unit: unit,
            _designation: designation,
            _name: name,
            _description: description,
            _own_components: own_components,
            _own_components_ptrs: own_components_ptrs,
        })
    }
}

/// Keeps the data an [`HfWeapon`] points at alive for the call.
pub(crate) struct RawWeapon {
    pub(crate) raw: HfWeapon,
    _unit: CString,
    _designation: Option<CString>,
    _name: Option<CString>,
    _description: Option<CString>,
    _own_components: Vec<CString>,
    _own_components_ptrs: Vec<*const c_char>,
}

/// A part of an entity (SDK 17, [`Entity::parts`]): a component's name and the
/// entity whose record it takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityPart {
    /// The component's name, for example `"MountComponentData"`.
    pub component: String,
    /// The entity whose record it takes.
    pub from: u64,
}

impl EntityPart {
    /// A part taking `from`'s `component` record.
    pub fn new(component: impl Into<String>, from: u64) -> Self {
        EntityPart {
            component: component.into(),
            from,
        }
    }
}

/// A new entity of any kind (SDK 4, `add_entity`).
#[derive(Clone, Debug)]
pub struct Entity {
    base: u64,
    name: String,
    unit: Option<String>,
    own_components: Vec<String>,
    behaviour: u32,
    model_from: u64,
    own_all: bool,
    title: Option<String>,
    designation: Option<String>,
    description: Option<String>,
    parts: Vec<EntityPart>,
}

impl Entity {
    /// A copy of vanilla entity `base` under the unique resource `name`.
    ///
    /// `base` may be 0 when [`parts`](Self::parts) names every component.
    pub fn new(base: u64, name: impl Into<String>) -> Self {
        Entity {
            base,
            name: name.into(),
            unit: None,
            own_components: Vec::new(),
            behaviour: 0,
            model_from: 0,
            own_all: false,
            title: None,
            designation: None,
            description: None,
            parts: Vec::new(),
        }
    }

    /// A unit resource for its model; absent keeps the base's.
    pub fn unit(mut self, resource: impl Into<String>) -> Self {
        self.unit = Some(resource.into());
        self
    }

    /// Components it gets records of its own in.
    pub fn own_components<I, S>(mut self, components: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.own_components = components.into_iter().map(Into::into).collect();
        self
    }

    /// The behaviour it runs; 0 keeps the base's.
    pub fn behaviour(mut self, behaviour: u32) -> Self {
        self.behaviour = behaviour;
        self
    }

    /// A vanilla entity whose model it takes; 0 keeps the base's.
    pub fn model_from(mut self, entity: u64) -> Self {
        self.model_from = entity;
        self
    }

    /// Whether it gets a record of its own in every component of its base.
    pub fn own_all(mut self, own_all: bool) -> Self {
        self.own_all = own_all;
        self
    }

    /// Its player-facing title; absent keeps the base's.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Its designation (`"A/MG-101"`); absent keeps the base's.
    pub fn designation(mut self, text: impl Into<String>) -> Self {
        self.designation = Some(text.into());
        self
    }

    /// Its description; absent keeps the base's.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Its components one by one, for an entity assembled from parts.
    pub fn parts<I>(mut self, parts: I) -> Self
    where
        I: IntoIterator<Item = EntityPart>,
    {
        self.parts = parts.into_iter().collect();
        self
    }

    fn valid(&self) -> bool {
        !self.name.is_empty()
    }

    pub(crate) fn raw(&self) -> Option<RawEntity> {
        if !self.valid() {
            return None;
        }

        let name = cstring(&self.name)?;
        let unit = optional_cstring(self.unit.as_deref())?;
        let own_components = string_vec(&self.own_components)?;
        let own_components_ptrs = cstring_ptrs(&own_components);
        let title = optional_cstring(self.title.as_deref())?;
        let designation = optional_cstring(self.designation.as_deref())?;
        let description = optional_cstring(self.description.as_deref())?;

        let mut part_components = Vec::with_capacity(self.parts.len());
        let mut parts = Vec::with_capacity(self.parts.len() + 1);
        for part in &self.parts {
            part_components.push(cstring(&part.component)?);
            let component = part_components
                .last()
                .map_or(ptr::null(), |component| component.as_ptr());
            parts.push(HfEntityPart {
                component,
                from: part.from,
            });
        }
        if !parts.is_empty() {
            parts.push(HfEntityPart {
                component: ptr::null(),
                from: 0,
            });
        }

        let raw = HfEntity {
            size: size_of::<HfEntity>() as u32,
            base: self.base,
            name: name.as_ptr(),
            unit: cstr_ptr(&unit),
            own_components: slice_ptr(&own_components_ptrs),
            behaviour: self.behaviour,
            model_from: self.model_from,
            own_all: self.own_all as u32,
            title: cstr_ptr(&title),
            designation: cstr_ptr(&designation),
            description: cstr_ptr(&description),
            parts: slice_ptr(&parts),
        };

        Some(RawEntity {
            raw,
            _name: name,
            _unit: unit,
            _own_components: own_components,
            _own_components_ptrs: own_components_ptrs,
            _title: title,
            _designation: designation,
            _description: description,
            _part_components: part_components,
            _parts: parts,
        })
    }
}

/// Keeps the data an [`HfEntity`] points at alive for the call.
pub(crate) struct RawEntity {
    pub(crate) raw: HfEntity,
    _name: CString,
    _unit: Option<CString>,
    _own_components: Vec<CString>,
    _own_components_ptrs: Vec<*const c_char>,
    _title: Option<CString>,
    _designation: Option<CString>,
    _description: Option<CString>,
    _part_components: Vec<CString>,
    _parts: Vec<HfEntityPart>,
}

/// A new behaviour (SDK 4, `add_behaviour`).
#[derive(Clone, Debug)]
pub struct Behaviour {
    base: u32,
    hold_seconds: f32,
    orbit_radius: f32,
    orbit_height: f32,
    face_target: bool,
    burst_seconds: f32,
    reserve_rounds: u32,
    aim_height: f32,
}

impl Behaviour {
    /// An extension of vanilla behaviour `base`.
    pub fn new(base: u32) -> Self {
        Behaviour {
            base,
            hold_seconds: 0.0,
            orbit_radius: 0.0,
            orbit_height: 0.0,
            face_target: false,
            burst_seconds: 0.0,
            reserve_rounds: 0,
            aim_height: 0.0,
        }
    }

    /// How long it holds at the beacon; 0 keeps the base's.
    pub fn hold_seconds(mut self, seconds: f32) -> Self {
        self.hold_seconds = seconds;
        self
    }

    /// Metres around the beacon while it holds; 0 hovers in place.
    pub fn orbit_radius(mut self, metres: f32) -> Self {
        self.orbit_radius = metres;
        self
    }

    /// Metres above the beacon while it orbits.
    pub fn orbit_height(mut self, metres: f32) -> Self {
        self.orbit_height = metres;
        self
    }

    /// Whether it turns its body toward its turret's target while it holds.
    pub fn face_target(mut self, face_target: bool) -> Self {
        self.face_target = face_target;
        self
    }

    /// A turret's burst length; 0 fires as long as it keeps a target.
    pub fn burst_seconds(mut self, seconds: f32) -> Self {
        self.burst_seconds = seconds;
        self
    }

    /// A turret's rounds beyond its magazine.
    pub fn reserve_rounds(mut self, rounds: u32) -> Self {
        self.reserve_rounds = rounds;
        self
    }

    /// A turret's aim height above its target's feet; 0 uses the game's aim.
    pub fn aim_height(mut self, metres: f32) -> Self {
        self.aim_height = metres;
        self
    }

    pub(crate) fn raw(&self) -> RawBehaviour {
        RawBehaviour {
            raw: HfBehaviour {
                size: size_of::<HfBehaviour>() as u32,
                base: self.base,
                hold_seconds: self.hold_seconds,
                orbit_radius: self.orbit_radius,
                orbit_height: self.orbit_height,
                face_target: self.face_target as u32,
                burst_seconds: self.burst_seconds,
                reserve_rounds: self.reserve_rounds,
                aim_height: self.aim_height,
            },
        }
    }
}

/// Keeps an [`HfBehaviour`] alive for the call.
pub(crate) struct RawBehaviour {
    pub(crate) raw: HfBehaviour,
}

/// A new damage type (SDK 3, `add_damage`).
#[derive(Clone, Debug)]
pub struct Damage {
    base: u32,
    name: String,
    scale: f32,
}

impl Damage {
    /// A copy of vanilla damage `base` under the unique log `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Damage {
            base,
            name: name.into(),
            scale: 0.0,
        }
    }

    /// A multiplier on its standard and durable damage; 0 means 1.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub(crate) fn raw(&self) -> Option<RawDamage> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let raw = HfDamage {
            size: size_of::<HfDamage>() as u32,
            base: self.base,
            name: name.as_ptr(),
            scale: self.scale,
        };

        Some(RawDamage { raw, _name: name })
    }
}

/// Keeps the data an [`HfDamage`] points at alive for the call.
pub(crate) struct RawDamage {
    pub(crate) raw: HfDamage,
    _name: CString,
}

/// A new explosion type (SDK 17, `add_explosion`).
#[derive(Clone, Debug)]
pub struct Explosion {
    base: u32,
    name: String,
    damage: u32,
    inner_radius: f32,
    outer_radius: f32,
    shockwave_radius: f32,
    arc: u32,
}

impl Explosion {
    /// A copy of vanilla explosion `base` under the unique log `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Explosion {
            base,
            name: name.into(),
            damage: 0,
            inner_radius: 0.0,
            outer_radius: 0.0,
            shockwave_radius: 0.0,
            arc: 0,
        }
    }

    /// The damage it deals; 0 keeps the base's.
    pub fn damage(mut self, damage: u32) -> Self {
        self.damage = damage;
        self
    }

    /// Its inner radius in metres; 0 keeps the base's.
    pub fn inner_radius(mut self, metres: f32) -> Self {
        self.inner_radius = metres;
        self
    }

    /// Its outer radius in metres; 0 keeps the base's.
    pub fn outer_radius(mut self, metres: f32) -> Self {
        self.outer_radius = metres;
        self
    }

    /// Its shockwave radius in metres; 0 keeps the base's.
    pub fn shockwave_radius(mut self, metres: f32) -> Self {
        self.shockwave_radius = metres;
        self
    }

    /// The arc it chains; 0 keeps the base's.
    pub fn arc(mut self, arc: u32) -> Self {
        self.arc = arc;
        self
    }

    pub(crate) fn raw(&self) -> Option<RawExplosion> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let raw = HfExplosion {
            size: size_of::<HfExplosion>() as u32,
            base: self.base,
            name: name.as_ptr(),
            damage: self.damage,
            inner_radius: self.inner_radius,
            outer_radius: self.outer_radius,
            shockwave_radius: self.shockwave_radius,
            arc: self.arc,
        };

        Some(RawExplosion { raw, _name: name })
    }
}

/// Keeps the data an [`HfExplosion`] points at alive for the call.
pub(crate) struct RawExplosion {
    pub(crate) raw: HfExplosion,
    _name: CString,
}

/// A new beam type (SDK 17, `add_beam`).
#[derive(Clone, Debug)]
pub struct Beam {
    base: u32,
    name: String,
    damage: u32,
    radius: f32,
    length: f32,
}

impl Beam {
    /// A copy of vanilla beam `base` under the unique log `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Beam {
            base,
            name: name.into(),
            damage: 0,
            radius: 0.0,
            length: 0.0,
        }
    }

    /// The damage it deals; 0 keeps the base's.
    pub fn damage(mut self, damage: u32) -> Self {
        self.damage = damage;
        self
    }

    /// Its radius in metres; 0 keeps the base's.
    pub fn radius(mut self, metres: f32) -> Self {
        self.radius = metres;
        self
    }

    /// Its length in metres; 0 keeps the base's.
    pub fn length(mut self, metres: f32) -> Self {
        self.length = metres;
        self
    }

    pub(crate) fn raw(&self) -> Option<RawBeam> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let raw = HfBeam {
            size: size_of::<HfBeam>() as u32,
            base: self.base,
            name: name.as_ptr(),
            damage: self.damage,
            radius: self.radius,
            length: self.length,
        };

        Some(RawBeam { raw, _name: name })
    }
}

/// Keeps the data an [`HfBeam`] points at alive for the call.
pub(crate) struct RawBeam {
    pub(crate) raw: HfBeam,
    _name: CString,
}

/// A new arc type (SDK 17, `add_arc`).
#[derive(Clone, Debug)]
pub struct Arc {
    base: u32,
    name: String,
    damage: u32,
}

impl Arc {
    /// A copy of vanilla arc `base` under the unique log `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Arc {
            base,
            name: name.into(),
            damage: 0,
        }
    }

    /// The damage it deals; 0 keeps the base's.
    pub fn damage(mut self, damage: u32) -> Self {
        self.damage = damage;
        self
    }

    pub(crate) fn raw(&self) -> Option<RawArc> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let raw = HfArc {
            size: size_of::<HfArc>() as u32,
            base: self.base,
            name: name.as_ptr(),
            damage: self.damage,
        };

        Some(RawArc { raw, _name: name })
    }
}

/// Keeps the data an [`HfArc`] points at alive for the call.
pub(crate) struct RawArc {
    pub(crate) raw: HfArc,
    _name: CString,
}

/// A stratagem selection-screen heading (SDK 8, `add_stratagem_category`).
#[derive(Clone, Debug)]
pub struct StratagemCategory {
    name: String,
    title: String,
    sort_order: i32,
}

impl StratagemCategory {
    /// A heading under the shared identity `name`, titled `title`.
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        StratagemCategory {
            name: name.into(),
            title: title.into(),
            sort_order: 0,
        }
    }

    /// Its place among the headings; lower comes first.
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = sort_order;
        self
    }

    fn valid(&self) -> bool {
        !self.name.is_empty()
            && !self.title.is_empty()
            && self.title.len() < STRATAGEM_CATEGORY_TITLE_MAX
    }

    pub(crate) fn raw(&self) -> Option<RawStratagemCategory> {
        if !self.valid() {
            return None;
        }

        let name = cstring(&self.name)?;
        let title = cstring(&self.title)?;
        let raw = HfStratagemCategory {
            size: size_of::<HfStratagemCategory>() as u32,
            name: name.as_ptr(),
            title: title.as_ptr(),
            sort_order: self.sort_order,
        };

        Some(RawStratagemCategory {
            raw,
            _name: name,
            _title: title,
        })
    }
}

/// Keeps the data an [`HfStratagemCategory`] points at alive for the call.
pub(crate) struct RawStratagemCategory {
    pub(crate) raw: HfStratagemCategory,
    _name: CString,
    _title: CString,
}

/// An entity a stratagem's editor page shows, and the vanilla entity whose
/// fields it shows for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorEntity {
    /// The entity the mod added.
    pub entity: u64,
    /// The vanilla entity whose fields it shows.
    pub like: u64,
}

impl EditorEntity {
    /// `entity` standing in for the vanilla entity `like`.
    pub const fn new(entity: u64, like: u64) -> Self {
        EditorEntity { entity, like }
    }
}

/// A new stratagem (SDK 4, `add_stratagem`).
#[derive(Clone, Debug)]
pub struct Stratagem {
    base: u32,
    name: String,
    title: Option<String>,
    description: Option<String>,
    code: Option<String>,
    icon: Option<String>,
    cooldown: f32,
    uses: i32,
    payload: Vec<u64>,
    package: u64,
    loads_item: u32,
    category: u32,
    beam: u32,
    flags: u32,
    editor_like: u32,
    editor_entities: Vec<EditorEntity>,
    selection_category: u32,
    selection_order: i32,
}

impl Stratagem {
    /// A copy of vanilla stratagem `base` under the unique identity `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Stratagem {
            base,
            name: name.into(),
            title: None,
            description: None,
            code: None,
            icon: None,
            cooldown: 0.0,
            uses: 0,
            payload: Vec::new(),
            package: 0,
            loads_item: 0,
            category: 0,
            beam: 0,
            flags: 0,
            editor_like: 0,
            editor_entities: Vec::new(),
            selection_category: 0,
            selection_order: 0,
        }
    }

    /// The name players see; absent keeps the base's.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.title = Some(text.into());
        self
    }

    /// Its description; absent keeps the base's.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Its input code, 1 to 9 of `U`, `D`, `L`, `R`; absent keeps the base's.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// The resource name of its icon; absent keeps the base's.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Its cooldown in seconds; 0 keeps the base's.
    pub fn cooldown(mut self, seconds: f32) -> Self {
        self.cooldown = seconds;
        self
    }

    /// Its uses; 0 keeps the base's, -1 is unlimited.
    pub fn uses(mut self, uses: i32) -> Self {
        self.uses = uses;
        self
    }

    /// What a call spawns, up to 8 entity resources.
    pub fn payload<I>(mut self, payload: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.payload = payload.into_iter().collect();
        self
    }

    /// A package it loads for the mission; `u64::MAX` for none.
    pub fn package(mut self, package: u64) -> Self {
        self.package = package;
        self
    }

    /// A loadout item whose package it also loads.
    pub fn loads_item(mut self, item: u32) -> Self {
        self.loads_item = item;
        self
    }

    /// Its loadout section and ping colour; 0 keeps the base's.
    pub fn category(mut self, category: u32) -> Self {
        self.category = category;
        self
    }

    /// Its beacon's beam; 0 keeps the base's.
    pub fn beam(mut self, beam: u32) -> Self {
        self.beam = beam;
        self
    }

    /// Its traits ORed together; 0 keeps the base's.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// The vanilla stratagem whose editor page it takes; 0 keeps the base's.
    pub fn editor_like(mut self, stratagem: u32) -> Self {
        self.editor_like = stratagem;
        self
    }

    /// The entities its editor page shows.
    pub fn editor_entities<I>(mut self, entities: I) -> Self
    where
        I: IntoIterator<Item = EditorEntity>,
    {
        self.editor_entities = entities.into_iter().collect();
        self
    }

    /// Its heading handle; 0 uses the vanilla section.
    pub fn selection_category(mut self, category: u32) -> Self {
        self.selection_category = category;
        self
    }

    /// Its place under its heading; lower comes first.
    pub fn selection_order(mut self, order: i32) -> Self {
        self.selection_order = order;
        self
    }

    fn valid(&self) -> bool {
        !self.name.is_empty()
            && self.payload.len() <= STRATAGEM_PAYLOAD_MAX
            && self.code.as_deref().is_none_or(|code| {
                (1..=9).contains(&code.len())
                    && code
                        .bytes()
                        .all(|byte| matches!(byte, b'U' | b'D' | b'L' | b'R'))
            })
    }

    pub(crate) fn raw(&self) -> Option<RawStratagem> {
        if !self.valid() {
            return None;
        }

        let name = cstring(&self.name)?;
        let title = optional_cstring(self.title.as_deref())?;
        let description = optional_cstring(self.description.as_deref())?;
        let code = optional_cstring(self.code.as_deref())?;
        let icon = optional_cstring(self.icon.as_deref())?;
        let payload = self.payload.clone();

        let mut editor_entities: Vec<HfEditorEntity> = self
            .editor_entities
            .iter()
            .map(|entity| HfEditorEntity {
                entity: entity.entity,
                like: entity.like,
            })
            .collect();
        if !editor_entities.is_empty() {
            editor_entities.push(HfEditorEntity { entity: 0, like: 0 });
        }

        let raw = HfStratagem {
            size: size_of::<HfStratagem>() as u32,
            base: self.base,
            name: name.as_ptr(),
            title: cstr_ptr(&title),
            description: cstr_ptr(&description),
            code: cstr_ptr(&code),
            icon: cstr_ptr(&icon),
            cooldown: self.cooldown,
            uses: self.uses,
            payload: slice_ptr(&payload),
            payload_count: payload.len() as u32,
            package: self.package,
            loads_item: self.loads_item,
            category: self.category,
            beam: self.beam,
            flags: self.flags,
            editor_like: self.editor_like,
            editor_entities: slice_ptr(&editor_entities),
            selection_category: self.selection_category,
            selection_order: self.selection_order,
        };

        Some(RawStratagem {
            raw,
            _name: name,
            _title: title,
            _description: description,
            _code: code,
            _icon: icon,
            _payload: payload,
            _editor_entities: editor_entities,
        })
    }
}

/// Keeps the data an [`HfStratagem`] points at alive for the call.
pub(crate) struct RawStratagem {
    pub(crate) raw: HfStratagem,
    _name: CString,
    _title: Option<CString>,
    _description: Option<CString>,
    _code: Option<CString>,
    _icon: Option<CString>,
    _payload: Vec<u64>,
    _editor_entities: Vec<HfEditorEntity>,
}

/// A new projectile type (SDK 3, `add_projectile`).
#[derive(Clone, Debug)]
pub struct Projectile {
    base: u32,
    name: String,
    damage: u32,
    visual_from: u32,
    spawn_effect: u64,
    flight_effect: u64,
    impact_explosion: u32,
    expiry_explosion: u32,
}

impl Projectile {
    /// A copy of vanilla projectile `base` under the unique log `name`.
    pub fn new(base: u32, name: impl Into<String>) -> Self {
        Projectile {
            base,
            name: name.into(),
            damage: 0,
            visual_from: 0,
            spawn_effect: 0,
            flight_effect: 0,
            impact_explosion: 0,
            expiry_explosion: 0,
        }
    }

    /// The damage its hits deal; 0 keeps the base's.
    pub fn damage(mut self, damage: u32) -> Self {
        self.damage = damage;
        self
    }

    /// A vanilla type whose spawn effects it takes; 0 keeps the base's.
    pub fn visual_from(mut self, projectile: u32) -> Self {
        self.visual_from = projectile;
        self
    }

    /// A particles resource for its main effect.
    pub fn spawn_effect(mut self, resource: u64) -> Self {
        self.spawn_effect = resource;
        self
    }

    /// A particles resource for its second effect.
    pub fn flight_effect(mut self, resource: u64) -> Self {
        self.flight_effect = resource;
        self
    }

    /// The explosion of a hit; 0 keeps the base's.
    pub fn impact_explosion(mut self, explosion: u32) -> Self {
        self.impact_explosion = explosion;
        self
    }

    /// The explosion of the end of its flight; 0 keeps the base's.
    pub fn expiry_explosion(mut self, explosion: u32) -> Self {
        self.expiry_explosion = explosion;
        self
    }

    pub(crate) fn raw(&self) -> Option<RawProjectile> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let raw = HfProjectile {
            size: size_of::<HfProjectile>() as u32,
            base: self.base,
            name: name.as_ptr(),
            damage: self.damage,
            visual_from: self.visual_from,
            spawn_effect: self.spawn_effect,
            flight_effect: self.flight_effect,
            impact_explosion: self.impact_explosion,
            expiry_explosion: self.expiry_explosion,
        };

        Some(RawProjectile { raw, _name: name })
    }
}

/// Keeps the data an [`HfProjectile`] points at alive for the call.
pub(crate) struct RawProjectile {
    pub(crate) raw: HfProjectile,
    _name: CString,
}

/// A new difficulty level (SDK 5, `add_difficulty`).
#[derive(Clone, Debug)]
pub struct Difficulty {
    name: String,
    title: String,
    description: Option<String>,
    encounter_points: f32,
    guardforce_points: f32,
    spawner_cooldown: f32,
    icon: Option<String>,
    map_scale: f32,
    optional_objectives: u32,
    major_objectives: u32,
    outpost_scale: f32,
    mission_minutes: f32,
    flags: u32,
    patrol_frequency: f32,
    patrol_cap: f32,
    mission_stratagem: u32,
}

impl Difficulty {
    /// Level 11 under the unique resource `name`, titled `title`.
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        Difficulty {
            name: name.into(),
            title: title.into(),
            description: None,
            encounter_points: 0.0,
            guardforce_points: 0.0,
            spawner_cooldown: 0.0,
            icon: None,
            map_scale: 0.0,
            optional_objectives: 0,
            major_objectives: 0,
            outpost_scale: 0.0,
            mission_minutes: 0.0,
            flags: 0,
            patrol_frequency: 0.0,
            patrol_cap: 0.0,
            mission_stratagem: 0,
        }
    }

    /// Its description; the game shows none.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The spawn budget of patrols, drops and breaches.
    pub fn encounter_points(mut self, points: f32) -> Self {
        self.encounter_points = points;
        self
    }

    /// The budget of the map's guards.
    pub fn guardforce_points(mut self, points: f32) -> Self {
        self.guardforce_points = points;
        self
    }

    /// Seconds between the shared spawners' waves.
    pub fn spawner_cooldown(mut self, seconds: f32) -> Self {
        self.spawner_cooldown = seconds;
        self
    }

    /// An icon resource the mod's data provides; absent keeps the base's.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The playable radius relative to level 10's.
    pub fn map_scale(mut self, scale: f32) -> Self {
        self.map_scale = scale;
        self
    }

    /// Optional objectives a mission draws from its list.
    pub fn optional_objectives(mut self, objectives: u32) -> Self {
        self.optional_objectives = objectives;
        self
    }

    /// Secondary objectives a mission draws from its list.
    pub fn major_objectives(mut self, objectives: u32) -> Self {
        self.major_objectives = objectives;
        self
    }

    /// Enemy outposts of each size relative to level 10's.
    pub fn outpost_scale(mut self, scale: f32) -> Self {
        self.outpost_scale = scale;
        self
    }

    /// Every mission's countdown at this level, 1 to 75; 0 keeps its own.
    pub fn mission_minutes(mut self, minutes: f32) -> Self {
        self.mission_minutes = minutes;
        self
    }

    /// `HF_DIFFICULTY_*` flags.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// How often roaming patrols come, relative to level 10's.
    pub fn patrol_frequency(mut self, frequency: f32) -> Self {
        self.patrol_frequency = frequency;
        self
    }

    /// The most living patrol enemies, relative to level 10's.
    pub fn patrol_cap(mut self, cap: f32) -> Self {
        self.patrol_cap = cap;
        self
    }

    /// A stratagem every mission at the level grants every player.
    pub fn mission_stratagem(mut self, stratagem: u32) -> Self {
        self.mission_stratagem = stratagem;
        self
    }

    fn valid(&self) -> bool {
        !self.name.is_empty()
            && !self.title.is_empty()
            && (self.mission_minutes == 0.0 || (1.0..=75.0).contains(&self.mission_minutes))
            && (self.map_scale == 0.0 || (0.0..=2.0).contains(&self.map_scale))
            && (self.patrol_frequency == 0.0 || (0.0..=4.0).contains(&self.patrol_frequency))
            && (self.patrol_cap == 0.0 || (0.0..=4.0).contains(&self.patrol_cap))
            && u64::from(self.optional_objectives) + u64::from(self.major_objectives) <= 18
    }

    pub(crate) fn raw(&self) -> Option<RawDifficulty> {
        if !self.valid() {
            return None;
        }

        let name = cstring(&self.name)?;
        let title = cstring(&self.title)?;
        let description = optional_cstring(self.description.as_deref())?;
        let icon = optional_cstring(self.icon.as_deref())?;

        let raw = HfDifficulty {
            size: size_of::<HfDifficulty>() as u32,
            name: name.as_ptr(),
            title: title.as_ptr(),
            description: cstr_ptr(&description),
            encounter_points: self.encounter_points,
            guardforce_points: self.guardforce_points,
            spawner_cooldown: self.spawner_cooldown,
            icon: cstr_ptr(&icon),
            map_scale: self.map_scale,
            optional_objectives: self.optional_objectives,
            major_objectives: self.major_objectives,
            outpost_scale: self.outpost_scale,
            mission_minutes: self.mission_minutes,
            flags: self.flags,
            patrol_frequency: self.patrol_frequency,
            patrol_cap: self.patrol_cap,
            mission_stratagem: self.mission_stratagem,
        };

        Some(RawDifficulty {
            raw,
            _name: name,
            _title: title,
            _description: description,
            _icon: icon,
        })
    }
}

/// Keeps the data an [`HfDifficulty`] points at alive for the call.
pub(crate) struct RawDifficulty {
    pub(crate) raw: HfDifficulty,
    _name: CString,
    _title: CString,
    _description: Option<CString>,
    _icon: Option<CString>,
}

/// A new ability (SDK 7, `add_ability`).
#[derive(Clone, Debug)]
pub struct Ability {
    base: u32,
    hold_seconds: f32,
    start_event: u32,
    second_event: u32,
    final_event: u32,
    package: u64,
    flags: u32,
}

impl Default for Ability {
    fn default() -> Self {
        Ability {
            base: 0,
            hold_seconds: 0.0,
            start_event: 0,
            second_event: 0,
            final_event: 0,
            package: 0,
            flags: 0,
        }
    }
}

impl Ability {
    /// A hold with no base ability.
    pub fn new() -> Self {
        Self::default()
    }

    /// The vanilla ability it runs after its hold; 0 finishes when the hold ends.
    pub fn base(mut self, base: u32) -> Self {
        self.base = base;
        self
    }

    /// The hold in seconds, 0 to 600.
    pub fn hold_seconds(mut self, seconds: f32) -> Self {
        self.hold_seconds = seconds;
        self
    }

    /// The Wwise event posted when it is set off.
    pub fn start_event(mut self, event: u32) -> Self {
        self.start_event = event;
        self
    }

    /// The Wwise event posted every whole second of the hold.
    pub fn second_event(mut self, event: u32) -> Self {
        self.second_event = event;
        self
    }

    /// The Wwise event posted when the hold ends and the base starts.
    pub fn final_event(mut self, event: u32) -> Self {
        self.final_event = event;
        self
    }

    /// The package holding the sounds' bank; 0 for none.
    pub fn package(mut self, package: u64) -> Self {
        self.package = package;
        self
    }

    /// `HF_ABILITY_*` flags.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    fn valid(&self) -> bool {
        (0.0..=600.0).contains(&self.hold_seconds)
    }

    pub(crate) fn raw(&self) -> Option<RawAbility> {
        if !self.valid() {
            return None;
        }

        Some(RawAbility {
            raw: HfAbility {
                size: size_of::<HfAbility>() as u32,
                base: self.base,
                hold_seconds: self.hold_seconds,
                start_event: self.start_event,
                second_event: self.second_event,
                final_event: self.final_event,
                package: self.package,
                flags: self.flags,
            },
        })
    }
}

/// Keeps an [`HfAbility`] alive for the call.
pub(crate) struct RawAbility {
    pub(crate) raw: HfAbility,
}

impl Weapon {
    /// Adds it; returns its loadout id, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_weapon(self)
    }
}

impl Entity {
    /// Adds it; returns its resource id, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u64 {
        api.add_entity(self)
    }
}

impl Behaviour {
    /// Adds it; returns its id, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_behaviour(self)
    }
}

impl Damage {
    /// Adds it; returns its id, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_damage(self)
    }
}

impl Explosion {
    /// Adds it; returns its type, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_explosion(self)
    }
}

impl Beam {
    /// Adds it; returns its type, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_beam(self)
    }
}

impl Arc {
    /// Adds it; returns its type, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_arc(self)
    }
}

impl StratagemCategory {
    /// Adds it; returns its handle, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_stratagem_category(self)
    }
}

impl Stratagem {
    /// Adds it; returns its type, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_stratagem(self)
    }
}

impl Projectile {
    /// Adds it; returns its type, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_projectile(self)
    }
}

impl Difficulty {
    /// Adds it; returns 11, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_difficulty(self)
    }
}

impl Ability {
    /// Adds it; returns its id, or 0 on failure.
    pub fn register(&self, api: &HellForgeApi) -> u32 {
        api.add_ability(self)
    }
}

/// Content mods added (SDK 7, `content`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    /// `HF_KIND_*`.
    pub kind: u32,
    /// Its stratagem type, entity resource, projectile type, damage id or
    /// loadout id.
    pub id: u64,
    /// The vanilla one of its kind it copies.
    pub base: u64,
    /// A projectile, explosion, beam or arc: the damage it deals.
    pub link: u64,
    /// The id of the mod that added it.
    pub mod_id: String,
    /// That mod's folder.
    pub folder: String,
    /// Its identity.
    pub name: String,
    /// A stratagem's, entity's or weapon's player-facing name.
    pub title: Option<String>,
    /// A stratagem's icon resource name.
    pub icon: Option<String>,
    /// A stratagem: the stratagem whose editor page it takes.
    pub editor_like: u64,
    /// A stratagem: the entities its editor page shows.
    pub editor_entities: Vec<EditorEntity>,
    /// An entity's or weapon's designation.
    pub designation: Option<String>,
    /// A stratagem's `HF_CATEGORY_*`.
    pub category: u32,
    /// A weapon: its entity resource.
    pub entity: u64,
    /// A weapon: its base's entity resource.
    pub base_entity: u64,
    /// A weapon: the beam it fires of a mod's.
    pub beam: u32,
    /// A weapon: the arc it fires of a mod's.
    pub arc: u32,
    /// A weapon: the damage its spray deals of a mod's (SDK 20).
    pub spray_damage: u32,
}

impl Content {
    fn from_raw(raw: &HfContent) -> Self {
        Content {
            kind: raw.kind,
            id: raw.id,
            base: raw.base,
            link: raw.link,
            mod_id: unsafe { string_from_ptr_or_empty(raw.mod_) },
            folder: unsafe { string_from_ptr_or_empty(raw.folder) },
            name: unsafe { string_from_ptr_or_empty(raw.name) },
            title: unsafe { string_from_ptr(raw.title) },
            icon: unsafe { string_from_ptr(raw.icon) },
            editor_like: raw.editor_like,
            editor_entities: unsafe { editor_entities_from_ptr(raw.editor_entities) },
            designation: unsafe { string_from_ptr(raw.designation) },
            category: raw.category,
            entity: raw.entity,
            base_entity: raw.base_entity,
            beam: raw.beam,
            arc: raw.arc,
            spray_damage: raw.spray_damage,
        }
    }
}

/// The C buffer `content` fills before [`ContentBuffer::into_content`] copies
/// it into a safe [`Content`].
pub(crate) struct ContentBuffer(HfContent);

impl ContentBuffer {
    pub(crate) fn new() -> Self {
        let mut raw: HfContent = unsafe { std::mem::zeroed() };
        raw.size = size_of::<HfContent>() as u32;
        ContentBuffer(raw)
    }

    pub(crate) fn as_mut_ptr(&mut self) -> *mut HfContent {
        &mut self.0
    }

    pub(crate) fn into_content(self) -> Content {
        Content::from_raw(&self.0)
    }
}

/// Copies a C array of [`HfEditorEntity`] ending in `{0, 0}`.
unsafe fn editor_entities_from_ptr(ptr: *const HfEditorEntity) -> Vec<EditorEntity> {
    if ptr.is_null() {
        return Vec::new();
    }

    let mut entities = Vec::new();
    let mut index = 0usize;
    loop {
        let entry = unsafe { &*ptr.add(index) };
        if entry.entity == 0 && entry.like == 0 {
            break;
        }

        entities.push(EditorEntity {
            entity: entry.entity,
            like: entry.like,
        });
        index += 1;
    }

    entities
}

/// A C string for `value`, or `None` when it has an interior NUL byte.
///
/// The outer option is `None` only for a NUL error; the inner one is an absent
/// value the C API spells as a null pointer.
fn optional_cstring(value: Option<&str>) -> Option<Option<CString>> {
    match value {
        Some(value) => cstring(value).map(Some),
        None => Some(None),
    }
}

fn cstr_ptr(value: &Option<CString>) -> *const c_char {
    value.as_ref().map_or(ptr::null(), |value| value.as_ptr())
}

/// A slice's pointer, or null when it is empty (the C API's "none").
fn slice_ptr<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

fn string_vec(values: &[String]) -> Option<Vec<CString>> {
    values.iter().map(|value| cstring(value)).collect()
}

/// A NULL-terminated array of pointers to `values`, or empty when none.
fn cstring_ptrs(values: &[CString]) -> Vec<*const c_char> {
    let mut ptrs: Vec<*const c_char> = values.iter().map(|value| value.as_ptr()).collect();
    if !ptrs.is_empty() {
        ptrs.push(ptr::null());
    }
    ptrs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;

    #[test]
    fn weapon_builds_the_raw_struct() {
        let weapon = Weapon::new(7, "mod/rifle")
            .name("Rifle")
            .designation("AR-7")
            .description("A rifle.")
            .own_components(["WeaponMagazineComponentData"])
            .projectile(351)
            .sound_from(9)
            .own_all(true)
            .beam(31)
            .arc(17)
            .spray_damage(650);

        let holder = weapon.raw().expect("a valid weapon");
        let raw = holder.raw;

        assert_eq!(raw.size, size_of::<HfWeapon>() as u32);
        assert_eq!(raw.base, 7);
        assert_eq!(raw.projectile, 351);
        assert_eq!(raw.sound_from, 9);
        assert_eq!(raw.own_all, 1);
        assert_eq!(raw.beam, 31);
        assert_eq!(raw.arc, 17);
        assert_eq!(raw.spray_damage, 650);
        assert!(!raw.unit.is_null());
        assert!(!raw.designation.is_null());
        assert!(!raw.name.is_null());
        assert!(!raw.description.is_null());
        assert!(!raw.own_components.is_null());
        assert!(unsafe { (*raw.own_components.add(1)).is_null() });
    }

    #[test]
    fn entity_builds_parts_and_strings() {
        let entity = Entity::new(0, "mod/entity")
            .unit("mod/unit")
            .own_components(["MountComponentData"])
            .behaviour(694)
            .model_from(5)
            .own_all(true)
            .title("Entity")
            .designation("E-1")
            .description("An entity.")
            .parts([
                EntityPart::new("MountComponentData", 1),
                EntityPart::new("UnitComponentData", 2),
            ]);

        let holder = entity.raw().expect("a valid entity");
        let raw = holder.raw;

        assert_eq!(raw.size, size_of::<HfEntity>() as u32);
        assert_eq!(raw.base, 0);
        assert_eq!(raw.behaviour, 694);
        assert_eq!(raw.model_from, 5);
        assert_eq!(raw.own_all, 1);
        assert!(!raw.name.is_null());
        assert!(!raw.unit.is_null());
        assert!(!raw.own_components.is_null());
        assert!(!raw.title.is_null());
        assert!(!raw.designation.is_null());
        assert!(!raw.description.is_null());
        assert!(!raw.parts.is_null());
        assert!(unsafe { (*raw.parts.add(2)).component.is_null() });
    }

    #[test]
    fn stratagem_builds_payload_and_editor_entities() {
        let stratagem = Stratagem::new(1, "mod/stratagem")
            .title("Stratagem")
            .description("A stratagem.")
            .code("UDLR")
            .icon("mod/icon")
            .cooldown(5.0)
            .uses(-1)
            .payload([10, 11])
            .package(u64::MAX)
            .loads_item(12)
            .category(13)
            .beam(14)
            .flags(15)
            .editor_like(16)
            .editor_entities([EditorEntity::new(17, 18)])
            .selection_category(19)
            .selection_order(20);

        let holder = stratagem.raw().expect("a valid stratagem");
        let raw = holder.raw;

        assert_eq!(raw.size, size_of::<HfStratagem>() as u32);
        assert_eq!(raw.base, 1);
        assert_eq!(raw.payload_count, 2);
        assert_eq!(raw.package, u64::MAX);
        assert_eq!(raw.loads_item, 12);
        assert_eq!(raw.category, 13);
        assert_eq!(raw.beam, 14);
        assert_eq!(raw.flags, 15);
        assert_eq!(raw.editor_like, 16);
        assert_eq!(raw.selection_category, 19);
        assert_eq!(raw.selection_order, 20);
        assert!(!raw.name.is_null());
        assert!(!raw.title.is_null());
        assert!(!raw.description.is_null());
        assert!(!raw.code.is_null());
        assert!(!raw.icon.is_null());
        assert!(!raw.payload.is_null());
        assert!(!raw.editor_entities.is_null());
        assert_eq!(unsafe { *raw.editor_entities.add(1) }.entity, 0);
        assert_eq!(unsafe { *raw.editor_entities.add(1) }.like, 0);
    }

    #[test]
    fn content_copies_the_loader_record() {
        let mod_id = CString::new("mod").unwrap();
        let folder = CString::new("folder").unwrap();
        let name = CString::new("name").unwrap();
        let title = CString::new("title").unwrap();
        let icon = CString::new("icon").unwrap();
        let designation = CString::new("designation").unwrap();
        let mut editor_entities = vec![
            HfEditorEntity { entity: 1, like: 2 },
            HfEditorEntity { entity: 0, like: 0 },
        ];
        let raw = HfContent {
            size: size_of::<HfContent>() as u32,
            kind: 1,
            id: 2,
            base: 3,
            link: 4,
            mod_: mod_id.as_ptr(),
            folder: folder.as_ptr(),
            name: name.as_ptr(),
            title: title.as_ptr(),
            icon: icon.as_ptr(),
            editor_like: 5,
            editor_entities: editor_entities.as_mut_ptr(),
            designation: designation.as_ptr(),
            category: 6,
            entity: 7,
            base_entity: 8,
            beam: 9,
            arc: 10,
            spray_damage: 11,
        };

        let content = Content::from_raw(&raw);

        assert_eq!(content.mod_id, "mod");
        assert_eq!(content.folder, "folder");
        assert_eq!(content.name, "name");
        assert_eq!(content.title.as_deref(), Some("title"));
        assert_eq!(content.icon.as_deref(), Some("icon"));
        assert_eq!(content.designation.as_deref(), Some("designation"));
        assert_eq!(
            content.editor_entities,
            vec![EditorEntity { entity: 1, like: 2 }]
        );
        assert_eq!(content.spray_damage, 11);
    }

    #[test]
    fn content_accepts_null_optional_fields() {
        let raw = HfContent {
            size: size_of::<HfContent>() as u32,
            kind: 1,
            id: 2,
            base: 3,
            link: 4,
            mod_: ptr::null(),
            folder: ptr::null(),
            name: ptr::null(),
            title: ptr::null(),
            icon: ptr::null(),
            editor_like: 0,
            editor_entities: ptr::null(),
            designation: ptr::null(),
            category: 0,
            entity: 0,
            base_entity: 0,
            beam: 0,
            arc: 0,
            spray_damage: 0,
        };

        let content = Content::from_raw(&raw);

        assert_eq!(content.mod_id, "");
        assert_eq!(content.folder, "");
        assert_eq!(content.name, "");
        assert!(content.title.is_none());
        assert!(content.icon.is_none());
        assert!(content.designation.is_none());
        assert!(content.editor_entities.is_empty());
    }

    #[test]
    fn documented_limits_are_refused() {
        assert!(Weapon::new(1, "").raw().is_none());
        assert!(Weapon::new(1, "mod/unit").raw().is_some());
        assert!(Weapon::new(1, "mod/unit").name("").raw().is_none());
        assert!(Damage::new(1, "").raw().is_none());
        assert!(Stratagem::new(1, "mod/item").payload(0..9).raw().is_none());
        assert!(Stratagem::new(1, "mod/item").code("UUU").raw().is_some());
        assert!(Stratagem::new(1, "mod/item").code("X").raw().is_none());
        assert!(
            StratagemCategory::new("mod/item", "x".repeat(192))
                .raw()
                .is_none()
        );
        assert!(
            StratagemCategory::new("mod/item", "x".repeat(191))
                .raw()
                .is_some()
        );
        assert!(Ability::new().hold_seconds(601.0).raw().is_none());
        assert!(
            Difficulty::new("mod/item", "Item")
                .mission_minutes(76.0)
                .raw()
                .is_none()
        );
        assert!(
            Difficulty::new("mod/item", "Item")
                .optional_objectives(10)
                .major_objectives(9)
                .raw()
                .is_none()
        );
        assert!(
            Difficulty::new("mod/item", "Item")
                .mission_minutes(40.0)
                .map_scale(2.0)
                .patrol_frequency(4.0)
                .patrol_cap(4.0)
                .optional_objectives(10)
                .major_objectives(8)
                .raw()
                .is_some()
        );
    }

    #[test]
    fn raw_layouts_match_the_header() {
        assert_eq!(size_of::<HfWeapon>(), 72);
        assert_eq!(offset_of!(HfWeapon, spray_damage), 68);
        assert_eq!(size_of::<HfContent>(), 136);
        assert_eq!(offset_of!(HfContent, spray_damage), 128);
    }
}
