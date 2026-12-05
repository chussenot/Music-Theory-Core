---
title: Future FFI Strategy
description: Whether the library should expose a C ABI, what it would look like, and why it is deferred.
status: planned
category: integration
tags:
  - integration
  - ffi
---

# Future FFI strategy

**Status: not implemented, and not scheduled.** The library is a Rust
crate with a Rust API. This page records how a foreign interface would
be approached, so that nothing done now closes the door.

## Is it needed?

Both consumers are Rust programs. M Studio is Rust throughout.
Sonomorph has a C engine, but its C side is the *callee*: Rust calls
into C, and the engine takes plain numbers. Nothing in C needs to call
music theory today.

A foreign interface becomes worth its cost when one of these appears:

| Trigger | Interface it calls for |
|---|---|
| A C or C++ host (an audio plugin, an engine) wants chord or scale logic | C ABI |
| A scripting layer for composition tools | Python bindings |
| A browser-based harmony tool | WebAssembly |

None is on the roadmap. The decision is revisited in phase 6
([roadmap](../roadmap/roadmap.md)).

## What makes it feasible later

The current design already has the properties a C ABI needs, and they
are kept on purpose:

- **Plain data.** Pitches and intervals are a few integers with no
  pointers, no lifetimes and no destructors. They map to C structs
  directly.
- **No global state.** There is nothing to initialize or tear down, and
  no threading contract beyond "values are immutable".
- **Errors as values.** A `Result` maps to a status code and an
  out-parameter; nothing panics on bad input.
- **Explicit conventions.** Every convention is an argument, so no
  configuration has to be smuggled through a hidden context.

## The shape it would take

A **separate crate**, `music-theory-core-ffi`, depending on the library.
The core crate stays free of `unsafe` and of `#[repr(C)]` concerns.

| Aspect | Approach |
|---|---|
| Location | Its own crate in a workspace; `cdylib` and `staticlib` |
| Types | `#[repr(C)]` mirror structs, converted at the boundary |
| Naming | A `mtc_` prefix: `mtc_spelled_pitch_transpose` |
| Errors | An integer status return; results through out-pointers |
| Strings | Caller-provided buffers with a length; no allocation crossing the boundary |
| Variable-length results | Caller-provided arrays with capacity, returning the count needed |
| Header | Generated with `cbindgen`, checked in, verified in CI |
| Panics | Caught at the boundary; never unwound into C |
| Versioning | A `mtc_abi_version()` function; the ABI versioned separately from the Rust API |

The core types would deliberately *not* be made `#[repr(C)]` themselves.
Mirror structs let the Rust representation change (for instance to pack
a pitch more tightly) without breaking the ABI.

## What to avoid meanwhile

To keep this option open, the core crate does not:

- Put a `String`, `Vec` or reference inside a pitch or interval type.
- Rely on generics or trait objects in the signatures of basic
  operations.
- Introduce global or thread-local configuration.

The planned modules will have variable-length values (a progression, a
list of candidates). Those are the parts an FFI layer would expose
through caller-provided buffers or opaque handles, and their design will
note which.

## Other bindings

| Target | Likely tool | Note |
|---|---|---|
| Python | PyO3, in its own crate | Natural for composition scripting; a thin wrapper over the Rust API rather than over the C ABI |
| WebAssembly | `wasm-bindgen`, in its own crate | The core crate has no platform-specific code; a WebAssembly build is untested |
| C++ | The C ABI with a header-only wrapper | No direct C++ binding |

Each would be a separate crate with its own versioning, added when a
consumer needs it.
