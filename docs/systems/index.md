---
title: Systems
tier: Systems
sources: []
verified: 0104cd5
---

# Systems

One page for each part of the engine: what it is for, how it works, and what it doesn't do yet. Start with the [Architecture Overview](../architecture/overview.md) to see how they fit together. For exact names and signatures, see the [C++ API](../api/index.md).

## The engine

- [Engine](engine.md) -- the object a host creates; owns everything else.
- [Control](control.md) -- the threads, and how work reaches them.

## A session

- [Context](context.md) -- one browsing session, like a tab.
- [Container](container.md) -- one source of content: its identity, sandbox, and data.
- [Scene](scene.md) -- the world, as fabrics and nodes.
- [Viewport](viewport.md) -- the camera, input, and drawing.

## Content

- [Resources](resources.md) -- models and textures, shared and loaded in the background.
- [Map Services](map-services.md) -- nodes that come from a server.
- [MSF](msf.md) -- reading, checking, and signing fabric files.
- [WASM](wasm.md) -- the sandbox that runs modules.
- [UI](ui.md) -- panels.

## Shared services

- [Network](network.md) -- downloads, the cache, and sockets.
- [Storage](storage.md) -- what fabrics save.
- [Console](console.md) -- what fabrics log.
- [Persona](persona.md) -- who is using the browser.

## Devices and the GPU

- [XR](xr.md) -- headsets.
- [SPIR-V](spirv.md) -- checking shader code.
- [Compute](compute.md) -- calculations on the GPU. Not used yet.

---

[Home](../Home.md)
