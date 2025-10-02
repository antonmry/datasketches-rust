#![warn(missing_docs)]

//! Core primitives and placeholders for the `datasketches-rust` workspace.
//!
//! The goal of this crate is to centralize shared abstractions (memory,
//! serialization, error handling, traits) that algorithm-specific crates can
//! build on. The current contents are intentionally minimal and will evolve as
//! the Theta sketch MVP takes shape.

/// Common result alias used by sketch operations.
pub type SketchResult<T> = Result<T, SketchError>;

/// Error variants expected across sketch implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SketchError {
    /// Algorithm-specific invariant was violated.
    InvariantViolation(&'static str),
    /// Placeholder variant for features that will be implemented later.
    Unimplemented(&'static str),
}

/// Trait implemented by sketches that can emit an estimate.
pub trait Estimate {
    /// Type returned by the sketch when queried for an estimate.
    type Output;

    /// Returns the current estimate for the tracked metric.
    fn estimate(&self) -> Self::Output;
}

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

#[cfg(test)]
mod tests {
    use super::{Estimate, ThetaSketch};

    #[test]
    fn theta_sketch_counts_updates() {
        let mut sketch = ThetaSketch::new();
        sketch.update(1);
        sketch.update(2);
        assert_eq!(sketch.estimate(), 2);
    }
}
