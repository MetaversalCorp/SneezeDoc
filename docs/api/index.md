---
title: C++ API
tier: API
audience: [integrator, contributor]
sources:
  - include/Sneeze.h
  - include/Context.h
  - include/Container.h
  - include/Console.h
  - include/Network.h
  - include/Storage.h
  - include/Scene.h
  - include/Viewport.h
  - include/Msf.h
  - include/Persona.h
  - include/Image.h
  - include/CameraFrame.h
verified: 0104cd5
nav:
  prev: systems/persona.md
  next: guides/index.md
---

# C++ API

This page is the map to Sneeze's public C++ headers: what each one declares, and where to read about it. The headers are the reference. They are commented, and they are always current, so this page doesn't repeat them.

You need this only to embed the engine or work on it. Fabrics don't use it: modules call the engine through the [SDK](../fabrics/modules.md).

Most hosts include `Sneeze.h`, which brings in all of the others except `Image.h` and `CameraFrame.h`, and use only the first three sections below. Everything is in `namespace SNEEZE`.

---

## Sneeze.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Sneeze.h) · Read [Embedding Sneeze](../guides/embedding-sneeze.md) and [Engine](../systems/engine.md)

| Name | What it is |
|---|---|
| `ENGINE` | The engine. Create one, and open contexts with it |
| `ENGINE::CONFIG` | Guides, labels, and the user's default presentation settings |
| `ENGINE::UI_GUARD` | The lock to hold while using RmlUi |
| `IENGINE` | You implement it: data folder, renderer name, and log |
| `ICONTEXT` | You implement it: events for an inspector. All optional |
| `IVIEWPORT` | You implement it: the window |

---

## Context.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Context.h) · Read [Context](../systems/context.md)

| Name | What it is |
|---|---|
| `CONTEXT` | One browsing session. Get one from `ENGINE::Context_Open` |

---

## Viewport.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Viewport.h) · Read [Viewport](../systems/viewport.md)

| Name | What it is |
|---|---|
| `VIEWPORT` | A session's picture: input, camera, presentation settings, and clock |
| `VIEWPORT::CAMERA` | A camera position and rotation |

`MOVEMENT`, `POSITION`, `RENDERING`, `Input_Digit`, and `Input_KeyEdge` are marked temporary in the header. Don't build on them.

---

## Scene.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Scene.h) · Read [Scene](../systems/scene.md)

| Name | What it is |
|---|---|
| `SCENE` | A session's world |
| `FABRIC` | One source's branch of it |
| `NODE` | One thing in it |

---

## Container.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Container.h) · Read [Container](../systems/container.md)

| Name | What it is |
|---|---|
| `CONTAINER` | One source's identity, sandbox, and data |
| `CONTAINER::CID` | The identity |
| `eTRUST` | [Trust levels](../systems/container.md#trust-levels) |

---

## Network.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Network.h) · Read [Network](../systems/network.md)

| Name | What it is |
|---|---|
| `NETWORK` | The engine's downloads, cache, and sockets |
| `CACHE` | One container's way into it |
| `FILE`, `IFILE` | One request, and the callback for its result |
| `REQUEST` | A request's verb, headers, body, and limits |
| `SOCKET`, `ISOCKET` | A WebSocket, and its callbacks |
| `SOCKETIO`, `ISOCKETIO` | A Socket.IO connection, and its callbacks |

---

## Storage.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Storage.h) · Read [Storage](../systems/storage.md)

| Name | What it is |
|---|---|
| `STORAGE` | The engine's saved documents |
| `SILO` | One container's four documents |
| `eSILO_SCOPE` | Which of the four |

---

## Console.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Console.h) · Read [Console](../systems/console.md)

| Name | What it is |
|---|---|
| `CONSOLE` | The engine's log of everything fabrics print |
| `STREAM` | One container's log |
| `ENTRY` | One line |

---

## Msf.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Msf.h) · Read [MSF](../systems/msf.md)

| Name | What it is |
|---|---|
| `MSF` | Reads, checks, writes, and signs fabric files |
| `Msf_Convert` | Updates an older file. To be removed on or after March 31, 2027 |

---

## Persona.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Persona.h) · Read [Persona](../systems/persona.md)

| Name | What it is |
|---|---|
| `persona::PERSONA` | The current user's name and hash. Change it through `ENGINE::Login` |

---

## Image.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/Image.h)

| Name | What it is |
|---|---|
| `IMAGE::Decode` | Turns an image file in memory into pixels |

---

## CameraFrame.h

[View the header](https://github.com/MetaversalCorp/Sneeze/blob/main/include/CameraFrame.h)

| Name | What it is |
|---|---|
| `CameraFrame_Read`, `CameraFrame_Bind` | Read a [camera position from a fabric's URL](../spec/msf-fabric-file.md), and apply it. The engine does this itself |

---

[Home](../Home.md) · Prev: [Persona](../systems/persona.md) · Next: [Guides](../guides/index.md)
