---
title: Resource System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/sneeze/resource/Resource.h
  - src/sneeze/resource/Resource.cpp
  - src/sneeze/resource/Tileset.h
  - src/sneeze/resource/Tileset.cpp
  - src/sneeze/control/AgentResource.cpp
  - src/deps/gltf/Gltf.h
  - src/deps/gltf/Gltf.cpp
verified: 0104cd5
nav:
  prev: systems/scene.md
  next: systems/map-services.md
---

# Resource System

The resource manager turns the files that nodes refer to into things the renderer can draw: textures, glTF models, animations, and 3D Tiles tilesets. There is one per engine (`ENGINE::Resource_Manager ()`), shared by every context. This page explains how a file gets from a URL to the screen, when it is dropped, and which formats work.

---

## Why it exists

A scene can name thousands of files, and most are too far away to see. If every node loaded its own file on creation, a city would never finish loading. So nodes only remember a URL, and one manager loads what is needed, shares it, and lets it go.

---

## Asking every frame

The [compositor](control.md) decides which nodes are large enough on screen to be worth drawing. For each, on every frame, it calls:

```cpp
const RESOURCE* pResource = pResource_Manager->Want (Hold, pCache, sUrl, kRESOURCE_READ_CONTENT);
```

The answer is null until the resource is built. The frame carries on without it, and nothing is drawn in its place. The `RESOURCE_HOLD` is one user's claim on the resource. When the compositor stops asking, it releases the hold.

Size and distance decide what is asked for. For ordinary models the direction of view does not matter, so turning around doesn't cause loading.

`pCache` is the [cache](network.md) of the node's own container, so each file is fetched and stored under the identity of the fabric that asked for it.

---

## Loading

1. **Open.** A `RESOURCE` agent opens the file through the cache.
2. **Read.** If a resource was already built from the identical file, that one is used. Otherwise the bytes are read. The file is closed either way.
3. **Build.** A `RESOURCE` agent decodes the image or builds the model, away from the drawing and download threads.

If a glTF file names external buffers or images, those are loaded first, each as its own cached resource. A missing buffer fails the model. A missing image only leaves its texture off.

A failed load is tried again after 30 seconds. Reasons for failure go to the engine log.

---

## What works

The kind of file is decided by its content, not its extension.

| Kind | Supported |
|---|---|
| Models | glTF 2.0 and GLB, VRM, and the GLB inside a `b3dm` tile. A URL ending in `#scene=N` picks a scene other than the default |
| Textures | An image file on its own: the formats `stb_image` decodes, such as PNG and JPEG. WebP works only inside a glTF |
| Animations | VRM Animation (`.vrma`), named by a node's `"vrma"` supplementary and retargeted onto its model. A model's own first animation plays in a loop |
| Tilesets | OGC 3D Tiles 1.0 and 1.1 JSON, and 2.0 tilesets written as glTF |

**Not supported in tilesets:** `i3dm`, `pnts`, `cmpt`, implicit tiling, and any required extension the engine doesn't know.

A reference beginning with `action:` is not a file. The node draws nothing.

---

## 3D Tiles

A tileset is a tree of models at increasing detail. The manager parses the tree and loads one tile at a time. Each frame the compositor picks which tiles to show by how large each tile's error would look on screen, skipping tiles outside the view or behind the planet.

A coarse tile stays until all of its replacements are ready, so the ground doesn't open up while detail loads. When tiles use too much memory, the engine settles for a coarser level.

A tileset needs no special node. Point a node's resource at the tileset file. If its URLs carry a session that has expired, the engine fetches the tileset document again.

---

## Keeping and freeing

A resource nobody holds is kept for 60 seconds in case it is wanted again. If unused resources pass 1024 MB, the oldest go early. Freeing happens only between frames, on the compositor thread, so a frame never loses something it is drawing.

When a [container](container.md) closes, it first tells the manager to cancel every load going through its cache.

---

## Threading

`Want`, `Want_Retarget`, `Release`, and `Frame_End` belong to the compositor thread. `Own`, `Own_Release`, and `Cache_Close` can be called from anywhere. The manager never holds its lock while calling the network or the log.

---

## See also

- [Building scenes](../fabrics/scene.md): how a fabric author names models and textures.
- [Network](network.md): the fetch and disk cache underneath.
- [`Resource.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/sneeze/resource/Resource.md) and [`Gltf.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/deps/gltf/Gltf.md): the engine's own notes.

---

[Systems index](index.md) · Prev: [Scene](scene.md) · Next: [Map Services](map-services.md)
