// Stats fields the live-edit API cannot reach, and whose stats a lobby uses.

#![allow(dead_code)]

pub use super::entity::{LiveValue, Value};
use super::{HellForgeApi, util::cstring};
use crate::rust_ffi::{HfLiveValue, HfStat, HfValue};
use std::ffi::CString;
use std::ptr;

/// A stats field as the stats files and the launcher's schema name it
/// (`get_stat`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stat {
    /// Its kind (`"component"`, a settings table such as `"DamageInfo"`,
    /// `"EntityDelta"`, `"BoosterSettings"`).
    pub kind: String,
    /// The component (`""` for tables; `"<component>:<member>"` for an entity
    /// delta).
    pub component: String,
    /// The entity resource.
    pub resource: u64,
    /// A row id, or a delta's settings index.
    pub record: i64,
    /// The field's offset.
    pub offset: u32,
    /// `HF_TYPE_*`.
    pub type_: u32,
}

impl Stat {
    /// A stats field of `kind` in `component`.
    pub fn new(kind: impl Into<String>, component: impl Into<String>) -> Self {
        Stat {
            kind: kind.into(),
            component: component.into(),
            resource: 0,
            record: 0,
            offset: 0,
            type_: 0,
        }
    }

    /// The entity resource.
    pub fn resource(mut self, resource: u64) -> Self {
        self.resource = resource;
        self
    }

    /// A row id, or a delta's settings index.
    pub fn record(mut self, record: i64) -> Self {
        self.record = record;
        self
    }

    /// The field's offset.
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = offset;
        self
    }

    /// `HF_TYPE_*`.
    pub fn type_(mut self, type_: u32) -> Self {
        self.type_ = type_;
        self
    }

    fn raw(&self) -> Option<RawStat> {
        if self.kind.is_empty() {
            return None;
        }

        let kind = cstring(&self.kind)?;
        let component = cstring(&self.component)?;

        Some(RawStat {
            raw: HfStat {
                kind: kind.as_ptr(),
                component: component.as_ptr(),
                resource: self.resource,
                record: self.record,
                offset: self.offset,
                type_: self.type_,
            },
            _kind: kind,
            _component: component,
        })
    }
}

/// Keeps a [`Stat`]'s strings alive for the call.
struct RawStat {
    raw: HfStat,
    _kind: CString,
    _component: CString,
}

impl HellForgeApi {
    /// A stats field's value now and its base.
    ///
    /// Covers the fields [`get_live`](Self::get_live) cannot (entity deltas,
    /// for example). Returns `None` when the field is not in the snapshot or
    /// has not been read yet.
    pub fn get_stat(&self, stat: &Stat) -> Option<LiveValue> {
        if !self.supports(6) {
            return None;
        }

        let get_stat = self.raw_api().get_stat?;
        let stat = stat.raw()?;
        let mut out: HfLiveValue = unsafe { std::mem::zeroed() };

        (unsafe { get_stat(self.mod_handle(), &stat.raw, &mut out) } != 0)
            .then(|| LiveValue::from_raw(&out))
    }

    /// Changes a stats field live, where a stats file would write it at boot.
    ///
    /// `value` is `None` to restore the value from before this session's live
    /// change (or, with `HF_LIVE_BASE`, the base value). Returns
    /// `HF_APPLIES_RESPAWN`, or 0 when refused.
    pub fn set_stat(&self, stat: &Stat, value: Option<Value>, flags: u32) -> u32 {
        if !self.supports(9) {
            return 0;
        }

        let Some(set_stat) = self.raw_api().set_stat else {
            return 0;
        };
        let Some(stat) = stat.raw() else {
            return 0;
        };
        let value = value.map(Value::raw);
        let value = value
            .as_ref()
            .map_or(ptr::null(), |value| value as *const HfValue);

        unsafe { set_stat(self.mod_handle(), &stat.raw, value, flags) as u32 }
    }

    /// Whose stats the lobby plays with: `HF_STATS_HOST` or `HF_STATS_OWN`.
    pub fn stats_source(&self) -> u32 {
        if !self.supports(15) {
            return 0;
        }

        let Some(stats_source) = self.raw_api().stats_source else {
            return 0;
        };

        unsafe { stats_source(self.mod_handle()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn stat_builds_the_raw_struct() {
        let stat = Stat::new("component", "WeaponDataComponentData")
            .resource(1)
            .record(-2)
            .offset(3)
            .type_(4);
        let holder = stat.raw().expect("a valid stat");
        let raw = holder.raw;

        assert_eq!(raw.resource, 1);
        assert_eq!(raw.record, -2);
        assert_eq!(raw.offset, 3);
        assert_eq!(raw.type_, 4);
        assert!(!raw.kind.is_null());
        assert!(!raw.component.is_null());
    }

    #[test]
    fn an_empty_kind_is_refused() {
        assert!(Stat::new("", "component").raw().is_none());
        assert!(Stat::new("component", "").raw().is_some());
    }

    #[test]
    fn stat_layout_matches_the_header() {
        assert_eq!(size_of::<HfStat>(), 40);
    }
}
