---
title: Container System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Container.h
  - src/context/Container.cpp
  - src/context/Context.cpp
verified: 0104cd5
nav:
  prev: systems/context.md
  next: systems/scene.md
---

# Container System

A `CONTAINER` is what the engine knows and allows about one source of content: who it is, the sandbox its code runs in, and the cache, storage, and console that belong to it. A [fabric](scene.md) is a branch of the scene; its container is whose branch it is. This page covers identity, lifetime, and everything a container holds.

---

## Why it exists

Code from many strangers runs in one world. For any piece of it, the engine must be able to say who it came from and keep it out of everyone else's data. Putting identity, sandbox, and storage in one object means they can't get out of step.

---

## Identity

A container's identity, `CONTAINER::CID`, is built from:

| Field | From |
|---|---|
| `sFingerprint` | SHA-256 of the signing certificate's public key. For an unsigned fabric, a hash of its URL and content |
| `sOrganization`, `sOrganizationHash` | The certificate's subject |
| `sContainer` | The `Container` name in the fabric |
| `sPersonaHash` | The current [persona](persona.md) |
| `eTrust` | The result of checking the signature |

Three strings are derived from it:

- **`Key_Org ()`** is persona and fingerprint. Everything from one signer shares it.
- **`Key_All ()`** adds the container name. Fabrics with the same `Key_All ()` share a container.
- **`DisplayName ()`** shows the organization's name if the trust level allows, and the hash if not, so an unknown signer can't pass for a known one.

An unsigned fabric's identity changes whenever its content does, so it loses its stored data with each edit. Sign anything that needs to remember something.

---

## Trust levels

| Level | Meaning |
|---|---|
| `kTRUST_NONE` | Not evaluated |
| `kTRUST_UNTRUSTED` | Unsigned, or the signature is wrong |
| `kTRUST_UNVERIFIED` | Signed, but the certificate doesn't lead to a trusted authority |
| `kTRUST_EXPIRED` | Trusted, but a certificate has expired |
| `kTRUST_VERIFIED` | Signed, trusted, and current |
| `kTRUST_ROOT` | The engine's own root fabric |

The level is not part of either key. [Trust & Isolation](../architecture/trust-and-isolation.md) covers what it means for a user.

---

## Opening and closing

Containers are reference-counted: each fabric holds one reference. The first `Open` creates the folders and then, in order, the [`CACHE`](network.md), the console [`STREAM`](console.md), the storage [`SILO`](storage.md), and the [WASM store](wasm.md). The last `Close` releases them.

Before releasing anything, the container waits for downloads that are in the middle of handing over a module. Those bracket their work with `Callback_Enter` and `Callback_Leave`. Once release begins, `Callback_Enter` returns `false`, and the late arrival is dropped.

---

## What it holds for its fabrics

**Module instances.** `Instance_Open` and `Instance_Close`, keyed by fabric, URL, and hash. Two fabrics sharing a container each have their own instances.

**Nodes.** The table that maps [handles](scene.md#node-handles) to nodes, with `Node_Root`, `Node_Open`, `Node_Close`, and `Node_Find`. `Branch_Add` builds a whole tree from JSON.

**Map services.** `MapSvc_Open` gives a fabric its connection to a [map service](map-services.md), and `Node_Expand` and `Node_Collapse` pass the compositor's requests to it.

**Clicks.** `Pointer_Notify` tells a fabric's module which panel element was clicked.

**Open connections.** `Network_Close` drops the requests and sockets a fabric left open.

---

## Folders

A container supplies the paths its cache, console, and storage use, in permanent and temporary versions:

```text
<root>/<persona>/<fingerprint 0-1>/<fingerprint 2-23>/                organization
<root>/<persona>/<fingerprint 0-1>/<fingerprint 2-23>/<container>/    container
```

---

## Threading

A recursive mutex guards the reference count and the node table. Map services have their own lock, which is never held during a call into a service. `Node_Close` takes the context's live lock first and the container's second.

---

## Current limitations

- **Fixed node indices collide.** Two fabrics in one container share one index space.

---

## See also

- [Context](context.md#container-pooling): how containers are found and shared.
- [Storage for fabric authors](../fabrics/storage.md): what identity means for saved data.
- [C++ API](../api/index.md#containerh).

---

[Systems index](index.md) · Prev: [Context](context.md) · Next: [Scene](scene.md)
