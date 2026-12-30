---
title: AI Guide
tier: Fabrics
audience: [author, ai]
sources:
  - src/context/scene/RmcObject.cpp
  - src/context/scene/Scene.cpp
  - src/deps/wasm/HostFunctions.cpp
verified: 5c6bf69
nav:
  prev: fabrics/testing.md
---

# AI Guide to Building Fabrics

This page is written for AI models that build spatial fabrics, and is complete enough to
work from alone. **People:** paste it, or its address, into your assistant before you ask
for a fabric.

You were probably not trained on this format. Do not fill gaps from glTF, three.js, USD,
HTML, or older fabric examples. If something is not on this page or the pages it links to,
say that you do not know.

---

## Rules

1. A fabric is JSON. **It shows nothing without a module** in `Modules`.
2. For a fixed scene, use the stock `map.wasm` and put the node tree at `Data.Scene`. Write
   a module only for behavior.
3. **Z is up.** +X forward, +Y left, +Z up. Metres. Quaternions are `[x, y, z, w]`.
4. Positions are relative to the parent node.
5. **The browser reports no node mistakes.** It ignores unknown keys. Use only keys listed
   here, and run `node tools/validate-fabric.js <file>` after every edit.
6. Colours are `"RRGGBB"`, with no `#` and no `0x`.
7. Write `dd3Bound` on every node.
8. Write modules in Rust with SneezeSDK **0.3.0 from git**, never `sneeze` 0.2 from
   crates.io.
9. Panel pages are RML, not HTML. Set `display` on every element, and `font-family: Inter`.
   A page is 512dp tall whatever the panel's size, and what does not fit is cut off. Add up the
   lines (1.2 times the font size each), margins, and padding.
10. A fabric's nodes come from the module's own calls, from `Data`, or from a map service.
    Never mix a map service with either of the others.
11. Never put a secret in a fabric or a module. Visitors can read both.

**These belong to the retired format. Never write them:** `Head`, `Self`, `"P-?"`, `Name`,
`Transform`, `Position`, `Rotation`, `aChildren`, `Children`, `Properties`, `Type.bType`,
`fColor`, and `Services` as an array.

---

## Choose the approach

| Request | Build |
|---|---|
| "Show these models" | Fabric only, with `map.wasm` |
| "Make it move, or respond to clicks" | Fabric and Rust module |
| "Remember my score" | Module with `Storage` |
| "Show live data", "multiplayer", "chat" | Module and a WebSocket server |
| "Use this web API" | Module with an HTTP request; through your own server if it needs a key |
| "Combine these fabrics" | Nodes with `sAttachment` |

---

## Fabric file

```json
{
   "Container": "my-garden",
   "Services": {},
   "Modules": [ { "sUrl": "wasm/map.wasm" } ],
   "Primary":
   {
      "Camera":      { "dp3Position": [-4.0, 0.0, 1.6], "dq4Rotation": [0.0, 0.0, 0.0, 1.0] },
      "Ambient":     { "fBrightness": 0.4, "rgbColor": "FFFFFF" },
      "Directional": { "fBrightness": 0.6, "rgbColor": "FFFFFF", "dq4Rotation": [0.0, 0.5808, 0.6663, 0.468] }
   },
   "Data":
   {
      "Scene":
      {
         "sType": "physical",
         "wsName": "Garden",
         "dd3Bound": [4.0, 4.0, 3.0],
         "aChild":
         [
            { "sType": "physical", "wsName": "Stool", "Resource": { "sReference": "assets/Stool.glb" }, "dp3Position": [0.0, 0.0, 0.0], "dd3Bound": [0.3, 0.32, 0.43] },
            { "sType": "point-light", "wsName": "Lamp", "dp3Position": [0.0, 0.0, 2.5], "fBrightness": 10.0, "rgbColor": "FFE0B0", "dd3Bound": [0.1, 0.1, 0.1] }
         ]
      }
   }
}
```

- `Container`: required. Any name; it keeps the fabric's storage apart from others'.
- `Services`: an **object** keyed by name.
- `Modules[].sHash`: `sha256-` and lowercase hex. Leave it out until publishing.
- `Primary`: used only when the fabric is opened directly. The camera looks along +X. If
  you write `Directional`, write `Ambient` too.
- Relative URLs resolve against the fabric's address. `ws://`, `wss://`, and Socket.IO
  addresses must be absolute.

## Node keys

| Key | Value |
|---|---|
| `sType` | `physical`, `panel`, `point-light`, `spot-light`; planets and places are in [the specification](../spec/msf-node-tree.md) |
| `wsName` | Name, at most 47 characters |
| `Resource.sReference` | glTF or GLB, at most 127 bytes |
| `dp3Position` | `[x, y, z]` |
| `dq4Rotation` | `[x, y, z, w]`; turning left by `a` is `[0, 0, sin (a/2), cos (a/2)]` |
| `dd3Scale` | `[x, y, z]` |
| `dd3Bound` | Size before scaling: `[x width, y width, z height]`, standing on the origin. A panel's is `[thickness, width, height]`. |
| `aChild` | Child nodes |
| `sAttachment` | Another fabric's URL. Then write no `Resource` and no `aChild`. |
| `fBrightness`, `rgbColor` | Lights: candela, and colour |
| `fAngleOpening`, `fAngleFalloff` | Spot lights: degrees. The light shines along its +X. |
| `sBillboard` | Panels: `world` (default, faces the viewer) or `off` (faces its own +X) |

Convert Y-up positions `[x, y, z]` to `[x, -z, y]`. Do not turn glTF models; the browser
stands them up.

---

## Module template

`Cargo.toml`:

```toml
[package]
name = "garden"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
sneeze = { git = "https://github.com/MetaversalCorp/SneezeSDK_Rust", tag = "v0.3.0" }
nanoserde = { version = "0.2.1", default-features = false, features = ["json"] }

[profile.release]
opt-level = "s"
lto = true
```

`src/lib.rs`, with every part most fabrics need: nodes, a panel, clicks, storage, and a
WebSocket that reconnects:

```rust
#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use nanoserde::DeJson;
use sneeze::*;

const SCOPE: eSNEEZE_ABI_SILO_SCOPE = eSNEEZE_ABI_SILO_SCOPE::kSNEEZE_ABI_SILO_SCOPE_PERMANENT_CONTAINER;

#[derive(DeJson)]
struct SERVICE { sConnect: String }

struct STATE
{
   pPanel:   NODE,
   pSocket:  Option<SOCKET>,
   sConnect: Option<String>,
   nCount:   i64,
}

// One module instance serves every fabric in its container: key state by Index.
thread_local! { static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ()); }

struct GARDEN;

impl INSTANCE for GARDEN
{
   fn Open (pHost: &HOST)
   {
      let mut pRootObject = SNEEZE_ABI_MAPOBJECT::Physical ();
      pRootObject.Name ("Stool").Reference ("assets/Stool.glb").Bound (0.3, 0.32, 0.43);
      let pRoot = pHost.Fabric ().Node_Root (&pRootObject);

      let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
      pPanelObject.Parent (pRoot.Class (), pRoot.ObjectIx ()).Name ("Panel").Position (0.0, 0.0, 0.55).Bound (0.0, 0.64, 0.36);
      let pPanel = pHost.Fabric ().Node_Open (&pPanelObject);

      if pPanel.IsValid ()
      {
         let nCount   = pHost.Storage ().Get (SCOPE, "nCount").and_then (|sJson| sJson.parse ().ok ()).unwrap_or (0);
         let sConnect = pHost.Services ().Get ("Live").and_then (|sJson| SERVICE::deserialize_json (&sJson).ok ()).map (|Service| Service.sConnect);

         let mut State = STATE { pPanel, pSocket: None, sConnect, nCount };
         Draw (&State);
         Connect (pHost, &mut State);
         STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), State));
      }
      else
      {
         pHost.Console ().Error ("garden: the panel was refused");
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   fn Pointer (pHost: &HOST, sId: &str)
   {
      if sId == "more"
      {
         With_State (pHost, |pState|
         {
            pState.nCount += 1;
            pHost.Storage ().Set (SCOPE, "nCount", &pState.nCount.to_string ());
            Draw (pState);

            if let Some (pSocket) = &pState.pSocket
            {
               pSocket.Send_Text ("{\"sAction\":\"click\"}");
            }
         });
      }
   }

   fn Socket_Received (pHost: &HOST, pSocket: SOCKET, _bBinary: bool, _nSize: i64)
   {
      let sText = pSocket.Recv_Text ();     // always take the message
      pHost.Console ().Log (&sText);
   }

   // Runs after a failure too.
   fn Socket_Closed (pHost: &HOST, pSocket: SOCKET, _nCode: i32, _bClean: bool)
   {
      pSocket.Free ();
      With_State (pHost, |pState| pState.pSocket = None);
      pHost.Timer ().Set (3000, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_MS, 1);
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, _qwParam: u64)
   {
      With_State (pHost, |pState| Connect (pHost, pState));
   }
}

fn With_State<F: FnOnce (&mut STATE)> (pHost: &HOST, fnUse: F)
{
   STATES.with (|States|
   {
      if let Some (pState) = States.borrow_mut ().get_mut (&pHost.Index ())
      {
         fnUse (pState);
      }
   });
}

fn Connect (pHost: &HOST, pState: &mut STATE)
{
   if let Some (sConnect) = &pState.sConnect
   {
      let pSocket = pHost.Network ().Socket_Open (sConnect);

      if pSocket.IsValid ()
      {
         pState.pSocket = Some (pSocket);
      }
   }
}

fn Draw (pState: &STATE)
{
   const STYLE: &str = "
      body  { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 32dp; background-color: #16191EE6; text-align: center; }
      #text { display: block; font-size: 96dp; }
      #more { display: inline-block; padding: 16dp 60dp; margin-top: 32dp; font-size: 48dp; background-color: #2F6FED; border-radius: 14dp; }
   ";

   pState.pPanel.Panel_Set (&format! (
      "<rml><head><style>{}</style></head><body><div id=\"card\"><div id=\"text\">{}</div><div id=\"more\">+1</div></div></body></rml>",
      STYLE, pState.nCount
   ));
}

sneeze::instance! (GARDEN);
```

Build: `rustup target add wasm32-unknown-unknown`, then
`cargo build --target wasm32-unknown-unknown --release --target-dir target`. Keep
`--target-dir`: some AI tools build elsewhere without it. Copy
`target/wasm32-unknown-unknown/release/garden.wasm` to where the fabric's `sUrl` points.

## Module calls

| From | Calls |
|---|---|
| `pHost` | `Index ()`, `Console ()`, `Storage ()`, `Fabric ()`, `Data ()`, `Services ()`, `Timer ()`, `Network ()`, `Viewport ()`, `Chrono ()`, `Performance ()`, `Location ()`, `Container ()`, `Signature ()` |
| `Fabric ()` | `Node_Root (&obj)` once; `Node_Open (&obj)`, which needs `Parent`; `Node_Close (node)`; `Node_Map_Data ("Scene")`; `Node_Map_Service_Ex ("Map")` |
| `SNEEZE_ABI_MAPOBJECT` | `Physical ()`, `Panel ()`, `Light ()`, `Terrestrial ()`, `Celestial ()`, `Root ()`; then `Parent (class, ix)`, `Name`, `Reference`, `Type`, `Position`, `Rotation`, `Scale (d)`, `Scale_Axes (x, y, z)`, `Bound` |
| `NODE` | `IsValid`, `Class`, `ObjectIx`, `Position_Set`, `Rotation_Set`, `Scale_Set`, `Bound_Set`, `Name_Set`, `Resource_Set`, `Model (&bytes)`, `Panel_Set (&rml)` |
| `Data ()`, `Services ()` | `Has (path)`, `Get (path) -> Option<String>` |
| `Storage ()` | `Get (scope, path) -> Option<String>`, `Set (scope, path, json) -> bool` |
| `Timer ()` | `Set (n, unit, param)`, `Interval (n, unit, param)`, `Clear` |
| `Network ()` | `Request_Open (verb, url)`, `Socket_Open (url)`, `Io_Open (url)` |

`Get` returns JSON text, so strings arrive **with their quotes**. `Set` takes JSON text.
`Performance ().Now ()` is in units of 100 ns.

Obligations: every request needs `Close`; every socket needs `Free` in `Socket_Closed`;
every received message needs `Recv_Text` or `Recv`. A request's `bSuccess` means that the
server answered, so check `Status ()`. The browser caches every `GET` answer, even an error,
so add the time to the URL when you ask again.

---

## Real-time server

The server owns the state and sends all of it 10 to 20 times a second, or when it changes.
The module sends requests and shows the result; it never moves shared things itself.
Validate every message on the server. Put its address in `Services`:

```json
"Services": { "Live": { "sConnect": "ws://localhost:8080/live" } }
```

Start from the working pair in the repository:
[`examples/server/server.js`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/server/server.js)
and [`examples/wasm/live`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/wasm/live).
For visitors who see each other, start from
[`examples/wasm/shared`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/wasm/shared),
which reads the camera with `pHost.Viewport ().Position ()` and `.Rotation ()`. A visitor's own
position is the one thing the server has to accept, so it checks the numbers.

For a web API with no server, start from
[`examples/wasm/weather`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/wasm/weather).

---

## Before you say it is done

1. The validator reports no errors, and you have dealt with each warning.
2. The module builds with no errors, and the `.wasm` was copied to its `sUrl`.
3. Every file the fabric names exists at that path. **Do not invent model URLs.** Use the
   user's models, or those in
   [`examples/assets`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples/assets): `Stool.glb`, `Bucket.glb`, `Crate.glb`,
   `Container.glb`, `Tin.glb`, and `ColorCube.glb`.
4. Tell the user how to see it: serve the folder over HTTP, open the `http://` address in
   Rubidium, and press Ctrl+F5 after changes.
5. You cannot see the result. Say so, and ask what they see. If nothing appears, ask for
   the Inspector's Console (F12) and use [Nothing appears](testing.md#nothing-appears).

---

## More detail

- [Fabric file](../spec/msf-fabric-file.md) and [node tree](../spec/msf-node-tree.md) -- the formats, in full.
- [Modules](modules.md), [Panels](panels.md), [Real-Time Services](real-time.md)
- [Examples](../examples/index.md)

---

[Building Fabrics](index.md) | [Home](../Home.md)
