---
title: Data and Storage
tier: Fabrics
audience: [author]
sources:
  - src/deps/wasm/HostFunctions.cpp
  - src/sneeze/storage/Silo.cpp
  - src/sneeze/storage/Unit.cpp
  - include/Storage.h
verified: 5c6bf69
nav:
  prev: fabrics/panels.md
  next: fabrics/real-time.md
---

# Data and Storage

A module has three places to read from. All of them hand it **JSON text**.

| Place | What it holds | Can the module change it? |
|---|---|---|
| `Data` | Whatever you wrote in the fabric's `Data` block | No |
| `Services` | The fabric's `Services` block | No |
| `Storage` | What the module saved, on the visitor's computer | Yes |

---

## Reading the fabric

```rust
use nanoserde::DeJson;

let nSpeed  = pHost.Data ().Get ("Settings.nSpeed").and_then (|sJson| sJson.parse::<i32> ().ok ()).unwrap_or (10);
let sTitle  = pHost.Data ().Get ("Settings.sTitle").and_then (|sJson| String::deserialize_json (&sJson).ok ()).unwrap_or_default ();
```

**A string arrives with its quotes on**: `"Hello"`, not `Hello`. Parse it as JSON, as the
second line does. `Get` returns `None` when there is nothing at that path.

Paths use dots for objects and brackets for lists: `Settings.aColor[2]`. An empty path is
the whole block. `pHost.Services ().Get ("Live")` takes a service's name and returns its
whole object.

The examples use [`nanoserde`](https://crates.io/crates/nanoserde) for JSON because it is
small. In `Cargo.toml`:

```toml
nanoserde = { version = "0.2.1", default-features = false, features = ["json"] }
```

---

## Remembering things

```rust
const SCOPE: eSNEEZE_ABI_SILO_SCOPE = eSNEEZE_ABI_SILO_SCOPE::kSNEEZE_ABI_SILO_SCOPE_PERMANENT_CONTAINER;

pHost.Storage ().Set (SCOPE, "Counter.nCount", "5");

let nCount = pHost.Storage ().Get (SCOPE, "Counter.nCount").and_then (|sJson| sJson.parse::<i64> ().ok ()).unwrap_or (0);
```

`Set` takes JSON text and returns `false` if it is not valid JSON. To save a string, save
it with its quotes. Objects along the path are made as needed.

| Scope | Shared with | Kept |
|---|---|---|
| `PERMANENT_CONTAINER` | This container's fabrics | Between visits |
| `PERMANENT_ORG` | All fabrics signed with the same key | Between visits |
| `TEMPORARY_CONTAINER` | This container's fabrics | Until the session ends |
| `TEMPORARY_ORG` | All fabrics signed with the same key | Until the session ends |

Two things to know:

- **An unsigned fabric loses its storage when its file changes.** Its identity comes from
  its content. This surprises people during development; the module may change freely, but
  editing the fabric starts it empty.
- **Storage belongs to one visitor on one computer.** For anything visitors share, or
  that must not be tampered with, use a [server](real-time.md).

---

## See also

- [Example 04](../examples/04-counter.md) saves a count.
- [MSF Fabric File Format](../spec/msf-fabric-file.md)

---

[Building Fabrics](index.md) | [Home](../Home.md)
