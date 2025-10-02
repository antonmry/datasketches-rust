/*
 * Licensed to the Apache Software Foundation (ASF) under one
 * or more contributor license agreements.  See the NOTICE file
 * distributed with this work for additional information
 * regarding copyright ownership.  The ASF licenses this file
 * to you under the Apache License, Version 2.0 (the
 * "License"); you may not use this file except in compliance
 * with the License.  You may obtain a copy of the License at
 *
 *   http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing,
 * software distributed under the License is distributed on an
 * "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
 * KIND, either express or implied.  See the License for the
 * specific language governing permissions and limitations
 * under the License.
 */

//! Constants and helper types describing the Theta sketch serialized preamble.
//!
//! These definitions mirror the layout documented in the Java reference
//! implementation (see `theta/PreambleUtil.java`) and form the basis for upcoming
//! serialization and deserialization helpers in the Rust port.

use crate::SketchError;

/// Latest serialization version supported by the Java reference implementation.
pub const LATEST_SERIAL_VERSION: u8 = 5;

/// Default Theta family identifier for QuickSelect/Update sketches.
pub const FAMILY_ID_QUICKSELECT: u8 = 2;

/// Layout offsets for fields stored in the first 8 bytes of the serialized preamble.
pub struct ThetaPreambleBytes;

impl ThetaPreambleBytes {
    /// Byte index containing the number of longs present in the preamble (lower six bits).
    pub const PREAMBLE_LONGS: usize = 0;
    /// Bit offset for the log2 resize factor stored in the upper two bits of byte 0.
    pub const LG_RESIZE_FACTOR_BITS: u8 = 6;
    /// Mask isolating the lower six bits of byte 0.
    pub const PREAMBLE_LONGS_MASK: u8 = 0b00_111111;
    /// Mask isolating the two resize factor bits of byte 0.
    pub const LG_RESIZE_FACTOR_MASK: u8 = 0b11;
    /// Byte index containing the serialization version.
    pub const SER_VER: usize = 1;
    /// Byte index containing the family identifier.
    pub const FAMILY: usize = 2;
    /// Byte index containing the log2 nominal entries (update sketches only).
    pub const LG_NOMINAL_LONGS: usize = 3;
    /// Byte index containing the log2 backing array length (update sketches only).
    pub const LG_ARRAY_LONGS: usize = 4;
    /// Byte index containing the flag bitfield.
    pub const FLAGS: usize = 5;
    /// Byte index where the 16-bit seed hash begins.
    pub const SEED_HASH_START: usize = 6;
    /// Total byte width consumed by the base preamble header.
    pub const BASE_SIZE_BYTES: usize = 8;
}

/// Bitflags carried in the preamble `FLAGS` byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThetaFlags(pub u8);

impl ThetaFlags {
    /// Reserved flag, maintained for compatibility with older Java versions.
    pub const RESERVED: u8 = 1 << 0;
    /// Read-only flag (unused in current implementations but preserved for parity).
    pub const READ_ONLY: u8 = 1 << 1;
    /// Empty sketch marker.
    pub const EMPTY: u8 = 1 << 2;
    /// Compact representation marker.
    pub const COMPACT: u8 = 1 << 3;
    /// Ordered hashes marker.
    pub const ORDERED: u8 = 1 << 4;
    /// Single-item sketch marker.
    pub const SINGLE_ITEM: u8 = 1 << 5;

    /// Creates a flag container from the raw byte stored in the preamble.
    pub const fn from_byte(byte: u8) -> Self {
        Self(byte)
    }

    /// Returns the underlying bitfield.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// True when the EMPTY bit is set.
    pub const fn is_empty(self) -> bool {
        (self.0 & Self::EMPTY) != 0
    }

    /// True when the COMPACT bit is set.
    pub const fn is_compact(self) -> bool {
        (self.0 & Self::COMPACT) != 0
    }

    /// True when the ORDERED bit is set.
    pub const fn is_ordered(self) -> bool {
        (self.0 & Self::ORDERED) != 0
    }

    /// True when the SINGLE_ITEM bit is set.
    pub const fn is_single_item(self) -> bool {
        (self.0 & Self::SINGLE_ITEM) != 0
    }
}

/// Parsed representation of the first 8 bytes of a Theta sketch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThetaPreamble {
    /// Number of 64-bit words occupied by the preamble.
    pub preamble_longs: u8,
    /// Log2 resize factor encoded in the upper two bits of byte 0.
    pub lg_resize_factor: u8,
    /// Serialization version byte.
    pub serial_version: u8,
    /// Family identifier.
    pub family_id: u8,
    /// Log2 of nominal entries (update sketches only).
    pub lg_nominal_entries: u8,
    /// Log2 of backing array length (update sketches only).
    pub lg_array_length: u8,
    /// Flag bitfield parsed into a helper structure.
    pub flags: ThetaFlags,
    /// 16-bit seed hash derived from the update seed.
    pub seed_hash: u16,
}

impl ThetaPreamble {
    /// Creates a preamble description from individual components.
    pub const fn new(
        preamble_longs: u8,
        lg_resize_factor: u8,
        serial_version: u8,
        family_id: u8,
        lg_nominal_entries: u8,
        lg_array_length: u8,
        flags: ThetaFlags,
        seed_hash: u16,
    ) -> Self {
        Self {
            preamble_longs,
            lg_resize_factor,
            serial_version,
            family_id,
            lg_nominal_entries,
            lg_array_length,
            flags,
            seed_hash,
        }
    }

    /// Returns `true` if the serialized sketch marks itself empty.
    pub const fn is_empty(&self) -> bool {
        self.flags.is_empty()
    }

    /// Convenience accessor for the raw flag byte.
    pub const fn flags_byte(&self) -> u8 {
        self.flags.bits()
    }

    /// Parses a Theta preamble from the first 8 bytes of `input`.
    pub fn decode(input: &[u8]) -> crate::SketchResult<Self> {
        if input.len() < ThetaPreambleBytes::BASE_SIZE_BYTES {
            return Err(SketchError::InvariantViolation(
                "theta preamble requires at least 8 bytes",
            ));
        }

        let byte0 = input[ThetaPreambleBytes::PREAMBLE_LONGS];
        let preamble_longs = byte0 & ThetaPreambleBytes::PREAMBLE_LONGS_MASK;
        let lg_resize_factor = (byte0 >> ThetaPreambleBytes::LG_RESIZE_FACTOR_BITS)
            & ThetaPreambleBytes::LG_RESIZE_FACTOR_MASK;

        let serial_version = input[ThetaPreambleBytes::SER_VER];
        let family_id = input[ThetaPreambleBytes::FAMILY];
        let lg_nominal_entries = input[ThetaPreambleBytes::LG_NOMINAL_LONGS];
        let lg_array_length = input[ThetaPreambleBytes::LG_ARRAY_LONGS];
        let flags = ThetaFlags::from_byte(input[ThetaPreambleBytes::FLAGS]);
        let seed_hash = u16::from_le_bytes([
            input[ThetaPreambleBytes::SEED_HASH_START],
            input[ThetaPreambleBytes::SEED_HASH_START + 1],
        ]);

        Ok(Self::new(
            preamble_longs,
            lg_resize_factor,
            serial_version,
            family_id,
            lg_nominal_entries,
            lg_array_length,
            flags,
            seed_hash,
        ))
    }

    /// Encodes the preamble fields into an 8-byte array using the Java layout.
    pub fn encode(&self) -> [u8; ThetaPreambleBytes::BASE_SIZE_BYTES] {
        let mut bytes = [0u8; ThetaPreambleBytes::BASE_SIZE_BYTES];
        self.write_into(&mut bytes);
        bytes
    }

    /// Writes the preamble into the provided buffer.
    pub fn write_into(&self, target: &mut [u8]) {
        assert!(
            target.len() >= ThetaPreambleBytes::BASE_SIZE_BYTES,
            "target buffer too small for theta preamble"
        );

        let byte0 = (self.preamble_longs & ThetaPreambleBytes::PREAMBLE_LONGS_MASK)
            | ((self.lg_resize_factor & ThetaPreambleBytes::LG_RESIZE_FACTOR_MASK)
                << ThetaPreambleBytes::LG_RESIZE_FACTOR_BITS);
        target[ThetaPreambleBytes::PREAMBLE_LONGS] = byte0;
        target[ThetaPreambleBytes::SER_VER] = self.serial_version;
        target[ThetaPreambleBytes::FAMILY] = self.family_id;
        target[ThetaPreambleBytes::LG_NOMINAL_LONGS] = self.lg_nominal_entries;
        target[ThetaPreambleBytes::LG_ARRAY_LONGS] = self.lg_array_length;
        target[ThetaPreambleBytes::FLAGS] = self.flags_byte();
        let seed_bytes = self.seed_hash.to_le_bytes();
        target[ThetaPreambleBytes::SEED_HASH_START] = seed_bytes[0];
        target[ThetaPreambleBytes::SEED_HASH_START + 1] = seed_bytes[1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_encode_decode() {
        let preamble = ThetaPreamble::new(
            3,
            2,
            LATEST_SERIAL_VERSION,
            FAMILY_ID_QUICKSELECT,
            12,
            11,
            ThetaFlags::from_byte(ThetaFlags::COMPACT | ThetaFlags::ORDERED),
            0xBEEF,
        );

        let bytes = preamble.encode();
        let decoded = ThetaPreamble::decode(&bytes).expect("decode must succeed");
        assert_eq!(decoded, preamble);
    }

    #[test]
    fn decode_rejects_short_input() {
        let data = [0u8; ThetaPreambleBytes::BASE_SIZE_BYTES - 1];
        let err = ThetaPreamble::decode(&data).expect_err("should fail");
        assert!(matches!(err, SketchError::InvariantViolation(_)));
    }

    #[test]
    #[should_panic(expected = "target buffer too small")]
    fn write_into_panics_when_buffer_too_small() {
        let preamble = ThetaPreamble::new(
            1,
            0,
            LATEST_SERIAL_VERSION,
            FAMILY_ID_QUICKSELECT,
            0,
            0,
            ThetaFlags::from_byte(ThetaFlags::EMPTY),
            0,
        );

        let mut buf = [0u8; ThetaPreambleBytes::BASE_SIZE_BYTES - 1];
        preamble.write_into(&mut buf);
    }
}
