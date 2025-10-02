# Theta Sketch Design Notes

_Last updated: 2025-10-02 by Codex agent._

## Goals
- Provide an idiomatic Rust implementation of the Theta sketch family while preserving cross-language compatibility with Apache DataSketches.
- Match the Java serialization format so sketches can round-trip between ecosystems.
- Establish clear guidance for memory management and hashing choices before deep implementation work begins.

## Java Reference Overview
The Java codebase exposes several Theta variants (`UpdateSketch`, `CompactSketch`, `Union`, `AnotB`, concurrent flavors) that share a serialized preamble defined in `theta/PreambleUtil.java`. Key takeaways:
- Sketch states are serialized using little-endian byte order by default; multi-byte integers are stored in native order.
- The first 8 bytes contain the **preamble longs count**, **serialization version**, **family id**, **flags**, and a 16-bit **seed hash**.
- Update-style sketches include additional header fields (log nominal capacity, log array length, resize factor) before the hash table payload.
- Compact sketches have shorter preambles and store either a single hash, a compact hash array, or a compressed delta-encoded array depending on mode (exact, estimating, or compressed).
- Theta values are represented as 64-bit unsigned integers named `THETA_LONG`, derived from a floating-point theta but stored as long bits.

Understanding these layouts early lets the Rust implementation author byte-level compatibility tests against Java fixtures.

## Memory Layout Strategy
1. **Preamble struct mirrors Java fields**
   - `pre_longs: u8` (lower 6 bits) and `lg_rf: u8` (upper 2 bits) packed into byte 0.
   - `ser_ver: u8`, `family_id: u8`, `lg_nom_longs: u8`, `lg_arr_longs: u8`, `flags: u8` occupy bytes 1–5.
   - `seed_hash: u16` stored in bytes 6–7.
2. **Variant-specific payloads**
   - *Update / Alpha*: maintain a power-of-two hash table of `u64` entries with tombstones (0 value denotes empty). Need helpers for probing (linear or double hashing as Java uses open addressing with reserve).
   - *Compact exact*: store `count` followed by sorted hashes. Estimating adds `theta_long` before the array.
   - *Compressed*: record `entry_bits` and `num_entries_bytes` in bytes 3–4 with count encoded in variable-length integer before delta-compressed payload.
3. **Memory abstraction**
   - Introduce a `MemoryRegion` trait in `datasketches-core` to support heap-owned buffers and borrowed slices (similar to Java's `MemorySegment`).
   - Plan for zero-copy deserialization by referencing slices when possible, falling back to owned buffers for mutation.
4. **Endianness and alignment**
   - Assume little-endian platforms but enforce conversions using `byteorder` or `bytemuck` patterns to guarantee consistent output.
   - Align on 8-byte boundaries when reading/writing `u64` values to match Java's layout.

## Hashing Strategy
- Java Theta sketches expect 64-bit hash inputs, usually MurmurHash3 with a configurable seed (`DEFAULT_UPDATE_SEED`).
- Rust implementation should:
  1. Provide a default hasher producing the same 128-bit output as Java's `MurmurHash3.hash()` and extract the 64-bit `theta` hash consistent with upstream.
  2. Allow custom hashers for callers already handling consistent hashing.
  3. Expose seed configuration and compute the 16-bit `seed_hash` (per Java's `computeSeedHash`) for compatibility checks during deserialization.
- Investigate reusing the `murmur3` crate or implementing MurmurHash3 128-bit directly to control cross-language parity.

### Hashing Evaluation Plan
- Benchmark `murmur3::murmur3_x64_128` against Java's reference for a shared corpus; retain if bit-for-bit parity holds.
- If parity fails, port the Java implementation directly to Rust to ensure deterministic behaviour across languages.
- Document the chosen approach and seed-management nuances in module-level docs before exposing public hashing APIs.

## Interoperability Requirements
1. **Serialization round-trips**: Rust sketches must serialize to bytes identical to Java for equivalent states. Plan to:
   - Create golden test vectors by serializing representative Java sketches (empty, single item, exact, estimating) and storing them under `dev-fixtures/`.
   - Write Rust deserialization tests that compare header fields and payloads bit-for-bit.
2. **Seed validation**: On deserialization, verify the incoming `seed_hash` matches the configured seed; mismatch should produce an error (`SketchError::InvariantViolation`).
3. **Theta computation**: Mirror Java's theta update algorithm, ensuring `theta_long` saturates at `u64::MAX` for theta = 1.0. Maintain deterministic ordering for compact forms.
4. **Flag semantics**: Implement bitflags for compact, ordered, empty, single-item, read-only, big-endian toggles mirroring Java definitions.
5. **Version handling**: Support serialization version `5` (current in snapshot) first, but design parsing to reject unknown versions gracefully.

## Implementation Impact
- **Parsing/Encoding Modules**: Start with a `theta::preamble` module defining structs and conversion helpers. Use unit tests referencing byte arrays derived from `PreambleUtil` docs.
- **State Machine**: Represent states (`Empty`, `SingleItem`, `Compact`, `Update`) as distinct enums/structs to leverage Rust type safety.
- **API Surface**: Begin with `ThetaSketch` supporting `new`, `update`, `estimate`, `to_compact_bytes`, `from_bytes`.
- **Testing Plan**:
  - Property tests ensuring estimates match reference formulas given deterministic input.
  - Fuzz tests for deserialization to harden against malformed inputs.
  - Cross-language tests (Java vs Rust) using shared fixtures once tooling is available.

## Outstanding Questions
- Should the initial MVP forbid compressed compact sketches to simplify staging? (Likely yes; document as future work.)
- How will we expose unions and set operations? Possibly via separate structs built atop shared hash-table logic.
- Do we need concurrent variants in Rust? Defer until single-threaded path stabilizes.

## Next Actions
1. Extract exact header constants and flag bit positions into Rust constants mirroring `PreambleUtil`.
2. Prototype read-only deserialization for empty and single-item compact sketches using hand-crafted byte arrays.
3. Decide on hash crate or custom implementation and verify bit-for-bit parity with Java for a sample input set.
4. Extend `Agents.md` with any decisions made while implementing these steps.
