---
title: WASM System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/deps/wasm/Wasm.h
  - src/deps/wasm/Wasm_Runtime.cpp
  - src/deps/wasm/Wasm_Store.cpp
  - src/deps/wasm/Wasm_Instance.cpp
  - src/deps/wasm/Wasm_Timers.cpp
  - src/deps/wasm/Wasm_Network.cpp
  - src/deps/wasm/HostFunctions.h
  - src/deps/wasm/HostFunctions.cpp
verified: 5c6bf69
nav:
  prev: systems/msf.md
  next: systems/spirv.md
---

# WASM System

The WASM system runs the programs that fabrics bring with them. Each program is compiled
**WebAssembly**, and it runs in a sandbox that can reach the rest of the engine through one
function. This page explains how the sandbox is built, how a module is started and
stopped, and how calls cross in each direction. To *write* a module, read
[Modules](../fabrics/modules.md) instead.

The runtime is [Wasmtime](https://wasmtime.dev), used through its C API. The code is in
namespace `SNEEZE::DEP`.

---

## Why it exists

Opening a fabric means running a stranger's program on the user's machine. A web browser
has the same problem with a page's JavaScript, and the same answer: the program gets no
access of its own, and every effect it has goes through a function the host controls.

A WebAssembly module works in its own **linear memory**, a flat array of bytes. It cannot
form a pointer into the engine, and has no access to files or the network. A module that is
hostile or broken can damage only its own sandbox.

---

## The parts

```text
WASM_RUNTIME            one per engine; owns the Wasmtime engine
  ├── WASM_TIMERS       every module's timers
  ├── WASM_NETWORK      every module's requests, WebSockets, and Socket.IO connections
  └── WASM_STORE        one per CONTAINER; the sandbox
        └── WASM_INSTANCE   one per module, identified by its URL and hash
```

A [container](container.md) opens its store when it is created and closes it when it is
destroyed. The store holds a pointer back to the container, and that is how the engine
knows who is calling: console messages, storage, and nodes all go to the caller's own
container.

Fabrics that share a container share its store, and therefore share one running copy of
any module they have in common.

---

## A module's life

| Step | What happens |
|---|---|
| Compile | Wasmtime checks and compiles the bytes. |
| Instantiate | The module's imports are connected, and its exports are looked up. A module that imports a function the engine does not have fails here. |
| First open | The guest's `Init` runs, then `Open` with the fabric's index. |
| Later opens | `Open` runs for each further fabric that uses the module. |
| Close | `Close` runs for each fabric that goes away. |
| Last close | The guest's `Shutdown` runs, and the instance becomes dormant. |

`Open` also carries a snapshot of the fabric's details, which the SDK uses to answer
simple questions without a call to the engine. An instance's memory is not released until
its store is destroyed.

---

## From guest to host: one function

A module imports a single function, `Call`, from the import module `Sneeze`:

```text
Call (i32 nPacketOffset, i32 nPacketSize) -> i64
```

The guest writes a **packet** in its own memory and passes its position. The packet starts
with a type (the subsystem), a method, and the size of the rest. The engine reads the
header, sends the request to the right subsystem, and returns a number: an object's index,
a yes or no, or a size.

New features are new numbers, not new functions, so a module compiled today keeps loading
as the engine grows. The numbers and the layout of every packet are defined in
`sneeze_abi.h`, in the [SneezeSDK](https://github.com/MetaversalCorp/SneezeSDK), which
the engine and every language's SDK share.

| Type | Subsystem | What it reaches |
|---|---|---|
| 1 | `DATA` | The fabric's `Data` block, read only |
| 2 | `CONSOLE` | The container's [console](console.md) stream |
| 3 | `STORAGE` | The container's [storage](storage.md) |
| 4 | `NETWORK` | HTTP requests, WebSockets, and Socket.IO |
| 5 | `VIEWPORT` | The camera's position and rotation |
| 6 | `SCENE` | Reserved. No methods yet. |
| 7 | `FABRIC` | Creating and removing nodes, and connecting a map service |
| 8 | `NODE` | Changing and reading one node |
| 9 | `CHRONO` | The wall clock and calendar |
| 10 | `PERFORMANCE` | A steady, high-resolution clock |
| 11 | `TIMER` | Setting and clearing timers |
| 12 | `SERVICES` | The fabric's `Services` block, read only |

The engine also provides WASI, the standard WebAssembly system interface, because some
languages' runtimes expect it. It is given standard output and standard error, and no
folders, so a module cannot open the user's files.

### Checking what arrives

The engine trusts nothing in a packet. Each value is read through a cursor that stops at
the declared size, and a request is carried out only if the packet is exactly as long as
its method requires. Text and larger blocks are passed as a position and a length, and are
copied only after both are checked against the guest's memory.

A guest never holds a pointer to a node. It holds an index, which the engine looks up in
the caller's own container.

---

## From host to guest: Notify

The engine reports events by calling the module's `Notify` export with a packet of the
same form. To place it in the guest's memory, it calls the module's `Alloc` export first,
and `Free` afterwards. The events are timers coming due, network activity, and clicks on
panels.

Timers and network events are delivered by their own groups of threads, which the
[control](control.md) system runs. Two rules keep them safe:

- **One event at a time for each store.** Different stores can run at the same time, but a
  module never has two hooks running at once.
- **Events wait in a queue.** A download finishes on a network thread, which must not enter
  a sandbox. It puts an event in the queue, and a thread that holds the store's lock
  delivers it.

Each connection has a receive queue of 16 MB. When a module does not collect its messages
and the queue fills, new ones are dropped.

---

## Current limitations

- **There is no limit on a module's running time or memory.** A hook that never returns
  blocks its store for good.
- **Dormant instances keep their memory** until the container closes.
- **`SCENE` has no methods.** A module cannot change the scene's ambient or directional
  light; those come from the fabric's `Primary` block.

---

## See also

- [Modules](../fabrics/modules.md) -- writing one.
- [Container](container.md) -- the identity behind each store.
- [Scene](scene.md) -- the nodes that `FABRIC` and `NODE` calls change.
- [`Wasm.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/deps/wasm/Wasm.md) --
  the engine's own reference, with every method and the locking rules in detail.

---

[Systems index](index.md) · Previous: [MSF](msf.md) · Next: [SPIR-V](spirv.md)
