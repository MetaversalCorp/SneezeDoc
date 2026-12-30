---
title: Lifecycle
tier: Architecture
audience: [evaluator, integrator, contributor]
sources:
  - include/Sneeze.h
  - include/Context.h
  - src/sneeze/Engine.cpp
  - src/context/Context.cpp
  - src/context/Container.cpp
  - src/context/scene/Scene.cpp
verified: 0104cd5
nav:
  prev: architecture/overview.md
  next: architecture/fabric-loading.md
---

# Lifecycle

This page covers the order in which things start and stop: the engine, a session, and the folders they use. It matters if you are embedding the engine or adding a part to it.

---

## Two rules

**Shutdown is startup in reverse.** Each part starts inside the success of the one before it. If something fails, only the parts that started are stopped, in reverse. There is one path to test rather than many.

**Add before starting, remove after stopping.** A child goes into its parent's list before it is initialized and leaves after it is torn down, so other threads can find it during both. The compositor, for example, has to reach a viewport while its renderer is being destroyed.

---

## The engine

`ENGINE::Initialize` starts these in order:

1. `PERSONA`
2. `WASM_RUNTIME`
3. `SPV_PIPELINE`
4. `XR_RUNTIME`
5. `CAPTURE` (cameras)
6. `UI_CONTEXT`
7. curl, the HTTP library
8. `CONTROL`, and with it the worker threads
9. The folders on disk
10. `CONSOLE`
11. `NETWORK`
12. `STORAGE`
13. `RESOURCE_MANAGER`

If it returns `false`, the log says which step failed.

Destroying the engine closes any open contexts, queues the session folder for deletion, and then works back up the list. `NETWORK` stops before `CONTROL` because it waits for downloads that `CONTROL`'s threads are finishing.

---

## A session

`ENGINE::Context_Open`:

1. creates a temporary folder,
2. chooses where permanent data goes, depending on the session type,
3. creates the `CONTEXT` and adds it to the list,
4. starts its scene, which begins loading the address, and then its viewport.

It returns before anything has loaded. Drawing starts when the host calls `VIEWPORT::Activate`.

`ENGINE::Context_Close` reverses this. The viewport goes first, so nothing is drawing. Then the scene goes: deleting the root fabric deletes its nodes, which closes the fabrics attached to them, and so on down. Each fabric stops its modules and releases its container. Last, the temporary folder is queued for deletion.

There is no call to navigate or reload. A host does both by closing the context and opening another.

---

## A fabric's modules

A module's fabric can close at any time, because the user left or the parent removed it. The engine deletes the fabric's nodes, drops its map service and connections, and then calls the module's close function. Work that arrives late is discarded. [Modules](../fabrics/modules.md) covers this from the module's side.

---

## Clearing the cache, and logout

`CONTEXT::Reset ()` makes a session fetch everything again as it is needed. Passing `bReset` to `Context_Open` does the same from the start, which is how a host would implement "reload without cache." Nothing is deleted; [Network](../systems/network.md#clearing-the-cache) explains how it works.

`CONTEXT::Logout ()` does nothing, and `CONTEXT::Clear ()` is not implemented. To change user, use `ENGINE::Login` and `ENGINE::Logout`, then reopen the context.

---

## On disk

```text
<sAppDataPath>/Sneeze/Cache/
    network_reset.json      when caches were cleared
    Persistent/             kept between runs
    Transitory/
        s????????/          this run: permanent data for transitory sessions
        v????????/          one per context: logs and temporary storage
```

Folders are deleted in the background by two SCRUB threads. If the program crashed, its transitory folders are still there, so each start looks for leftovers and deletes them. Before deleting, the engine checks that the folder is directly inside `Transitory` and that its name is an `s` or `v` followed by eight hex digits.

Two copies of a program must not share a data folder at the same time: the second would delete the first one's transitory folders as leftovers.

---

## Current limitations

- **Loading an attached fabric's file can't be canceled** once it has started. A module download is canceled if its fabric closes.

---

## See also

- [Engine](../systems/engine.md), [Context](../systems/context.md), and [Container](../systems/container.md).
- [Threading](threading.md): why threads are joined first.
- [Embedding Sneeze](../guides/embedding-sneeze.md): these steps as code.

---

[Home](../Home.md) · Prev: [Architecture Overview](overview.md) · Next: [Fabric Loading](fabric-loading.md)
