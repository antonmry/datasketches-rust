# datasketches-rust

Rust port of the Apache DataSketches core algorithms. The project aims to provide high-quality, interoperable sketch implementations that align with the Java reference while embracing idiomatic Rust design.

## Vision
- Offer practical, production-ready probabilistic data structures for Rust.
- Maintain binary interoperability with existing DataSketches tooling when feasible.
- Provide clear learning resources covering sketch theory, Rust internals, and porting rationale.

## Guiding Principles
- **Parity first**: start by matching behavior and accuracy of well-established Java sketches before adding Rust-only enhancements.
- **Safety and ergonomics**: leverage Rust ownership, generics, and error handling to offer a pleasant API without hiding algorithmic constraints.
- **Transparency**: document design decisions, trade-offs, and verification strategies as the port evolves.
- **Performance culture**: measure and publish latency, memory, and accuracy trade-offs for each sketch.

## Repository Layout (WIP)
```
datasketches-rust/
├── Cargo.toml
├── README.md
├── crates/
│   └── core/           # future home for shared primitives
├── examples/
├── notebooks/          # theory notes, design diagrams, benchmarking write-ups
└── scripts/
```

## Roadmap
1. **Milestone 0 – Foundations**
   - Establish crate structure (`core` crate with memory, serialization, and error utilities).
   - Define cross-language compatibility targets (e.g., byte layouts for Theta sketches).
   - Set up CI, formatting, linting, and baseline benchmarks.
2. **Milestone 1 – Theta Sketch MVP**
   - Parse and emit Java-compatible Theta sketch bytes.
   - Support update, union, and cardinality estimation APIs.
   - Validate against Java reference using golden snapshots and property tests.
3. **Milestone 2 – Quantiles Family (KLL / REQ)**
   - Port core quantile algorithms with configurable accuracy.
   - Provide streaming update APIs and compact representations.
   - Cross-check accuracy envelopes via shared test fixtures.
4. **Milestone 3 – HLL & CPC**
   - Implement high-cardinality sketches tuned for memory/performance trade-offs.
   - Add benchmarks comparing Rust vs Java throughput.
5. **Milestone 4 – Frequencies, Sampling, Tuple**
   - Expand coverage to remaining core sketch categories.
   - Publish best-practice guides for integrating sketches in Rust services.

## Learning Tracks
- Maintain a log of weekly learnings inside `notebooks/` (design notes, glossary, algorithm deep dives).
- Curate cross-links to Java source files, research papers, and blog posts per milestone.
- Capture Rust-specific insights (unsafe usage justification, trait choices) alongside the implementation.

## Getting Started
```bash
cargo fmt
cargo test
```
More setup scripts will land as the project structure stabilizes.

## License
Apache License, Version 2.0 (aligned with upstream DataSketches projects).
