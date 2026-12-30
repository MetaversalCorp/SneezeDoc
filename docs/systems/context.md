---
title: Context System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Context.h
  - include/Sneeze.h
  - src/context/Context.cpp
verified: 0104cd5
nav:
  prev: systems/control.md
  next: systems/container.md
---

# Context System

A `CONTEXT` is one browsing session, the equivalent of a browser tab. It holds one loaded world, the viewport that shows it, and the containers of every source in it. This page covers what a context owns, how it finds or creates containers, and what "clear the cache" means when a world comes from many sources.

---

## Why it exists

Two tabs must not share a scene, a camera, or simulated time. They should share the download cache, the document store, and the log, because those are backed by one folder on disk. So a context owns the first group and forwards to the [engine](engine.md) for the second.

---

## What it owns

- One [`SCENE`](scene.md)
- One [`VIEWPORT`](viewport.md)
- A table of [`CONTAINER`](container.md)s, one for each source loaded so far

`Console ()`, `Network ()`, `Storage ()`, and `Wasm_Runtime ()` return the engine's shared objects.

The host creates a context with `ENGINE::Context_Open` and ends it with `ENGINE::Context_Close`; it never constructs one directly. A context shows one address for its whole life. To go somewhere else, close it and open another.

Startup creates the scene, which begins loading the address, and then the viewport. Teardown deletes the viewport, then the scene, whose fabrics release their containers, and then any containers left in the table.

---

## Persistent and transitory sessions

`kSESSION_PERSISTENT` keeps the cache and permanent storage for next time. `kSESSION_TRANSITORY` puts them in a folder that is deleted when the engine shuts down, which is how a host would build private browsing. Either way, each context also gets a temporary folder that is deleted when it closes. See [Engine](engine.md#folders).

---

## Container pooling

`Container_Open (pMsf)` works out the source's identity from its [MSF](msf.md) and the current [persona](persona.md), and looks for a container with the same key. If there is one, the fabric shares it. If not, a new one is created.

Two fabrics share a container only when the signer, the `Container` name, and the persona all match. Sharing means one sandbox, one storage area, and one console stream.

The root fabric, which the engine creates to hold everything else, has no file and gets a container of its own at the highest trust level.

---

## Clearing the cache

In a world built by many sources, "clear this tab's cache" has no obvious target. The engine's answer: the clear applies to everything the context loads, and it is recorded under the **primary fabric's** container, so it still holds after a reload.

- `Reset ()` records the clear now.
- Opening a context with `bReset` set records it as the primary fabric loads.
- `Key_Reset ()` returns the key it is recorded under, or an empty string if no fabric has loaded yet.

[Network](network.md#clearing-the-cache) explains how the record is used.

`Logout ()` does nothing at the context level, and `Clear ()` is not implemented.

---

## Inspector events

The host's `ICONTEXT` hears about containers, caches, files, storage, and console entries. Every method has an empty default, so a host overrides only what it needs. They can arrive on any thread.

Storage documents and cached files can be shared between contexts. When a shared document changes, every context using it is told.

---

## Threading

The container table has a recursive mutex. A separate **live lock** (`Live_Lock`, `Live_Unlock`) keeps the compositor's walk of the scene and the deletion of nodes from overlapping. It is on the context because one frame visits every container. Take it before a container's own lock, never after.

---

## Current limitations

- **Closed containers stay in the table** until the context closes, so a long session keeps a small record for every source it has visited.

---

## See also

- [Container](container.md), [Scene](scene.md), [Viewport](viewport.md), and [Engine](engine.md).
- [C++ API](../api/index.md#contexth).

---

[Systems index](index.md) · Prev: [Control](control.md) · Next: [Container](container.md)
