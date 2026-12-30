---
title: Fabric Loading
tier: Architecture
audience: [evaluator, integrator, contributor]
sources:
  - src/context/scene/Scene.cpp
  - src/context/scene/Node.cpp
  - src/context/scene/Fabric.cpp
  - src/context/Context.cpp
  - src/context/Container.cpp
  - src/context/msf/MsfFile.cpp
verified: 0104cd5
nav:
  prev: architecture/lifecycle.md
  next: architecture/threading.md
---

# Fabric Loading

This page follows an address from the moment it is opened to the moment something appears. It is the most useful page to read when a fabric doesn't load, because each step has its own way of failing and its own message in the Console.

---

## The steps

```mermaid
flowchart TD
  A["1. A node refers to a fabric"] --> B["2. Download the file"]
  B --> C["3. Read it and check the signature"]
  C --> D["4. Find or create its container"]
  D --> E["5. Create the fabric"]
  E --> F["6. Download its modules"]
  F --> G["7. Start each module"]
  G --> H["8. The module adds nodes"]
  H -->|"a node refers to another fabric"| A
```

Nothing waits. Each download calls the next step when it finishes, on a FETCH thread.

### 1. A node refers to a fabric

Every fabric is attached to a node. For the address the user opened, the scene makes that node itself: a root fabric with one child, called the **primary node**. After that, any node of subtype 255 with a `Resource.sReference` attaches the fabric at that address. See [Attachments](../fabrics/attachments.md).

### 2. Download the file

`SCENE::Fabric_Spawn` asks the [network](../systems/network.md) for it.

### 3. Read it and check the signature

`MSF::Parse` accepts signed and unsigned files. Then `Signature_Verify` and `Chain_Verify` record what they find. A failed check doesn't stop the load. A file in an older format is converted, with a warning in the Console, until March 31, 2027.

### 4. Find or create its container

The signer, the container name, and the current persona make up an identity. If a container with that identity is open, the fabric joins it. The results of step 3 become its [trust level](../systems/container.md#trust-levels).

### 5. Create the fabric

If this is the primary fabric, its `Primary` section is applied now: camera, background, light, and clock. In an attached fabric it is ignored.

### 6. Download its modules

All of them at once. If a module has a hash, the download must match it. A fabric with no modules stops here and shows nothing.

### 7. Start each module

The module is compiled and gets its own instance in the container's sandbox. Its open function receives a description of the fabric: its address, identity, signature result, and modules. See [WASM](../systems/wasm.md).

### 8. The module adds nodes

It reads the fabric's `Data` and creates nodes, or asks a [map service](../systems/map-services.md) for them, and can keep changing them for as long as the fabric is open. The compositor picks up new nodes on its next frame, and their models load in the background.

---

## When something fails

| What failed | Console message | What the user sees |
|---|---|---|
| Downloading the file | `Failed to fetch MSF from ...` | An error page if it is the primary fabric. Otherwise, that fabric is missing |
| An empty file | `MSF was empty for ...` | The same |
| Reading the file | `Failed to parse MSF from ...` | The same |
| Downloading a module, or its hash is wrong | `Failed to fetch WASM: ...` | The fabric loads, without what that module would have made |
| Starting a module | `Failed to load WASM: ...` | The same |

One attached fabric failing never affects the rest of the scene. For more, see [Testing and debugging](../fabrics/testing.md).

---

## Threads

Steps 3 through 7 run on whichever FETCH thread finished the download, so several fabrics can load at once. The scene's lock keeps its tables consistent, and the context's **live lock** stops a node from being deleted while the compositor is using it.

---

## Current limitations

- **A fabric file's download can't be canceled** once started.
- **Nothing limits how deeply fabrics can attach to one another**, or stops one from attaching itself.

---

## See also

- [Building Fabrics](../fabrics/index.md): the same story for authors.
- [Scene](../systems/scene.md), [MSF](../systems/msf.md), and [Container](../systems/container.md).

---

[Home](../Home.md) · Prev: [Lifecycle](lifecycle.md) · Next: [Threading Model](threading.md)
