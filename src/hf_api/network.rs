// Network field metadata and network/entity identity.

#![allow(dead_code)]

use super::{HellForgeApi, util::cstring};
use crate::rust_ffi::HfFieldType;

/// A network field type (`network_field_type`).
///
/// `kind` 1 is an integer of `bits` bits starting at `min` (range
/// `min .. min + 2^bits - 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldType {
    /// The field's kind; 1 is an integer.
    pub kind: i32,
    /// The integer's width, in bits.
    pub bits: i32,
    /// The integer's lowest value.
    pub min: i32,
}

impl FieldType {
    fn from_raw(raw: &HfFieldType) -> Self {
        FieldType {
            kind: raw.kind,
            bits: raw.bits,
            min: raw.min,
        }
    }

    fn raw(self) -> HfFieldType {
        HfFieldType {
            kind: self.kind,
            bits: self.bits,
            min: self.min,
        }
    }
}

impl HellForgeApi {
    /// Looks up a network field's type by name (after `HF_EVENT_NETWORK_READY`).
    ///
    /// Returns `None` when the field is unknown or the loader is too old.
    pub fn network_field_type(&self, name: &str) -> Option<FieldType> {
        let name = cstring(name)?;
        let network_field_type = self.raw_api().network_field_type?;

        let mut out: HfFieldType = unsafe { std::mem::zeroed() };
        let status = unsafe { network_field_type(name.as_ptr(), &mut out) };

        (status == 0).then(|| FieldType::from_raw(&out))
    }

    /// Widens an integer network field to `bits`, if it is exactly `expect`.
    ///
    /// Returns `true` when the type was widened (or already was); `false` when
    /// it was left alone or the field is unknown.
    pub fn set_network_field_bits(&self, name: &str, expect: FieldType, bits: i32) -> bool {
        let Some(name) = cstring(name) else {
            return false;
        };
        let Some(set_bits) = self.raw_api().set_network_field_bits else {
            return false;
        };

        unsafe { set_bits(self.mod_handle(), name.as_ptr(), expect.raw(), bits) == 0 }
    }

    /// Whether this machine simulates `entity`.
    ///
    /// `None` means there is no such entity; the loader is too old returns
    /// `Some(false)`.
    pub fn is_authority(&self, entity: u32) -> Option<bool> {
        if !self.supports(16) {
            return Some(false);
        }

        let is_authority = self.raw_api().is_authority?;

        match unsafe { is_authority(self.mod_handle(), entity) } {
            1 => Some(true),
            0 => Some(false),
            _ => None,
        }
    }

    /// The entity a network id names on this machine now.
    ///
    /// Returns `None` when the id names no entity, or the loader is too old.
    pub fn entity_of_network(&self, network: u32) -> Option<u32> {
        if !self.supports(16) {
            return None;
        }

        let entity_of_network = self.raw_api().entity_of_network?;
        let entity = unsafe { entity_of_network(self.mod_handle(), network) };

        (entity != u32::MAX).then_some(entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn field_type_round_trips() {
        let raw = HfFieldType {
            kind: 1,
            bits: 8,
            min: -2,
        };
        let field_type = FieldType::from_raw(&raw);

        assert_eq!(
            field_type,
            FieldType {
                kind: 1,
                bits: 8,
                min: -2,
            }
        );
        assert_eq!(field_type.raw().bits, 8);
    }

    #[test]
    fn field_type_layout_matches_the_header() {
        assert_eq!(size_of::<HfFieldType>(), 12);
    }
}
