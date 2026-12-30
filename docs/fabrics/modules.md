---
title: Modules
tier: Fabrics
audience: [author]
sources:
  - src/deps/wasm/HostFunctions.cpp
  - src/deps/wasm/Wasm_Instance.cpp
  - src/deps/wasm/Wasm_Timers.cpp
verified: 5c6bf69
nav:
  prev: fabrics/scene.md
  next: fabrics/panels.md
---

# Modules

A module is a WebAssembly program that a fabric runs. It builds the scene, moves things,
answers clicks, and talks to servers. This page writes one in Rust with the
[SneezeSDK](https://github.com/MetaversalCorp/SneezeSDK).

The SDK also covers C, C++, C#, and AssemblyScript. **Use Rust if you have no reason not
to.** It is the only one that can receive panel clicks or move the camera so far, and
every example here is written in it.

---

## Set up

Install [Rust](https://rustup.rs), then add the WebAssembly target:

```bash
rustup target add wasm32-unknown-unknown
```

A module is a library with this `Cargo.toml`:

```toml
[package]
name = "spinner"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
sneeze = { git = "https://github.com/MetaversalCorp/SneezeSDK_Rust", tag = "v0.3.0" }

[profile.release]
opt-level = "s"
lto = true
```

**Do not use `sneeze = "0.2"` from crates.io.** That version is older than this
documentation, and its calls are different.

---

## A first module

This one shows a stool and turns it once every eight seconds.

```rust
#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use sneeze::*;

const TURN_SECONDS: f64 = 8.0;

thread_local!
{
   static STOOLS: RefCell<HashMap<u64, NODE>> = RefCell::new (HashMap::new ());
}

struct SPINNER;

impl INSTANCE for SPINNER
{
   fn Open (pHost: &HOST)
   {
      let mut pObject = SNEEZE_ABI_MAPOBJECT::Physical ();
      pObject.Name ("Stool").Reference ("assets/Stool.glb").Bound (0.3, 0.32, 0.43);

      let pStool = pHost.Fabric ().Node_Root (&pObject);

      if pStool.IsValid ()
      {
         STOOLS.with (|Stools| Stools.borrow_mut ().insert (pHost.Index (), pStool));
         pHost.Timer ().Interval (30, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_HZ, 0);
      }
      else
      {
         pHost.Console ().Error ("spinner: the stool was refused");
      }
   }

   fn Close (pHost: &HOST)
   {
      STOOLS.with (|Stools| Stools.borrow_mut ().remove (&pHost.Index ()));
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, _qwParam: u64)
   {
      // Take the angle from the clock, not from a count of ticks, so a late tick
      // does not slow the stool down. Performance ().Now () is in units of 100 ns.
      let dSeconds = pHost.Performance ().Now () as f64 / 10_000_000.0;
      let dHalf    = dSeconds / TURN_SECONDS * std::f64::consts::PI;

      STOOLS.with (|Stools|
      {
         if let Some (pStool) = Stools.borrow ().get (&pHost.Index ())
         {
            pStool.Rotation_Set (0.0, 0.0, dHalf.sin (), dHalf.cos ());
         }
      });
   }
}

sneeze::instance! (SPINNER);
```

Build it:

```bash
cargo build --target wasm32-unknown-unknown --release --target-dir target
```

The module is `target/wasm32-unknown-unknown/release/spinner.wasm`. Put it where the
fabric's `sUrl` points and reload with **Ctrl+F5**. A plain reload may run the old module
from the cache.

---

## The hooks

Implement the ones you need. The browser calls them; your module never runs otherwise.

| Hook | When |
|---|---|
| `Init ()` | Once, when the module is loaded. |
| `Open (pHost)` | A fabric using the module opens. Build the scene here. |
| `Close (pHost)` | That fabric closes. Forget its state here. |
| `Shutdown ()` | Once, before the module is unloaded. |
| `Timer (pHost, twTimerIx, qwParam)` | A timer is due. |
| `Pointer (pHost, sId)` | A panel element was clicked. See [Panels](panels.md). |
| `Request (pHost, pRequest, bSuccess)` | An HTTP request finished. See [Real-Time Services](real-time.md). |
| `Socket_Opened`, `Socket_Received`, `Socket_Failed`, `Socket_Closed` | WebSocket events. |
| `Io_Opened`, `Io_Received`, `Io_Failed`, `Io_Closed`, `Io_Acked` | Socket.IO events. |

Three rules:

- **Keep state per fabric.** Fabrics in the same container share one running copy of a
  module, so one `static` value is shared between them. Key your state by
  `pHost.Index ()`, as above, and remove it in `Close`.
- **Return quickly.** There is no blocking wait and no thread of your own. Start something,
  return, and carry on in the hook that reports it.
- **Do not keep `pHost`.** Use the one each hook is given.

---

## What a module can call

Everything starts from `pHost`:

| Call | What it is for |
|---|---|
| `pHost.Fabric ()` | Create and remove nodes; hand the fabric to a map service. |
| `pHost.Data ()`, `pHost.Services ()` | Read those blocks of the fabric. See [Data and Storage](storage.md). |
| `pHost.Storage ()` | Remember things between visits. |
| `pHost.Network ()` | HTTP, WebSocket, and Socket.IO. |
| `pHost.Timer ()` | `Set` once, `Interval` repeatedly, `Clear`. Units: `MS`, `HZ`, or `TICK` (1/64 s). |
| `pHost.Console ()` | `Log`, `Info`, `Warn`, `Error`, and more, shown in the Inspector. |
| `pHost.Viewport ()` | Read and set the viewer's position and rotation. |
| `pHost.Chrono ()`, `pHost.Performance ()` | The wall clock; a steady clock for animation. |
| `pHost.Location ()`, `pHost.Container ()`, `pHost.Signature ()` | The fabric's address and identity. |

---

## Nodes from code

A builder makes the object, and `Fabric ()` turns it into a node:

```rust
let mut pObject = SNEEZE_ABI_MAPOBJECT::Physical ();
pObject.Parent (pRoot.Class (), pRoot.ObjectIx ())
       .Name ("Bucket")
       .Reference ("assets/Bucket.glb")
       .Position (0.0, 0.0, 0.428)
       .Bound (0.25, 0.24, 0.21);

let pBucket = pHost.Fabric ().Node_Open (&pObject);
```

- The first node is made with `Node_Root`, and a fabric has only one. Every other uses
  `Node_Open` and **must** name its `Parent`.
- The builders are `Physical`, `Panel`, `Light`, `Terrestrial`, `Celestial`, and `Root`.
  For a light, set `Type (1)` for a point light or `Type (2)` for a spot light.
- Always check `IsValid ()`. A refused node gives no other sign.
- `Node_Close (pNode)` removes a node and everything inside it.

A node can be changed while it is on screen, with `Position_Set`, `Rotation_Set`,
`Scale_Set`, `Scale_Axes_Set`, `Bound_Set`, `Name_Set`, `Resource_Set`, and `Panel_Set`.
The same names without `_Set` read the values back. `Model (&aByte)` shows a glTF model
your module generated or downloaded itself.

To build a whole tree written in the fabric instead, use
`pHost.Fabric ().Node_Map_Data ("Scene")`, which is all the stock `map.wasm` does. Its
source is [`examples/wasm/map`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/wasm/map).

---

## When a module does not run

| What you see | Why |
|---|---|
| `Failed to fetch WASM` in the Console | Wrong `sUrl`, or `sHash` does not match the file. |
| `Failed to load WASM` | Built for another target, or with an SDK the browser does not support. Use `wasm32-unknown-unknown` and SDK 0.3.0. |
| `Loaded WASM`, but no scene | It ran. Look for its own messages, check `IsValid ()`, and check that `Open` is spelled exactly so. |
| Nothing changes after a rebuild | The cache. Reload with **Ctrl+F5**. |

---

## See also

- [SneezeSDK](https://github.com/MetaversalCorp/SneezeSDK) -- the SDK's source.
- [`examples/wasm`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/wasm) -- seven complete modules.

---

[Building Fabrics](index.md) | [Home](../Home.md)
