// Entity definition blocks, deferred edits, records, and live edits.

#![allow(dead_code)]

use super::{
    HellForgeApi,
    util::{cstring, string_from_ptr},
};
pub use crate::hf_content::{Behaviour, EntityPart};
use crate::rust_ffi::{
    HF_SQUAD_OUTPOST, HF_TYPE_F32, HF_TYPE_I32, HF_TYPE_U8, HF_TYPE_U16, HF_TYPE_U32, HF_TYPE_U64,
    HfCopy, HfEditDef, HfEnemy, HfEnemySquad, HfEnemySquad__bindgen_ty_1, HfEnemySwap, HfEntityDef,
    HfEntityPart, HfField, HfLiveValue, HfMountDef, HfRef, HfSet, HfValue,
};
use std::ffi::CString;
use std::mem::size_of;
use std::os::raw::c_char;
use std::ptr;

/// A named field of a component record.
///
/// The component and field are checked when the mod compiles; the loader
/// checks the field against the layout it has for this game build and reports
/// one it does not know instead of writing anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The component record (`"WeaponDataComponentData"`).
    pub component: String,
    /// The game build whose layout the offset comes from.
    pub layout: u32,
    /// The field's offset in the record.
    pub offset: u16,
    /// The field's size.
    pub size: u16,
    /// `HF_TYPE_*`.
    pub type_: u32,
    /// The mod's source line, for messages.
    pub line: u32,
}

impl Field {
    /// A field of `component` at `offset`, of `size` bytes and type `type_`.
    pub fn new(
        component: impl Into<String>,
        layout: u32,
        offset: u16,
        size: u16,
        type_: u32,
    ) -> Self {
        Field {
            component: component.into(),
            layout,
            offset,
            size,
            type_,
            line: 0,
        }
    }

    /// The mod's source line, for messages.
    pub fn line(mut self, line: u32) -> Self {
        self.line = line;
        self
    }

    fn raw(&self) -> Option<RawField> {
        let component = cstring(&self.component)?;

        Some(RawField {
            raw: HfField {
                component: component.as_ptr(),
                layout: self.layout,
                offset: self.offset,
                size: self.size,
                type_: self.type_,
                line: self.line,
            },
            _component: component,
        })
    }
}

/// Keeps a [`Field`]'s component name alive for the call.
struct RawField {
    raw: HfField,
    _component: CString,
}

/// A value for a field, tagged with its type.
///
/// The tag must be the field's type, and the value must fit it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    /// `HF_TYPE_U8`.
    U8(u8),
    /// `HF_TYPE_U16`.
    U16(u16),
    /// `HF_TYPE_U32`.
    U32(u32),
    /// `HF_TYPE_I32`.
    I32(i32),
    /// `HF_TYPE_F32`.
    F32(f32),
    /// `HF_TYPE_U64`.
    U64(u64),
    /// A type this SDK version does not know, preserved as it was read.
    Other {
        /// `HF_TYPE_*`.
        type_: u32,
        /// The value, for every type but u64.
        number: f64,
        /// The value of a u64.
        u64_: u64,
    },
}

impl Value {
    pub(crate) fn raw(self) -> HfValue {
        match self {
            Value::U8(value) => HfValue {
                type_: HF_TYPE_U8,
                number: f64::from(value),
                u64_: 0,
            },
            Value::U16(value) => HfValue {
                type_: HF_TYPE_U16,
                number: f64::from(value),
                u64_: 0,
            },
            Value::U32(value) => HfValue {
                type_: HF_TYPE_U32,
                number: f64::from(value),
                u64_: 0,
            },
            Value::I32(value) => HfValue {
                type_: HF_TYPE_I32,
                number: f64::from(value),
                u64_: 0,
            },
            Value::F32(value) => HfValue {
                type_: HF_TYPE_F32,
                number: f64::from(value),
                u64_: 0,
            },
            Value::U64(value) => HfValue {
                type_: HF_TYPE_U64,
                number: 0.0,
                u64_: value,
            },
            Value::Other {
                type_,
                number,
                u64_,
            } => HfValue {
                type_,
                number,
                u64_,
            },
        }
    }

    pub(crate) fn from_raw(raw: &HfValue) -> Self {
        match raw.type_ {
            HF_TYPE_U8 => Value::U8(raw.number as u8),
            HF_TYPE_U16 => Value::U16(raw.number as u16),
            HF_TYPE_U32 => Value::U32(raw.number as u32),
            HF_TYPE_I32 => Value::I32(raw.number as i32),
            HF_TYPE_F32 => Value::F32(raw.number as f32),
            HF_TYPE_U64 => Value::U64(raw.u64_),
            type_ => Value::Other {
                type_,
                number: raw.number,
                u64_: raw.u64_,
            },
        }
    }
}

/// A field as `get_live` or `get_stat` reads it.
///
/// The base is the field without live edits and without the Local Stats mod's
/// change: another mod's value, else the game's own.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveValue {
    /// What the record holds.
    pub now: Value,
    /// The value without live edits.
    pub base: Value,
    /// The mod whose value the base is, or `None` for the game's own.
    pub mod_id: Option<String>,
}

impl LiveValue {
    pub(crate) fn from_raw(raw: &HfLiveValue) -> Self {
        LiveValue {
            now: Value::from_raw(&raw.now),
            base: Value::from_raw(&raw.base),
            mod_id: unsafe { string_from_ptr(raw.mod_) },
        }
    }
}

/// A field another entity's value is copied from, in a definition block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyField {
    /// The entity whose value the field takes.
    pub from: HfRef,
    /// The field.
    pub field: Field,
}

impl CopyField {
    /// A copy of `from`'s `field`.
    pub fn new(from: HfRef, field: Field) -> Self {
        CopyField { from, field }
    }
}

/// A field a definition block sets.
#[derive(Clone, Debug, PartialEq)]
pub struct SetField {
    /// The field.
    pub field: Field,
    /// Its value.
    pub value: Value,
}

impl SetField {
    /// A set of `field` to `value`.
    pub fn new(field: Field, value: Value) -> Self {
        SetField { field, value }
    }
}

/// What an entity's mount carries, in a definition block.
#[derive(Clone, Debug)]
pub struct MountDef {
    /// The mount's slot (0: a Pelican's chin).
    pub slot: u32,
    /// An entity defined by this mod, registered with the same call.
    pub entity: Option<Box<EntityDef>>,
    /// Or any entity by its id.
    pub resource: HfRef,
}

impl MountDef {
    /// A mount in `slot`.
    pub fn new(slot: u32) -> Self {
        MountDef {
            slot,
            entity: None,
            resource: 0,
        }
    }

    /// The entity defined by this mod that it carries.
    pub fn entity(mut self, entity: EntityDef) -> Self {
        self.entity = Some(Box::new(entity));
        self
    }

    /// Any entity by its id.
    pub fn resource(mut self, resource: HfRef) -> Self {
        self.resource = resource;
        self
    }

    fn raw(&self) -> Option<RawMountDef> {
        let entity = match &self.entity {
            Some(entity) => Some(Box::new(entity.raw()?)),
            None => None,
        };
        let raw = HfMountDef {
            slot: self.slot,
            entity: entity
                .as_ref()
                .map_or(ptr::null(), |entity| &entity.raw as *const _),
            resource: self.resource,
        };

        Some(RawMountDef {
            raw,
            _entity: entity,
        })
    }
}

/// Keeps a [`MountDef`]'s entity alive for the call.
struct RawMountDef {
    raw: HfMountDef,
    _entity: Option<Box<RawEntityDef>>,
}

/// A new entity as a definition block (`register_entity`).
///
/// A copy of a vanilla entity under a name of its own, with the changes its
/// data gets. The entity gets records of its own in every component the block
/// changes, and the loader applies the changes whenever the game loads its
/// entity data.
#[derive(Clone, Debug)]
pub struct EntityDef {
    name: String,
    base: HfRef,
    model_from: HfRef,
    unit: Option<String>,
    behaviour: Option<Behaviour>,
    behaviour_id: u32,
    copy: Vec<CopyField>,
    set: Vec<SetField>,
    add_tags: Vec<u64>,
    remove_tags: Vec<u64>,
    mount: Option<MountDef>,
    own_all: bool,
    title: Option<String>,
    designation: Option<String>,
    description: Option<String>,
    parts: Vec<EntityPart>,
}

impl EntityDef {
    /// A definition named `name` (unique: `"my_name/my_mod/entity"`).
    ///
    /// [`base`](Self::base) may be 0 when [`parts`](Self::parts) names every
    /// component.
    pub fn new(name: impl Into<String>) -> Self {
        EntityDef {
            name: name.into(),
            base: 0,
            model_from: 0,
            unit: None,
            behaviour: None,
            behaviour_id: 0,
            copy: Vec::new(),
            set: Vec::new(),
            add_tags: Vec::new(),
            remove_tags: Vec::new(),
            mount: None,
            own_all: false,
            title: None,
            designation: None,
            description: None,
            parts: Vec::new(),
        }
    }

    /// The vanilla entity it copies.
    pub fn base(mut self, base: HfRef) -> Self {
        self.base = base;
        self
    }

    /// A vanilla entity whose model it takes.
    pub fn model_from(mut self, model_from: HfRef) -> Self {
        self.model_from = model_from;
        self
    }

    /// A unit resource for its model (the mod's data provides it).
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// A new behaviour it runs, added once however many entities name it.
    pub fn behaviour(mut self, behaviour: Behaviour) -> Self {
        self.behaviour = Some(behaviour);
        self
    }

    /// Or an existing behaviour (`HF_BEHAVIOUR_*`, `add_behaviour`'s).
    pub fn behaviour_id(mut self, behaviour_id: u32) -> Self {
        self.behaviour_id = behaviour_id;
        self
    }

    /// A field it takes from another entity.
    pub fn copy(mut self, copy: CopyField) -> Self {
        self.copy.push(copy);
        self
    }

    /// The fields it takes from other entities.
    pub fn copies<I>(mut self, copies: I) -> Self
    where
        I: IntoIterator<Item = CopyField>,
    {
        self.copy = copies.into_iter().collect();
        self
    }

    /// A field it sets.
    pub fn set(mut self, set: SetField) -> Self {
        self.set.push(set);
        self
    }

    /// The fields it sets.
    pub fn sets<I>(mut self, sets: I) -> Self
    where
        I: IntoIterator<Item = SetField>,
    {
        self.set = sets.into_iter().collect();
        self
    }

    /// The tags it gets (`HF_TAG_*`).
    pub fn add_tags<I>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.add_tags = tags.into_iter().collect();
        self
    }

    /// The tags of its base it loses.
    pub fn remove_tags<I>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.remove_tags = tags.into_iter().collect();
        self
    }

    /// What its mount carries.
    pub fn mount(mut self, mount: MountDef) -> Self {
        self.mount = Some(mount);
        self
    }

    /// Whether it gets records of its own in every component.
    pub fn own_all(mut self, own_all: bool) -> Self {
        self.own_all = own_all;
        self
    }

    /// Its text.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Its designation.
    pub fn designation(mut self, designation: impl Into<String>) -> Self {
        self.designation = Some(designation.into());
        self
    }

    /// Its description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Its components one by one, as `HfEntity::parts`.
    pub fn parts<I>(mut self, parts: I) -> Self
    where
        I: IntoIterator<Item = EntityPart>,
    {
        self.parts = parts.into_iter().collect();
        self
    }

    pub(crate) fn raw(&self) -> Option<RawEntityDef> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let unit = optional_cstring(self.unit.as_deref())?;
        let title = optional_cstring(self.title.as_deref())?;
        let designation = optional_cstring(self.designation.as_deref())?;
        let description = optional_cstring(self.description.as_deref())?;
        let lists = RawLists::new(
            &self.copy,
            &self.set,
            &self.add_tags,
            &self.remove_tags,
            self.mount.as_ref(),
        )?;
        let behaviour = self.behaviour.as_ref().map(|behaviour| behaviour.raw());
        let behaviour = behaviour.map(Box::new);
        let (part_strings, parts) = parts_raw(&self.parts)?;

        let raw = HfEntityDef {
            size: size_of::<HfEntityDef>() as u32,
            name: name.as_ptr(),
            base: self.base,
            model_from: self.model_from,
            unit: cstr_ptr(&unit),
            behaviour: behaviour
                .as_ref()
                .map_or(ptr::null(), |behaviour| &behaviour.raw as *const _),
            behaviour_id: self.behaviour_id,
            copy: lists.copy_ptr(),
            set: lists.set_ptr(),
            add_tags: lists.add_tags_ptr(),
            remove_tags: lists.remove_tags_ptr(),
            mount: lists.mount_ptr(),
            own_all: self.own_all as u32,
            title: cstr_ptr(&title),
            designation: cstr_ptr(&designation),
            description: cstr_ptr(&description),
            parts: slice_ptr(&parts),
        };

        Some(RawEntityDef {
            raw,
            _name: name,
            _unit: unit,
            _behaviour: behaviour,
            _lists: lists,
            _title: title,
            _designation: designation,
            _description: description,
            _part_strings: part_strings,
            _parts: parts,
        })
    }
}

/// Keeps an [`EntityDef`]'s data alive for the call.
pub(crate) struct RawEntityDef {
    pub(crate) raw: HfEntityDef,
    _name: CString,
    _unit: Option<CString>,
    _behaviour: Option<Box<crate::hf_content::RawBehaviour>>,
    _lists: RawLists,
    _title: Option<CString>,
    _designation: Option<CString>,
    _description: Option<CString>,
    _part_strings: Vec<CString>,
    _parts: Vec<HfEntityPart>,
}

/// Changes to an existing entity as a definition block (`edit_entity`).
///
/// A vanilla entity's record is changed only if no other entity shares it; an
/// entity a mod added gets records of its own as with [`EntityDef`].
#[derive(Clone, Debug)]
pub struct EditDef {
    entity: HfRef,
    copy: Vec<CopyField>,
    set: Vec<SetField>,
    add_tags: Vec<u64>,
    remove_tags: Vec<u64>,
    mount: Option<MountDef>,
}

impl EditDef {
    /// Changes to `entity`.
    pub fn new(entity: HfRef) -> Self {
        EditDef {
            entity,
            copy: Vec::new(),
            set: Vec::new(),
            add_tags: Vec::new(),
            remove_tags: Vec::new(),
            mount: None,
        }
    }

    /// A field it takes from another entity.
    pub fn copy(mut self, copy: CopyField) -> Self {
        self.copy.push(copy);
        self
    }

    /// The fields it takes from other entities.
    pub fn copies<I>(mut self, copies: I) -> Self
    where
        I: IntoIterator<Item = CopyField>,
    {
        self.copy = copies.into_iter().collect();
        self
    }

    /// A field it sets.
    pub fn set(mut self, set: SetField) -> Self {
        self.set.push(set);
        self
    }

    /// The fields it sets.
    pub fn sets<I>(mut self, sets: I) -> Self
    where
        I: IntoIterator<Item = SetField>,
    {
        self.set = sets.into_iter().collect();
        self
    }

    /// The tags it gets (`HF_TAG_*`).
    pub fn add_tags<I>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.add_tags = tags.into_iter().collect();
        self
    }

    /// The tags of its base it loses.
    pub fn remove_tags<I>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = u64>,
    {
        self.remove_tags = tags.into_iter().collect();
        self
    }

    /// What its mount carries.
    pub fn mount(mut self, mount: MountDef) -> Self {
        self.mount = Some(mount);
        self
    }

    fn raw(&self) -> Option<RawEditDef> {
        let lists = RawLists::new(
            &self.copy,
            &self.set,
            &self.add_tags,
            &self.remove_tags,
            self.mount.as_ref(),
        )?;

        let raw = HfEditDef {
            size: size_of::<HfEditDef>() as u32,
            entity: self.entity,
            copy: lists.copy_ptr(),
            set: lists.set_ptr(),
            add_tags: lists.add_tags_ptr(),
            remove_tags: lists.remove_tags_ptr(),
            mount: lists.mount_ptr(),
        };

        Some(RawEditDef { raw, _lists: lists })
    }
}

/// Keeps an [`EditDef`]'s data alive for the call.
struct RawEditDef {
    raw: HfEditDef,
    _lists: RawLists,
}

/// The lists an [`EntityDef`] or [`EditDef`] carries, kept alive for the call.
struct RawLists {
    copy_fields: Vec<RawField>,
    copy: Vec<HfCopy>,
    set_fields: Vec<RawField>,
    set: Vec<HfSet>,
    add_tags: Vec<u64>,
    remove_tags: Vec<u64>,
    mount: Option<Box<RawMountDef>>,
}

impl RawLists {
    fn new(
        copy: &[CopyField],
        set: &[SetField],
        add_tags: &[u64],
        remove_tags: &[u64],
        mount: Option<&MountDef>,
    ) -> Option<Self> {
        let mut copy_fields = Vec::with_capacity(copy.len());
        let mut copy_raw = Vec::with_capacity(copy.len());
        for item in copy {
            let field = item.field.raw()?;
            copy_raw.push(HfCopy {
                from: item.from,
                field: field.raw,
            });
            copy_fields.push(field);
        }
        if !copy_raw.is_empty() {
            copy_raw.push(HfCopy {
                from: 0,
                field: empty_field(),
            });
        }

        let mut set_fields = Vec::with_capacity(set.len());
        let mut set_raw = Vec::with_capacity(set.len());
        for item in set {
            let field = item.field.raw()?;
            set_raw.push(HfSet {
                field: field.raw,
                value: item.value.raw(),
            });
            set_fields.push(field);
        }
        if !set_raw.is_empty() {
            set_raw.push(HfSet {
                field: empty_field(),
                value: HfValue {
                    type_: 0,
                    number: 0.0,
                    u64_: 0,
                },
            });
        }

        let mount = match mount {
            Some(mount) => Some(Box::new(mount.raw()?)),
            None => None,
        };

        Some(RawLists {
            copy_fields,
            copy: copy_raw,
            set_fields,
            set: set_raw,
            add_tags: terminated_tags(add_tags),
            remove_tags: terminated_tags(remove_tags),
            mount,
        })
    }

    fn copy_ptr(&self) -> *const HfCopy {
        slice_ptr(&self.copy)
    }

    fn set_ptr(&self) -> *const HfSet {
        slice_ptr(&self.set)
    }

    fn add_tags_ptr(&self) -> *const u64 {
        slice_ptr(&self.add_tags)
    }

    fn remove_tags_ptr(&self) -> *const u64 {
        slice_ptr(&self.remove_tags)
    }

    fn mount_ptr(&self) -> *const HfMountDef {
        self.mount
            .as_ref()
            .map_or(ptr::null(), |mount| &mount.raw as *const _)
    }
}

/// A new enemy in the spawn director's rosters (`add_enemy`).
///
/// The director spawns by group: a squad asks for some of a group's enemies,
/// and the group's rows share the draw by their weights.
#[derive(Clone, Debug)]
pub struct Enemy {
    factions: u32,
    name: String,
    unit: u64,
    like: u64,
    weight: f32,
    lowest_level: u32,
    highest_level: u32,
    group: Option<String>,
    weights: [f32; 10],
    cost: f32,
    budget: f32,
    alive_cap: u32,
    size_class: u32,
    flags: u32,
    with_tags: Vec<String>,
    without_tags: Vec<String>,
    packages: [u64; 2],
}

impl Enemy {
    /// A new enemy named `name` that spawns `unit`.
    pub fn new(name: impl Into<String>, unit: u64) -> Self {
        Enemy {
            factions: 0,
            name: name.into(),
            unit,
            like: 0,
            weight: 0.0,
            lowest_level: 0,
            highest_level: 0,
            group: None,
            weights: [0.0; 10],
            cost: 0.0,
            budget: 0.0,
            alive_cap: 0,
            size_class: 0,
            flags: 0,
            with_tags: Vec::new(),
            without_tags: Vec::new(),
            packages: [0; 2],
        }
    }

    /// `HF_ENEMY_TERMINIDS | ...`: the rosters it joins.
    pub fn factions(mut self, factions: u32) -> Self {
        self.factions = factions;
        self
    }

    /// A vanilla enemy whose roster rows are copied for `unit`.
    pub fn like(mut self, like: u64) -> Self {
        self.like = like;
        self
    }

    /// A multiplier on the spawn weights (0 means 1).
    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    /// The difficulty levels it spawns at, 1 to 10 (0: no bound).
    pub fn levels(mut self, lowest: u32, highest: u32) -> Self {
        self.lowest_level = lowest;
        self.highest_level = highest;
        self
    }

    /// Its spawn group's name.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Its share of the group's draw at difficulty 1 to 10.
    pub fn weights(mut self, weights: [f32; 10]) -> Self {
        self.weights = weights;
        self
    }

    /// What one costs a squad's budget.
    pub fn cost(mut self, cost: f32) -> Self {
        self.cost = cost;
        self
    }

    /// Its weight in the count of enemies alive (0 means 1).
    pub fn budget(mut self, budget: f32) -> Self {
        self.budget = budget;
        self
    }

    /// At most this many alive at once; 0 means no cap.
    pub fn alive_cap(mut self, alive_cap: u32) -> Self {
        self.alive_cap = alive_cap;
        self
    }

    /// 0 small, 1 medium, 2 heavy, 3 the largest.
    pub fn size_class(mut self, size_class: u32) -> Self {
        self.size_class = size_class;
        self
    }

    /// `HF_ENEMY_ALWAYS_LOADED`.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// Director tags it spawns only while one of them is on.
    pub fn with_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.with_tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// Director tags it never spawns while one of them is on.
    pub fn without_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.without_tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// Packages its entity needs, loaded and held for the session.
    pub fn packages(mut self, packages: [u64; 2]) -> Self {
        self.packages = packages;
        self
    }

    fn raw(&self) -> Option<RawEnemy> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let group = optional_cstring(self.group.as_deref())?;
        let (with_tags, with_tag_strings) = cstring_array::<4>(&self.with_tags)?;
        let (without_tags, without_tag_strings) = cstring_array::<4>(&self.without_tags)?;

        let raw = HfEnemy {
            size: size_of::<HfEnemy>() as u32,
            factions: self.factions,
            name: name.as_ptr(),
            unit: self.unit,
            like: self.like,
            weight: self.weight,
            lowest_level: self.lowest_level,
            highest_level: self.highest_level,
            group: cstr_ptr(&group),
            weights: self.weights,
            cost: self.cost,
            budget: self.budget,
            alive_cap: self.alive_cap,
            size_class: self.size_class,
            flags: self.flags,
            with_tags,
            without_tags,
            packages: self.packages,
        };

        Some(RawEnemy {
            raw,
            _name: name,
            _group: group,
            _with_tags: with_tag_strings,
            _without_tags: without_tag_strings,
        })
    }
}

/// Keeps an [`Enemy`]'s data alive for the call.
struct RawEnemy {
    raw: HfEnemy,
    _name: CString,
    _group: Option<CString>,
    _with_tags: Vec<CString>,
    _without_tags: Vec<CString>,
}

/// A replacement rule (`add_enemy_swap`).
///
/// While it is on, the director spawns `replacement` where it would spawn
/// `unit`. Of the rules that match a spawn, the one of highest priority wins.
#[derive(Clone, Debug)]
pub struct EnemySwap {
    factions: u32,
    name: String,
    unit: u64,
    replacement: u64,
    tag: Option<String>,
    lowest_level: u32,
    highest_level: u32,
    priority: u32,
    budget: f32,
    cost: f32,
}

impl EnemySwap {
    /// A rule replacing `unit` with `replacement`, named `name`.
    pub fn new(name: impl Into<String>, unit: u64, replacement: u64) -> Self {
        EnemySwap {
            factions: 0,
            name: name.into(),
            unit,
            replacement,
            tag: None,
            lowest_level: 0,
            highest_level: 0,
            priority: 0,
            budget: 0.0,
            cost: 0.0,
        }
    }

    /// The rosters it applies in (`HF_ENEMY_*`; 0: any).
    pub fn factions(mut self, factions: u32) -> Self {
        self.factions = factions;
        self
    }

    /// The director tag that turns it on.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// The difficulty levels it applies at (0: 1 and 100).
    pub fn levels(mut self, lowest: u32, highest: u32) -> Self {
        self.lowest_level = lowest;
        self.highest_level = highest;
        self
    }

    /// Its priority; the game's rules use 0 to 9.
    pub fn priority(mut self, priority: u32) -> Self {
        self.priority = priority;
        self
    }

    /// The enemy budget's weight of the replacement (0: the replaced enemy's).
    pub fn budget(mut self, budget: f32) -> Self {
        self.budget = budget;
        self
    }

    /// A multiplier on the replaced enemy's cost (0 means 1).
    pub fn cost(mut self, cost: f32) -> Self {
        self.cost = cost;
        self
    }

    fn raw(&self) -> Option<RawEnemySwap> {
        if self.name.is_empty() {
            return None;
        }

        let name = cstring(&self.name)?;
        let tag = optional_cstring(self.tag.as_deref())?;

        let raw = HfEnemySwap {
            size: size_of::<HfEnemySwap>() as u32,
            factions: self.factions,
            name: name.as_ptr(),
            unit: self.unit,
            replacement: self.replacement,
            tag: cstr_ptr(&tag),
            lowest_level: self.lowest_level,
            highest_level: self.highest_level,
            priority: self.priority,
            budget: self.budget,
            cost: self.cost,
        };

        Some(RawEnemySwap {
            raw,
            _name: name,
            _tag: tag,
        })
    }
}

/// Keeps an [`EnemySwap`]'s data alive for the call.
struct RawEnemySwap {
    raw: HfEnemySwap,
    _name: CString,
    _tag: Option<CString>,
}

/// A group of a squad's members.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquadMember {
    /// The spawn group's name.
    pub group: String,
    /// How many of it the squad sends.
    pub count: u32,
}

impl SquadMember {
    /// `count` enemies of `group`.
    pub fn new(group: impl Into<String>, count: u32) -> Self {
        SquadMember {
            group: group.into(),
            count,
        }
    }
}

/// A new squad (`add_enemy_squad`): a mix of spawn groups the director may
/// send.
#[derive(Clone, Debug)]
pub struct EnemySquad {
    factions: u32,
    name: String,
    kind: u32,
    lowest_level: u32,
    highest_level: u32,
    lowest_players: u32,
    highest_players: u32,
    weight: f32,
    cost: f32,
    members: Vec<SquadMember>,
    with_tags: Vec<String>,
}

impl EnemySquad {
    /// A squad of `kind` (`HF_SQUAD_*`), named `name`.
    pub fn new(name: impl Into<String>, kind: u32) -> Self {
        EnemySquad {
            factions: 0,
            name: name.into(),
            kind,
            lowest_level: 0,
            highest_level: 0,
            lowest_players: 0,
            highest_players: 0,
            weight: 0.0,
            cost: 0.0,
            members: Vec::new(),
            with_tags: Vec::new(),
        }
    }

    /// The rosters it joins; each must have every group.
    pub fn factions(mut self, factions: u32) -> Self {
        self.factions = factions;
        self
    }

    /// The difficulty levels it is sent at, 1 to 10 (0: no bound).
    pub fn levels(mut self, lowest: u32, highest: u32) -> Self {
        self.lowest_level = lowest;
        self.highest_level = highest;
        self
    }

    /// The player counts it is sent at, 1 to 4 (0: no bound).
    pub fn players(mut self, lowest: u32, highest: u32) -> Self {
        self.lowest_players = lowest;
        self.highest_players = highest;
        self
    }

    /// Its share of the draw among the squads of its kind.
    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    /// A multiplier on its members' cost (0 means 1).
    pub fn cost(mut self, cost: f32) -> Self {
        self.cost = cost;
        self
    }

    /// Its members: up to 8 groups, 32 enemies in all.
    pub fn members<I>(mut self, members: I) -> Self
    where
        I: IntoIterator<Item = SquadMember>,
    {
        self.members = members.into_iter().collect();
        self
    }

    /// Director tags it is sent only while one of them is on.
    pub fn with_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.with_tags = tags.into_iter().map(Into::into).collect();
        self
    }

    fn raw(&self) -> Option<RawEnemySquad> {
        if self.name.is_empty() || self.members.len() > 8 {
            return None;
        }
        // A pool, not a squad, so the outpost kind may count past the limit.
        let total: u64 = self
            .members
            .iter()
            .map(|member| u64::from(member.count))
            .sum();
        if self.kind != HF_SQUAD_OUTPOST && total > 32 {
            return None;
        }

        let name = cstring(&self.name)?;
        let (with_tags, with_tag_strings) = cstring_array::<8>(&self.with_tags)?;

        let mut member_strings = Vec::with_capacity(self.members.len());
        let mut members = [HfEnemySquad__bindgen_ty_1 {
            group: ptr::null(),
            count: 0,
        }; 8];
        for (slot, member) in members.iter_mut().zip(&self.members) {
            let group = cstring(&member.group)?;
            *slot = HfEnemySquad__bindgen_ty_1 {
                group: group.as_ptr(),
                count: member.count,
            };
            member_strings.push(group);
        }

        let raw = HfEnemySquad {
            size: size_of::<HfEnemySquad>() as u32,
            factions: self.factions,
            name: name.as_ptr(),
            kind: self.kind,
            lowest_level: self.lowest_level,
            highest_level: self.highest_level,
            lowest_players: self.lowest_players,
            highest_players: self.highest_players,
            weight: self.weight,
            cost: self.cost,
            members,
            with_tags,
        };

        Some(RawEnemySquad {
            raw,
            _name: name,
            _members: member_strings,
            _with_tags: with_tag_strings,
        })
    }
}

/// Keeps an [`EnemySquad`]'s data alive for the call.
struct RawEnemySquad {
    raw: HfEnemySquad,
    _name: CString,
    _members: Vec<CString>,
    _with_tags: Vec<CString>,
}

impl HellForgeApi {
    /// Registers a new entity from its definition block (call from
    /// `hellforge_mod_init`).
    ///
    /// Registering the same block again returns the same entity. Returns the
    /// entity, or 0 on failure.
    pub fn register_entity(&self, entity: &EntityDef) -> HfRef {
        if !self.supports(6) {
            return 0;
        }

        let Some(register_entity) = self.raw_api().register_entity else {
            return 0;
        };
        let Some(raw) = entity.raw() else {
            return 0;
        };

        unsafe { register_entity(self.mod_handle(), &raw.raw) }
    }

    /// Adds an enemy to the spawn director's rosters (call from
    /// `hellforge_mod_init`).
    ///
    /// Its rows are made once the entity data loads. Returns `true` when
    /// added, `false` when refused.
    pub fn add_enemy(&self, enemy: &Enemy) -> bool {
        if !self.supports(17) {
            return false;
        }

        let Some(add_enemy) = self.raw_api().add_enemy else {
            return false;
        };
        let Some(raw) = enemy.raw() else {
            return false;
        };

        unsafe { add_enemy(self.mod_handle(), &raw.raw) == 0 }
    }

    /// Adds a replacement rule to the spawn director (call from
    /// `hellforge_mod_init`).
    ///
    /// Returns `true` when added, `false` when refused.
    pub fn add_enemy_swap(&self, swap: &EnemySwap) -> bool {
        if !self.supports(17) {
            return false;
        }

        let Some(add_enemy_swap) = self.raw_api().add_enemy_swap else {
            return false;
        };
        let Some(raw) = swap.raw() else {
            return false;
        };

        unsafe { add_enemy_swap(self.mod_handle(), &raw.raw) == 0 }
    }

    /// Adds a squad to the spawn director (call from `hellforge_mod_init`).
    ///
    /// Its rows are made with the enemies'. Returns `true` when added,
    /// `false` when refused.
    pub fn add_enemy_squad(&self, squad: &EnemySquad) -> bool {
        if !self.supports(17) {
            return false;
        }

        let Some(add_enemy_squad) = self.raw_api().add_enemy_squad else {
            return false;
        };
        let Some(raw) = squad.raw() else {
            return false;
        };

        unsafe { add_enemy_squad(self.mod_handle(), &raw.raw) == 0 }
    }

    /// Queues a deferred copy of `field` from `from` onto `entity`.
    ///
    /// Returns `true` when queued, `false` when refused.
    pub fn copy_field(&self, entity: HfRef, from: HfRef, field: &Field) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(copy_field) = self.raw_api().copy_field else {
            return false;
        };
        let Some(field) = field.raw() else {
            return false;
        };

        unsafe { copy_field(self.mod_handle(), entity, from, &field.raw) == 0 }
    }

    /// Queues a deferred set of `field` on `entity`.
    ///
    /// Returns `true` when queued, `false` when refused.
    pub fn set_field(&self, entity: HfRef, field: &Field, value: Value) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(set_field) = self.raw_api().set_field else {
            return false;
        };
        let Some(field) = field.raw() else {
            return false;
        };
        let value = value.raw();

        unsafe { set_field(self.mod_handle(), entity, &field.raw, &value) == 0 }
    }

    /// Queues a deferred change to `entity`'s tags.
    ///
    /// Returns `true` when queued, `false` when refused.
    pub fn set_tag(&self, entity: HfRef, tag: u64, present: bool) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(set_tag) = self.raw_api().set_tag else {
            return false;
        };

        unsafe { set_tag(self.mod_handle(), entity, tag, present as i32) == 0 }
    }

    /// Queues a deferred mount of `carried` in `entity`'s `slot`.
    ///
    /// Returns `true` when queued, `false` when refused.
    pub fn mount(&self, entity: HfRef, slot: u32, carried: HfRef) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(mount) = self.raw_api().mount else {
            return false;
        };

        unsafe { mount(self.mod_handle(), entity, slot, carried) == 0 }
    }

    /// An entity's own record of `component`, checked against the layout the
    /// mod was built with.
    ///
    /// Returns `None` when the entity does not own the record, the layout is
    /// unknown, or the loader is too old. Reading or writing the returned
    /// pointer is the caller's responsibility.
    pub fn record(
        &self,
        entity: HfRef,
        component: &str,
        layout: u32,
        size: u32,
    ) -> Option<*mut std::ffi::c_void> {
        if !self.supports(6) {
            return None;
        }

        let component = cstring(component)?;
        let record = self.raw_api().record?;
        let address =
            unsafe { record(self.mod_handle(), entity, component.as_ptr(), layout, size) };

        (!address.is_null()).then_some(address)
    }

    /// Changes an existing entity from a definition block.
    ///
    /// Returns `true` when queued, `false` when refused.
    pub fn edit_entity(&self, edit: &EditDef) -> bool {
        if !self.supports(6) {
            return false;
        }

        let Some(edit_entity) = self.raw_api().edit_entity else {
            return false;
        };
        let Some(raw) = edit.raw() else {
            return false;
        };

        unsafe { edit_entity(self.mod_handle(), &raw.raw) == 0 }
    }

    /// Changes a field in the running game, kept for the rest of the session.
    ///
    /// `value` is `None` to undo this mod's live edit (or, with
    /// `HF_LIVE_BASE`, to restore the field's base value). Returns
    /// `HF_APPLIES_*`, or 0 when refused.
    pub fn set_live(&self, target: HfRef, field: &Field, value: Option<Value>, flags: u32) -> u32 {
        if !self.supports(6) {
            return 0;
        }

        let Some(set_live) = self.raw_api().set_live else {
            return 0;
        };
        let Some(field) = field.raw() else {
            return 0;
        };
        let value = value.map(Value::raw);
        let value = value
            .as_ref()
            .map_or(ptr::null(), |value| value as *const HfValue);

        unsafe { set_live(self.mod_handle(), target, &field.raw, value, flags) as u32 }
    }

    /// Reads a field of the running game, found the way
    /// [`set_live`](Self::set_live) finds it.
    ///
    /// Returns the value now and its base, or `None` when it cannot be read.
    pub fn get_live(&self, target: HfRef, field: &Field) -> Option<LiveValue> {
        if !self.supports(6) {
            return None;
        }

        let get_live = self.raw_api().get_live?;
        let field = field.raw()?;
        let mut out: HfLiveValue = unsafe { std::mem::zeroed() };

        (unsafe { get_live(self.mod_handle(), target, &field.raw, &mut out) } != 0)
            .then(|| LiveValue::from_raw(&out))
    }
}

/// A C string for `value`, or `None` when it has an interior NUL byte.
fn optional_cstring(value: Option<&str>) -> Option<Option<CString>> {
    match value {
        Some(value) => cstring(value).map(Some),
        None => Some(None),
    }
}

fn cstr_ptr(value: &Option<CString>) -> *const c_char {
    value.as_ref().map_or(ptr::null(), |value| value.as_ptr())
}

/// The zero entry that ends a copy or set list.
fn empty_field() -> HfField {
    HfField {
        component: ptr::null(),
        layout: 0,
        offset: 0,
        size: 0,
        type_: 0,
        line: 0,
    }
}

/// A slice's pointer, or null when it is empty (the C API's "none").
fn slice_ptr<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

/// A tag list ending in 0, or empty when there are no tags.
fn terminated_tags(tags: &[u64]) -> Vec<u64> {
    let mut tags = tags.to_vec();
    if !tags.is_empty() {
        tags.push(0);
    }
    tags
}

/// A fixed array of up to `N` C string pointers, padded with nulls.
fn cstring_array<const N: usize>(values: &[String]) -> Option<([*const c_char; N], Vec<CString>)> {
    if values.len() > N {
        return None;
    }

    let strings: Vec<CString> = values
        .iter()
        .map(|value| cstring(value))
        .collect::<Option<_>>()?;
    let mut pointers = [ptr::null(); N];
    for (slot, value) in pointers.iter_mut().zip(&strings) {
        *slot = value.as_ptr();
    }

    Some((pointers, strings))
}

/// A component list ending in `{NULL}`, or empty when there are no parts.
fn parts_raw(parts: &[EntityPart]) -> Option<(Vec<CString>, Vec<HfEntityPart>)> {
    let mut strings = Vec::with_capacity(parts.len());
    let mut raw = Vec::with_capacity(parts.len() + 1);
    for part in parts {
        let component = cstring(&part.component)?;
        raw.push(HfEntityPart {
            component: component.as_ptr(),
            from: part.from,
        });
        strings.push(component);
    }
    if !raw.is_empty() {
        raw.push(HfEntityPart {
            component: ptr::null(),
            from: 0,
        });
    }

    Some((strings, raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;

    fn field() -> Field {
        Field::new("WeaponDataComponentData", 1, 2, 4, HF_TYPE_F32).line(5)
    }

    #[test]
    fn field_builds_the_raw_struct() {
        let holder = field().raw().expect("a valid field");
        let raw = holder.raw;

        assert_eq!(raw.layout, 1);
        assert_eq!(raw.offset, 2);
        assert_eq!(raw.size, 4);
        assert_eq!(raw.type_, HF_TYPE_F32);
        assert_eq!(raw.line, 5);
        assert!(!raw.component.is_null());
    }

    #[test]
    fn values_round_trip() {
        let values = [
            Value::U8(1),
            Value::U16(2),
            Value::U32(3),
            Value::I32(-4),
            Value::F32(5.5),
            Value::U64(6),
            Value::Other {
                type_: 99,
                number: 7.5,
                u64_: 8,
            },
        ];

        for value in values {
            let raw = value.raw();
            assert_eq!(Value::from_raw(&raw), value);
        }
    }

    #[test]
    fn live_value_copies_the_record() {
        let mod_id = CString::new("mod.id").unwrap();
        let raw = HfLiveValue {
            now: Value::F32(1.0).raw(),
            base: Value::F32(2.0).raw(),
            mod_: mod_id.as_ptr(),
        };
        let live = LiveValue::from_raw(&raw);

        assert_eq!(live.now, Value::F32(1.0));
        assert_eq!(live.base, Value::F32(2.0));
        assert_eq!(live.mod_id.as_deref(), Some("mod.id"));

        let live = LiveValue::from_raw(&HfLiveValue {
            now: Value::U8(0).raw(),
            base: Value::U8(0).raw(),
            mod_: ptr::null(),
        });
        assert!(live.mod_id.is_none());
    }

    #[test]
    fn entity_def_terminates_its_lists() {
        let def = EntityDef::new("mod/entity")
            .base(7)
            .model_from(8)
            .unit("mod/unit")
            .behaviour(Behaviour::new(694))
            .copy(CopyField::new(9, field()))
            .set(SetField::new(field(), Value::F32(1.0)))
            .add_tags([10, 11])
            .remove_tags([12])
            .own_all(true)
            .title("Title")
            .designation("E-1")
            .description("Description")
            .parts([EntityPart::new("MountComponentData", 13)]);
        let holder = def.raw().expect("a valid entity");
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfEntityDef>() as u32);
        assert_eq!(raw.base, 7);
        assert_eq!(raw.model_from, 8);
        assert_eq!(raw.own_all, 1);
        assert!(!raw.name.is_null());
        assert!(!raw.unit.is_null());
        assert!(!raw.behaviour.is_null());
        assert!(!raw.copy.is_null());
        assert!(!raw.set.is_null());
        assert!(!raw.add_tags.is_null());
        assert!(!raw.remove_tags.is_null());
        assert!(!raw.title.is_null());
        assert!(!raw.designation.is_null());
        assert!(!raw.description.is_null());
        assert!(!raw.parts.is_null());
        assert_eq!(unsafe { *raw.add_tags.add(2) }, 0);
        assert_eq!(unsafe { *raw.remove_tags.add(1) }, 0);
        assert!(unsafe { (*raw.parts.add(1)).component.is_null() });
        assert_eq!(unsafe { (*raw.copy).from }, 9);
        assert_eq!(unsafe { (*raw.set).value.type_ }, HF_TYPE_F32);
        assert_eq!(unsafe { (*raw.copy.add(1)).from }, 0);
        assert!(unsafe { (*raw.set.add(1)).field.component.is_null() });
    }

    #[test]
    fn entity_def_carries_a_mount() {
        let def = EntityDef::new("mod/entity")
            .mount(MountDef::new(0).entity(EntityDef::new("mod/turret").base(1)));
        let holder = def.raw().expect("a valid entity");
        let mount = unsafe { &*holder.raw.mount };

        assert_eq!(mount.slot, 0);
        assert!(!mount.entity.is_null());
        assert_eq!(unsafe { (*mount.entity).base }, 1);
    }

    #[test]
    fn edit_def_builds_its_lists() {
        let edit = EditDef::new(7)
            .copy(CopyField::new(8, field()))
            .set(SetField::new(field(), Value::U32(9)))
            .add_tags([10])
            .remove_tags([11])
            .mount(MountDef::new(2).resource(12));
        let holder = edit.raw().expect("a valid edit");
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfEditDef>() as u32);
        assert_eq!(raw.entity, 7);
        assert!(!raw.copy.is_null());
        assert!(!raw.set.is_null());
        assert_eq!(unsafe { *raw.add_tags.add(1) }, 0);
        assert_eq!(unsafe { (*raw.mount).resource }, 12);
    }

    #[test]
    fn enemy_builds_its_arrays() {
        let enemy = Enemy::new("mod/enemy", 7)
            .factions(1)
            .like(8)
            .weight(2.0)
            .levels(1, 10)
            .group("Scavenger")
            .weights([1.0; 10])
            .cost(6.0)
            .budget(3.0)
            .alive_cap(4)
            .size_class(1)
            .flags(2)
            .with_tags(["tag"])
            .without_tags(["other"])
            .packages([9, 10]);
        let holder = enemy.raw().expect("a valid enemy");
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfEnemy>() as u32);
        assert_eq!(raw.unit, 7);
        assert_eq!(raw.like, 8);
        assert_eq!(raw.weights, [1.0; 10]);
        assert_eq!(raw.packages, [9, 10]);
        assert!(!raw.name.is_null());
        assert!(!raw.group.is_null());
        assert!(!raw.with_tags[0].is_null());
        assert!(raw.with_tags[1].is_null());
        assert!(!raw.without_tags[0].is_null());
        assert!(raw.without_tags[1].is_null());
    }

    #[test]
    fn enemy_squad_builds_its_members() {
        let squad = EnemySquad::new("mod/squad", 1)
            .factions(1)
            .levels(1, 10)
            .players(1, 4)
            .weight(2.0)
            .cost(3.0)
            .members([
                SquadMember::new("Scavenger", 4),
                SquadMember::new("Charger", 2),
            ])
            .with_tags(["tag"]);
        let holder = squad.raw().expect("a valid squad");
        let raw = &holder.raw;

        assert_eq!(raw.size, size_of::<HfEnemySquad>() as u32);
        assert_eq!(raw.kind, 1);
        assert_eq!(raw.members[0].count, 4);
        assert_eq!(raw.members[1].count, 2);
        assert!(!raw.members[0].group.is_null());
        assert!(!raw.members[1].group.is_null());
        assert!(raw.members[2].group.is_null());
        assert!(!raw.with_tags[0].is_null());
        assert!(raw.with_tags[1].is_null());
    }

    #[test]
    fn documented_limits_are_refused() {
        assert!(EntityDef::new("").raw().is_none());
        assert!(EntityDef::new("mod/entity").raw().is_some());
        assert!(Enemy::new("", 1).raw().is_none());
        assert!(
            Enemy::new("mod/enemy", 1)
                .with_tags(["1", "2", "3", "4", "5"])
                .raw()
                .is_none()
        );
        assert!(
            Enemy::new("mod/enemy", 1)
                .with_tags(["1", "2", "3", "4"])
                .raw()
                .is_some()
        );
        assert!(EnemySwap::new("", 1, 2).raw().is_none());
        assert!(
            EnemySquad::new("mod/squad", 1)
                .members((0..9).map(|_| SquadMember::new("g", 1)))
                .raw()
                .is_none()
        );
        assert!(
            EnemySquad::new("mod/squad", 1)
                .members((0..8).map(|_| SquadMember::new("g", 1)))
                .raw()
                .is_some()
        );
        assert!(
            EnemySquad::new("mod/squad", 1)
                .members([SquadMember::new("g", 33)])
                .raw()
                .is_none()
        );
        assert!(
            EnemySquad::new("mod/squad", HF_SQUAD_OUTPOST)
                .members([SquadMember::new("g", 999)])
                .raw()
                .is_some()
        );
    }

    #[test]
    fn raw_layouts_match_the_header() {
        assert_eq!(size_of::<HfField>(), 24);
        assert_eq!(size_of::<HfValue>(), 24);
        assert_eq!(size_of::<HfLiveValue>(), 56);
        assert_eq!(size_of::<HfEntityDef>(), 136);
        assert_eq!(offset_of!(HfEntityDef, parts), 128);
        assert_eq!(size_of::<HfEditDef>(), 56);
        assert_eq!(size_of::<HfEnemy>(), 200);
        assert_eq!(size_of::<HfEnemySwap>(), 64);
        assert_eq!(size_of::<HfEnemySquad>(), 240);
    }
}
