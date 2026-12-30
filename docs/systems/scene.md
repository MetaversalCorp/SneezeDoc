---
title: Scene System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Scene.h
  - include/Container.h
  - src/context/scene/Scene.cpp
  - src/context/scene/Fabric.cpp
  - src/context/scene/Node.cpp
  - src/context/scene/RmcObject.h
  - src/context/scene/RmcObject.cpp
  - src/context/scene/UrlResolve.h
  - src/context/Container.cpp
verified: 0104cd5
nav:
  prev: systems/container.md
  next: systems/resources.md
---

# Scene System

The scene is the engine's model of the world: a tree of everything loaded, built by many independent sources and drawn by the compositor. It plays the part the DOM plays in a web browser. This page covers the three classes that make it up, how a URL becomes part of the tree, and how it is taken apart. If you want to *write* a scene, read [Building scenes](../fabrics/scene.md) instead.

---

## Why it exists

Many publishers put things into the same space. The engine needs one structure that the renderer can walk, that sandboxed code can change, and in which each publisher's part can be identified, limited, and removed on its own.

---

## The three classes

**`SCENE`** is the root, one per [context](context.md). It owns the root fabric, the table of loaded fabrics, and the settings that belong to the whole world: background, ambient light, and directional light.

**`FABRIC`** is one source's branch. It has a root node, a [container](container.md) (whose code and data these are), the parsed [MSF](msf.md), and the URL that relative references resolve against. A fabric attached to a node of another fabric is that fabric's child.

**`NODE`** is one element. It has a parent, children, and a map object holding its position, rotation, scale, bound, and type-specific properties. Some things a map object cannot carry are kept on the node: supplementary files such as animations, cut-outs, a panel's document, and each instance's own pose.

Map objects come from the separate [Map](https://github.com/MetaversalCorp/Map) library (`RMAP::MAP::MAP_OBJECT`). There are six classes: root, celestial, terrestrial, physical, panel, and light.

From any node you can reach the rest of the engine by walking up: `NODE`, `FABRIC`, `SCENE`, `CONTEXT`, `ENGINE`. Nothing caches shortcuts.

---

## Node handles

Modules never see a pointer. They use a 64-bit handle: the class in the top 16 bits and a 48-bit object index below it. The [container](container.md) holds the table that maps handles to nodes, so handles are unique within a container, not across the scene.

A node created with the index `OBJECTIX_IDENTITY` gets the next free one. A node that asks for a specific index gets it only if it is free; otherwise the call fails.

---

## Three ways to build a branch

| Way | Who builds the nodes | Entry point |
|---|---|---|
| Module code | The fabric's WebAssembly module, one node at a time | `CONTAINER::Node_Root`, `Node_Open`, `Node_Close` |
| Node tree in the file | A module hands the engine a JSON tree, usually `Data.Scene` | `CONTAINER::Branch_Add` |
| Map service | A server sends nodes as the camera approaches | [Map services](map-services.md) |

In all three, a module starts it. A fabric with no module shows nothing.

---

## From a URL to a branch

1. `SCENE::Initialize (sUrl)` creates the root fabric with a root node and a **primary node** whose reference is the URL and whose subtype is 255. Subtype 255 marks an attachment point.
2. `NODE::Initialize` sees an attachment point and calls `SCENE::Fabric_Spawn`, which fetches the file.
3. When it arrives, `OnMsfReady` parses it, checks the signature and certificate chain, and converts older formats to the current one with a warning in the Console.
4. `Fabric_Open` gets a container from the context, creates the `FABRIC`, and starts fetching its modules.
5. Each module is started as it arrives, and builds nodes. If one of those is an attachment point, the process repeats from step 2 for the new fabric.

If the **primary** fabric fails to load, the scene shows a built-in error panel. If an **attached** fabric fails, the node stays empty and the reason goes only to the Console.

[Fabric Loading](../architecture/fabric-loading.md) follows the same path across every subsystem.

---

## The primary fabric

Only the fabric named by the URL affects the whole scene. Its `Primary` block sets the camera, background, ambient and directional light, and the celestial settings. An attached fabric's `Primary` block is ignored. The [file format](../spec/msf-fabric-file.md) lists every key and default.

---

## Files belonging to nodes

A node stores the resolved URL of its model, texture, or tileset (`Resource_Url`) and never opens it. Each frame the compositor asks the [resource manager](resources.md) for the ones large enough to see. That is why a distant model costs nothing, and why a model can appear a moment after its node does.

A node can also be given a glTF model from memory with `NODE::Model`. `SCENE::Gltf_Preview` uses that to show a single file with no fabric at all.

---

## Taking it apart

Deleting a node closes its children, then any fabric attached to it, whose own root node is deleted the same way. Closing a fabric stops its modules, closes its network connections and map service, and releases its container. Closing the scene closes the root fabric, and everything follows.

There is no call to send an existing context to a new address. `SCENE::Url` is declared in the header but has no implementation, so calling it won't link. Close the context and open another.

---

## Threading

Fabrics and nodes are created on fetch threads, module threads, and map-service threads, while the compositor reads the tree.

- `SCENE` guards the fabric table with a recursive mutex. A fabric is removed from the table under the lock and deleted after releasing it.
- The container guards the node table with its own recursive mutex.
- `CONTEXT::Live_Lock` keeps nodes from being deleted while a frame is using them. The compositor holds it while it walks and submits; `Node_Close` takes it first, then the container's lock. Always take them in that order.

---

## Current limitations

- **`Fabric_Find` and `Node_Find` return plain pointers.** Nothing keeps the object alive after the call.
- **The same file attached twice shares one container.** If its nodes ask for fixed indices, the second copy's nodes are refused. Leave `twObjectIx` out so the engine assigns them.
- **Map objects are not freed when a node closes.** The deletion is commented out in `Container.cpp`.

---

## See also

- [Node format](../spec/msf-node-tree.md): every field of every node type.
- [Container](container.md), [Resources](resources.md), and [Map Services](map-services.md).
- [`Scene.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/context/scene/Scene.md): the engine's own notes. Some passages are older than the code.

---

[Systems index](index.md) · Prev: [Container](container.md) · Next: [Resources](resources.md)
