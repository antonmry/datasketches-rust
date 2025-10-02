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

//! Theta sketch primitives and utilities.
//!
//! This module will grow to include the full Theta sketch implementation. For
//! now it focuses on describing the serialized preamble layout so the Rust port
//! can interoperate with the Java reference implementation.

pub mod preamble;

use crate::Estimate;

pub use preamble::{ThetaFlags, ThetaPreamble, ThetaPreambleBytes};

/// Minimal placeholder for a Theta sketch, used to drive the first milestone.
#[derive(Default, Debug, Clone)]
pub struct ThetaSketch {
    samples: Vec<u64>,
}

impl ThetaSketch {
    /// Creates an empty Theta sketch placeholder.
    pub fn new() -> Self {
        Self {
            samples: Vec::new(),
        }
    }

    /// Adds a hashed item to the sketch.
    pub fn update(&mut self, hash: u64) {
        self.samples.push(hash);
    }
}

impl Estimate for ThetaSketch {
    type Output = usize;

    fn estimate(&self) -> Self::Output {
        self.samples.len()
    }
}
