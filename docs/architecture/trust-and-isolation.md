---
title: Trust & Isolation
tier: Architecture
audience: [evaluator, integrator, contributor]
sources:
  - include/Container.h
  - include/Msf.h
  - src/context/Context.cpp
  - src/context/Container.cpp
  - src/context/msf/MsfFile.cpp
  - src/context/msf/Chain.cpp
  - src/context/scene/AccessControl.h
  - src/context/scene/AccessControl.cpp
  - src/deps/wasm/HostFunctions.cpp
verified: 5c6bf69
nav:
  prev: architecture/threading.md
  next: architecture/conventions.md
---

# Trust & Isolation

A metaverse browser runs code from people the user has never heard of, several of them at once, in one shared space. This page explains how the engine works out who wrote each part, what that code is able to reach, and which protections are not finished.

---

## Why this is harder than the web

A web page gets a rectangle of its own. Fabrics share a room. One signer's lamp stands on another's table, and neither has agreed to trust the other. The engine can't separate them by window, so it separates them by **owner**.

---

## Who wrote it?

A signed [MSF](../systems/msf.md) file carries its signer's certificate. The engine asks two questions:

1. **Is the signature right?** If so, the file is exactly what the certificate's owner signed.
2. **Does the certificate lead to an authority this computer trusts?** If so, someone has checked who the owner is.

The answers become a level:

| Level | Meaning |
|---|---|
| `kTRUST_UNTRUSTED` | Unsigned, or the signature is wrong |
| `kTRUST_UNVERIFIED` | Properly signed, by someone nobody vouches for. Self-signed certificates land here |
| `kTRUST_EXPIRED` | Trusted, but a certificate is out of date |
| `kTRUST_VERIFIED` | Trusted and current |
| `kTRUST_ROOT` | The engine itself |

**The level informs; it doesn't block.** A fabric at any level loads and runs. The host can read the level and decide what to tell the user.

A signer is recognized by the hash of their **public key**, so a renewed certificate for the same key is still the same signer.

Modules are covered too. The signed file lists each module's hash, and a module that doesn't match is not run. So a signature on the file is a signature on the code.

---

## What can it reach?

Each identity gets a [container](../systems/container.md), and the container is the boundary.

**Code** runs as WebAssembly, with its own memory. It can't touch the engine's memory, another module's, or the computer. All it can do is call the engine, through the calls the engine offers.

**Saved data, cached files, and logs** are kept in folders named after the signer's key and the user. A module has no way to name another signer's folder.

**The scene** is divided by node tables. A module refers to nodes by number, and the engine looks the number up in the module's own container. Another signer's nodes aren't in that table, so there is no number that reaches them.

**The network is open.** A module can contact any server, and there is no equivalent of the web's same-origin rule. The server sees the user's IP address, as it would with a web page.

Fabrics with the same signer *and* the same container name share a container, and can reach each other's data. Use different names to keep them apart.

---

## What is not finished

Take these into account before running content you don't trust:

- **No limit on processor time or memory.** A module stuck in a loop holds up its container, and one that keeps allocating can exhaust memory. The WebAssembly runtime supports limits, but they aren't switched on.
- **No limit on storage.**
- **Private nodes and fabrics aren't enforced.** `AccessControl.cpp` has the rules for one source reading another's nodes, but nothing calls it yet. At present no module can read another container's nodes at all.
- **No permission prompts.** A panel can show the camera, for example, and the only prompt is the operating system's.
- **The user's identity is only a name.** See [Persona](../systems/persona.md).

---

## See also

- [Example 03: signing a fabric](../examples/03-signing.md).
- [MSF](../systems/msf.md), [Container](../systems/container.md), and [WASM](../systems/wasm.md).
- [C++ API](../api/index.md).

---

[Home](../Home.md) · Prev: [Threading Model](threading.md) · Next: [Coding Conventions](conventions.md)
