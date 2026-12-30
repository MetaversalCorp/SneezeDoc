---
title: Architecture Overview
tier: Architecture
audience: [evaluator, integrator, contributor]
sources:
  - include/Sneeze.h
  - include/Context.h
  - include/Container.h
  - src/sneeze/Engine.cpp
  - src/context/Context.cpp
  - src/context/Container.cpp
verified: 0104cd5
nav:
  prev: overview/standards.md
  next: architecture/lifecycle.md
---

# Architecture Overview

This page is the map of the engine: its parts, who owns each one, and how they work together to turn an address into a picture. Read it before the rest of this section. If you want to build a world rather than work on the engine, go to [Fabrics](../fabrics/index.md) instead.

---

## The engine and the host

Sneeze is a library, not a program. A **host application** links it and supplies what the engine deliberately leaves out: a window, mouse and keyboard input, menus, and an address bar. The engine never includes a windowing header.

They meet at three interfaces the host implements:

| Interface | The host provides | The engine sends |
|---|---|---|
| `IENGINE` | A data folder, and the name of the renderer | Log messages |
| `ICONTEXT` | | Events for an inspector: containers, files, storage, console |
| `IVIEWPORT` | A window and its size | Finished frames, if the host displays them itself |

[Embedding Sneeze](../guides/embedding-sneeze.md) shows them in use.

---

## Who owns what

Everything hangs from one `ENGINE`. Each object has one owner, which creates and destroys it.

```mermaid
flowchart TD
  Engine["ENGINE<br/>one per program"]
  Engine --> Shared["Shared services<br/>CONTROL, NETWORK, STORAGE, CONSOLE,<br/>RESOURCE_MANAGER, WASM_RUNTIME,<br/>UI_CONTEXT, CAPTURE, PERSONA, ..."]
  Engine --> Context["CONTEXT<br/>one per tab"]
  Context --> Viewport["VIEWPORT<br/>camera and picture"]
  Context --> Scene["SCENE<br/>the world"]
  Context --> Container["CONTAINER<br/>one per source"]
  Scene --> Fabric["FABRIC<br/>one source's branch"]
  Fabric --> Node["NODE<br/>one thing in the world"]
  Container --> Handles["CACHE, SILO, STREAM,<br/>WASM_STORE"]
  Fabric -.uses.-> Container
```

**Engine level.** Worker threads, downloads, saved data, logs, and shared models exist once, because they are backed by one disk, one GPU, and one set of processors. Two tabs showing the same chair can share its model.

**Context level.** A [context](../systems/context.md) is a tab. It has its own scene, camera, and clock. Closing it removes that world and nothing else.

**Container level.** A [container](../systems/container.md) is one source of content: its identity, its sandbox, and its own view of the network, storage, and console.

**Scene level.** The [scene](../systems/scene.md) is a tree of fabrics, each a tree of nodes. A node can have another fabric attached, which is how independent worlds join into one.

---

## From address to picture

```mermaid
flowchart LR
  A["Address"] --> B["Download<br/>the fabric file"]
  B --> C["Check the<br/>signature"]
  C --> D["Open a<br/>container"]
  D --> E["Download and<br/>start modules"]
  E --> F["Modules<br/>add nodes"]
  F --> G["Compositor<br/>draws them"]
  F -.attached fabric.-> A
```

**Loading** happens on background threads and never finishes in the way a web page does: modules can add and remove nodes for as long as the fabric is open. See [Fabric Loading](fabric-loading.md).

**Drawing** happens on one thread, the compositor. For each frame it walks the scene, works out where everything is, decides what is big enough to matter, and hands it to the renderer. See [Threading](threading.md) and [Viewport](../systems/viewport.md).

---

## Where the code is

| Folder | Holds |
|---|---|
| `include/` | The public headers, which are all a host needs |
| `src/sneeze/` | The engine and its shared services |
| `src/context/` | Contexts, containers, scenes, viewports, and fabric files |
| `src/persona/` | The user's local identity |
| `src/deps/` | Wrappers around outside libraries |
| `deps/` | A separate CMake project that builds those libraries |

---

## See also

- [Lifecycle](lifecycle.md): starting up and shutting down.
- [Trust & Isolation](trust-and-isolation.md): running code from strangers.
- [Systems](../systems/index.md): a page for each part.
- [Open Metaverse Browser Architecture](sneeze-architecture.md): the full proposal behind the engine. It describes the goal; these pages describe what is built.

---

[Home](../Home.md) · Prev: [Standards](../overview/standards.md) · Next: [Lifecycle](lifecycle.md)
