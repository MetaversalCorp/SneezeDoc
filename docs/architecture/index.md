---
title: Architecture
tier: Architecture
sources: []
verified: 0104cd5
---

# Architecture

How Sneeze is put together: the major objects, who owns whom, how data flows from a network address to a rendered frame, and the rules the codebase holds itself to.

Read them in order:

1. [Architecture Overview](overview.md) -- the parts, and who owns each one.
2. [Lifecycle](lifecycle.md) -- starting, stopping, sessions, and folders.
3. [Fabric Loading](fabric-loading.md) -- from an address to a live scene, and what can go wrong.
4. [Threading Model](threading.md) -- which threads do what, and the locks between them.
5. [Trust & Isolation](trust-and-isolation.md) -- running code from strangers, and what is not finished.
6. [Coding Conventions](conventions.md) -- the rules the engine's code follows.

The [Open Metaverse Browser Architecture](sneeze-architecture.md) is the full proposal behind the engine. It describes the goal rather than what is built today.

---

[Home](../Home.md)
