---
title: Map Service System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/context/scene/MapSvc.h
  - src/context/scene/MapSvc.cpp
  - src/context/Container.cpp
  - src/sneeze/control/Compositor.cpp
verified: 5c6bf69
nav:
  prev: systems/resources.md
  next: systems/network.md
---

# Map Service System

A map service is a server that holds a world too large to download. The engine connects to it, asks for the top of the tree, and fetches more as the camera gets close. This page explains the engine's side of that. To *use* a map service in a fabric, read [Map services](../fabrics/map-services.md) in the Fabrics section.

---

## Why it exists

A planet with streets and buildings has far more nodes than any browser should hold. A fabric can't list them in a file, and a module shouldn't have to write its own streaming. The engine does it for any fabric that names a service.

---

## How it connects

A module asks for the connection; the engine never makes one on its own. The standard `map.wasm` does this from the fabric's `Services` entry. The call reaches `CONTAINER::MapSvc_Open`, which creates a `MAPSVC` for that fabric. A fabric has at most one, and a second connect is ignored.

`MAPSVC` is a client of [RMAP](https://github.com/MetaversalCorp/RMAP), the library that speaks the protocol. It loads the service type the fabric names, opens the connection, and opens the starting object given by `wClass` and `twObjectIx`. When that object arrives it becomes the fabric's root node.

---

## Loading by distance

The root's children always load, so the scene is never empty. Below that, the compositor compares each node's size with its distance from the camera on every frame:

- **Large enough:** `CONTAINER::Node_Expand` asks the service for that node's children, one level at a time.
- **Too small:** `CONTAINER::Node_Collapse` closes them again, deepest first.

The two thresholds differ, so a node sitting near the line doesn't flicker. The thresholds depend on the kind of node, and terrestrial ones tighten when too many are loaded.

Only nodes that came from the service are treated this way. Nodes built by a module or from a file stay until something removes them. `CONTAINER::Node_IsMapManaged` tells them apart.

---

## Threading

Nodes arrive on RMAP's threads, while expand and collapse run on the compositor thread. `MAPSVC` guards its table of nodes with a recursive mutex and lets go of it before closing nodes, because closing a node takes the context's live lock, and the compositor holds that lock while it asks the map service questions.

A node is always closed *before* its map model, because closing the model frees the object the node points to.

---

## Current limitations

- **A failed connection is quiet.** If the service can't be reached, the fabric stays empty. Look in the engine log for `MAPSVC` lines.
- **Panels and lights don't come from map services.** The engine asks only for celestial, terrestrial, and physical objects.

---

## See also

- [Map services for fabric authors](../fabrics/map-services.md)
- [Scene](scene.md): the tree these nodes join.
- [Control](control.md): when expand and collapse happen in a frame.

---

[Systems index](index.md) · Prev: [Resources](resources.md) · Next: [Network](network.md)
