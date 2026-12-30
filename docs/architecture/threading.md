---
title: Threading Model
tier: Architecture
audience: [evaluator, integrator, contributor]
sources:
  - src/sneeze/Engine.h
  - src/sneeze/Thread.cpp
  - src/sneeze/control/Control.h
  - src/sneeze/control/Control.cpp
  - src/sneeze/control/Pool.cpp
  - src/sneeze/control/Agent.cpp
  - src/context/Context.cpp
verified: 0104cd5
nav:
  prev: architecture/fabric-loading.md
  next: architecture/trust-and-isolation.md
---

# Threading Model

The engine draws, downloads, runs modules, and cleans up all at the same time. This page explains which threads do what, which locks protect what, and the rules that keep them from crashing. The classes are described in [Control](../systems/control.md).

---

## The threads

One object, `CONTROL`, owns nearly all of them, arranged in pools:

| Pool | Threads | Work |
|---|---|---|
| COMPOSITOR | 1 | Draws every viewport |
| FETCH | 16 | Downloads, and the loading steps that follow |
| RESOURCE | 4 | Builds models and textures, and draws panels |
| TIMER | 4 | Runs modules' timers |
| NETWORK | 4 | Tells modules about replies and messages |
| SCRUB | 2 | Deletes folders |
| C | 1 | Reserved |

`CONTROL` is itself a thread, which keeps time for the pools that run on a schedule. There is also one thread shared by all WebSockets, and one for each Socket.IO connection. The host's own threads call in as well.

---

## Why only one thread draws

Halogen, the renderer, is built on Filament, which must always be used from the same thread. All viewports share it, so one compositor draws them in turn. Anything slow is therefore done elsewhere: models, textures, and panels are prepared by RESOURCE threads and picked up when ready.

---

## Modules and threads

Several threads can call into a module: a FETCH thread to open it, a TIMER thread for a timer, and a NETWORK thread for a message or a click. A module still runs on only one thread at a time, because every instance in a container shares a store, and the store has a lock.

So a module never needs locks of its own. On the other hand, a module that takes a long time holds up every other module in its container. It doesn't hold up drawing, because the compositor never waits for a module to answer a click.

---

## Rules for engine code

**Join first.** C++ destroys a derived class's members before it runs the base destructor. A thread still running at that point would use members that are gone. So the destructor of every class derived from `THREAD` calls `Join ()` before anything else.

**`Wait` doesn't check for shutdown.** The condition passed to it does. Don't add checks inside `Wait`.

**Add before starting, remove after stopping.** See [Lifecycle](lifecycle.md#two-rules).

**Callbacks from sockets and downloads hand work off.** They arrive on someone else's thread, so they queue a job and return.

---

## The locks

Each part has its own lock. Many are recursive, because tearing down a fabric closes its nodes, which close more fabrics, and comes back to the same lock.

| Lock | Protects |
|---|---|
| Context, live lock | Nodes the compositor is using. Held while it walks the scene and while a node is deleted |
| Context, container table | The list of containers |
| Container | The reference count and table of nodes |
| Scene | The table of fabrics |
| Network, storage, console | Several each; see their pages |
| RmlUi | All use of the UI library, by the engine and the host |

Where two are needed, take the live lock before a container's. [Network](../systems/network.md#threading-model) has the most involved order.

---

## Current limitations

- **The scene lock and live lock are held for a whole step**, so a fabric that deletes a very large number of nodes at once can delay a frame.
- **The C pool does nothing yet.**

---

## See also

- [Control](../systems/control.md): pools, queues, and timers.
- [Viewport](../systems/viewport.md): what the compositor does.
- [`Control.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/sneeze/control/Control.md): the engine's own notes.

---

[Home](../Home.md) · Prev: [Fabric Loading](fabric-loading.md) · Next: [Trust & Isolation](trust-and-isolation.md)
