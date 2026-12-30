---
title: MSF Fabric File Format
tier: Specifications
audience: [author, integrator, contributor]
sources:
  - src/context/msf/MsfFile.cpp
  - src/context/scene/Scene.cpp
  - src/context/scene/Fabric.cpp
  - src/context/scene/CameraFrame.cpp
  - src/deps/wasm/HostFunctions.cpp
verified: 5c6bf69
nav:
  prev: spec/index.md
  next: spec/msf-node-tree.md
---

# MSF Fabric File Format

This document defines the file a metaverse browser opens: a **spatial fabric**. It lists
every top-level block, its keys, their defaults, and what happens when something is
wrong. The nodes inside a fabric have their own document, [MSF Node Tree
Format](msf-node-tree.md). To learn how to use all of this, start with [Building
Fabrics](../fabrics/index.md).

---

## 1. The file

A fabric is one JSON object, the **payload**. It is published in one of two forms:

| Form | What it is | Use it for |
|---|---|---|
| Signed (`.msf`) | The payload inside a JWS compact serialization (RFC 7515), with the publisher's certificates. | Publishing. |
| Plain JSON | The payload as it is. | Learning and local work. |

The browser tells them apart by content, not by file name. Signing is covered in
[Publishing a Fabric](../fabrics/publishing.md).

```json
{
   "Container": "my-garden",
   "Services": {},
   "Modules": [ { "sUrl": "wasm/map.wasm" } ],
   "Primary": { "Ambient": { "fBrightness": 1.0, "rgbColor": "FFFFFF" } },
   "Data": { "Scene": { "sType": "physical", "Resource": { "sReference": "assets/Tree.glb" } } }
}
```

| Block | JSON form | Required | Read by |
|---|---|---|---|
| `Container` | string | yes | the browser |
| `Services` | object | no | the fabric's modules |
| `Modules` | array | to show anything | the browser |
| `Primary` | object | no | the browser, for the opened fabric only |
| `Data` | object | no | the fabric's modules |

**A fabric with no module shows nothing.** The browser does not draw `Data` or connect to
`Services` by itself. A module reads them and tells the browser what to do.

### 1.1 URLs

Every URL in a fabric may be absolute or relative. A relative URL is resolved against the
fabric's own URL, as a web page's links are (RFC 3986): `assets/Tree.glb` in
`https://example.com/garden/garden.msf` is `https://example.com/garden/assets/Tree.glb`.

The exceptions are WebSocket and Socket.IO addresses, which must be absolute.

---

## 2. Container

`Container` names the isolated space the fabric's modules run in. Fabrics with the same
container name **and the same signing certificate** share one container: the same module
instances, storage, cached files, and console. Different names keep them apart.

An unsigned fabric has no certificate, so the browser makes up an identity from its URL
and its content. An unsigned fabric therefore never shares a container with another one,
and **it becomes a new identity, with empty storage, every time its file changes**.

---

## 3. Services

`Services` is an object keyed by service name. Each value is an object with whatever keys
the module that uses it expects. The browser does not interpret them, with one exception:
a map service.

```json
"Services":
{
   "Live": { "sConnect": "wss://example.com/live" },
   "Map":
   {
      "sNamespace": "rp1_map_earth",
      "sService": "Socket.IO",
      "sConnect": "secure=true;server=maps.example.com:443;session=Null",
      "bAuth": false,
      "sRootUrl": "https://cdn.example.com/res/",
      "wClass": 72,
      "twObjectIx": 1
   }
}
```

A map service has these keys. It is used when a module passes its name to
`Node_Map_Service_Ex`; see [Map Services](../fabrics/map-services.md).

| Key | Type | Meaning |
|---|---|---|
| `sNamespace` | string | The namespace the service publishes under. |
| `sService` | string | The transport: `Socket.IO`. |
| `sConnect` | string | Connection settings: `secure=true;server=<host>:<port>;session=Null`. |
| `bAuth` | true or false | Whether the service needs a login. Read and logged, but not acted on yet. |
| `sRootUrl` | string | The address the service's own resources are relative to. Read and logged, but not acted on yet. |
| `wClass` | number | The class of the node to start from: 70 root, 71 celestial, 72 terrestrial, 73 physical. |
| `twObjectIx` | number | The number of the node to start from. |

---

## 4. Modules

`Modules` lists the WebAssembly modules the browser downloads and runs, in order.

| Key | Type | Required | Meaning |
|---|---|---|---|
| `sUrl` | string | yes | The module. |
| `sHash` | string | no | The module's hash: `sha256-`, `sha384-`, or `sha512-`, then the digest in **lowercase** hexadecimal. The browser refuses a module that does not match. |

Leave `sHash` out while developing; every rebuild changes it. Add it before signing.

---

## 5. Primary

`Primary` sets up the view when the fabric is opened directly. A fabric attached inside
another one cannot change the page it is part of, so its `Primary` is ignored. Every key
is optional.

```json
"Primary":
{
   "Camera": { "dp3Position": [-4, 0, 1.6], "dq4Rotation": [0, 0, 0, 1], "fZoom": 0.35 },
   "rgbBackground": "101418",
   "Ambient": { "fBrightness": 0.3, "rgbColor": "FFFFFF" },
   "Directional": { "fBrightness": 0.6, "rgbColor": "FFF4E0", "dq4Rotation": [0, 0.5808, 0.6663, 0.468] },
   "Celestial": { "fTimeScale": 1.0, "sNow": "2027-01-01T00:00:00Z" }
}
```

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Camera.dp3Position` | array of 3 | chosen by the browser | Where the viewer starts, metres. |
| `Camera.dq4Rotation` | array of 4 | chosen by the browser | Which way the viewer faces. `[0, 0, 0, 1]` looks along +X. |
| `Camera.fZoom` | number | 0.35 | Magnification. 1 shows the world at the size the eye would see it. |
| `rgbBackground` | string | `000000` | The background colour. **Six digits only**: a leading `#` gives the wrong colour. |
| `Ambient.fBrightness` | number | 1.0 | Light from every direction. |
| `Ambient.rgbColor` | string | `FFFFFF` | |
| `Directional.fBrightness` | number | 0.5 | Parallel light, like the sun's. |
| `Directional.rgbColor` | string | `FFFFFF` | |
| `Directional.dq4Rotation` | array of 4 | `[0, 0, 0, 1]` | Turns +X to the direction the light **travels**. |
| `Celestial.fSpread` | number | 1 | Exaggerates the size of bodies against the distances between them. |
| `Celestial.fTimeScale` | number | 1 | How fast time runs. 0 stops it, negative runs it backwards. |
| `Celestial.fTrailLength` | number | 1/3 | The length of orbit trails, as a share of the orbit. |
| `Celestial.ttNow` | whole number | now | The time to start at, in ticks since J2000.0. Wins over `sNow`. |
| `Celestial.sNow` | string | now | The time to start at, as ISO-8601 UTC. |

- With neither `Ambient` nor `Directional`, the scene gets white ambient light at 1.0.
- With `Directional` only, there is **no** ambient light. Add a little, or the unlit side
  of everything is black.
- A value the fabric leaves out takes the user's own saved default before the one above.
  Write a value if the scene depends on it.
- A link can override the camera: add
  `?Position=-4,0,1.6&Rotation=0,0,0,1` to the fabric's URL. Either may be left out.

---

## 6. Data

`Data` is an object for the fabric's modules. Any JSON is allowed. A module reads it by
path, for example `Scene` or `Settings.aColor[2]`, and cannot change it.

A node tree may go anywhere in `Data`, as long as the module asks for it by the right
path. The stock `map.wasm` used in the examples looks for `Data.Scene`.

---

## 7. What goes wrong, and where it shows

Messages appear in the Inspector's Console, marked as system messages.

| Problem | What the browser does | Message |
|---|---|---|
| The file cannot be downloaded | Shows an error page (opened fabric) or leaves the attachment empty | `Failed to fetch MSF from ...` |
| The file is not valid JSON or JWS | The same | `Failed to parse MSF from ...` |
| A module cannot be downloaded, or its hash does not match | Runs without it | `Failed to fetch WASM: ...` |
| A module does not load: it is damaged, or was built against functions the browser does not have | Runs without it | `Failed to load WASM: ...` |
| The file is in an older format | Converts it, until March 31, 2027 | `This fabric is in an older format ...` |
| `Primary.Celestial.sNow` cannot be read | Uses the present time | In the log only |
| A mistake in a node | Skips the key or the node | **None.** See [Errors](msf-node-tree.md#7-errors) |
| An unknown block or key | Ignores it | None |

Values of the wrong type inside `Primary` are not all handled gracefully. Give numbers as
numbers, and arrays at their full length.

---

## See also

- [MSF Node Tree Format](msf-node-tree.md) -- every key of every node.
- [Building Fabrics](../fabrics/index.md) -- how to put a fabric together.
- [Testing and Debugging](../fabrics/testing.md) -- the validator and the Inspector.

---

[Specifications](index.md) | [Home](../Home.md)
