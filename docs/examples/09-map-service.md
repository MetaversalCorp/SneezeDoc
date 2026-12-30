---
title: "Example 09 - A World from a Map Service"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/08-shared-space.md
---

# Example 09 - A World from a Map Service

The solar system, from a server that holds all of it. The fabric names no planets. The
browser asks the server for them, and asks for more detail as you get closer.

**Open it:** `http://localhost:8080/solar-system.json`

| Part | File |
|---|---|
| The module | [`examples/wasm/mapservice/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/mapservice/src/lib.rs) |
| The fabric | [`examples/solar-system.json`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/solar-system.json) |

The server belongs to RP1, and is the one behind Rubidium's own start page. Use it to
learn from; do not build something that depends on it.

---

## The fabric

`Services` says where the server is and which object to start from:

```json
"Map":
{
   "sNamespace": "rp1_map_universe",
   "sService": "Socket.IO",
   "sConnect": "secure=true;server=server5-map.rp1.com:443;session=Null",
   "bAuth": false,
   "wClass": 71,
   "twObjectIx": 94
}
```

Whoever runs a map service tells you these values. [Fabric
file](../spec/msf-fabric-file.md#3-services) explains each key.

The camera starts 200 million kilometres out, written in metres like every other
distance: `[0.0, -200000000000.0, 100000000000.0]`.

---

## The module

It makes one call:

```rust
if pHost.Fabric ().Node_Map_Service_Ex ("Map")
{
   pHost.Console ().Log ("mapservice: connecting to Services.Map");
}
```

`true` means that the browser found the entry and will try. It does **not** mean that the
server answered. If the scene stays empty, raise the **Log Level** in
[Rubidium's settings](../rubidium/index.md#settings) and look for `MAPSVC` in its log.

From then on the server owns the scene. Do not add or move nodes in this fabric. To put
something of your own beside the planets, make it a separate fabric, and
[attach](06-attachments.md) both to a third.

---

## Try it

- Press **F12** and watch the scene's tree grow as you approach a planet.
- Read [Map Services](../fabrics/map-services.md) to decide whether your own world needs
  one. Most do not.

---

[Example 08](08-shared-space.md) | [Examples](index.md) | [Home](../Home.md)
