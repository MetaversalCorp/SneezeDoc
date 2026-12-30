---
title: Engine System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Sneeze.h
  - src/sneeze/Engine.cpp
  - src/sneeze/Engine.h
verified: 0104cd5
nav:
  prev: architecture/conventions.md
  next: systems/control.md
---

# Engine System

`ENGINE` is the one object a host application creates. It owns every shared service, every open session, and the folders on disk. This page covers what it owns, the order it starts and stops things, its settings, and the cache layout. For a working host, see [Embedding Sneeze](../guides/embedding-sneeze.md).

---

## Why it exists

A host needs a single thing to create, configure, and destroy, and a clear answer when startup fails. `ENGINE` brings each part up only if the one before it worked, and takes them down in reverse.

---

## What the host supplies

The host implements `IENGINE`:

| Method | Purpose |
|---|---|
| `sAppDataPath ()` | Where the engine may write. If it is empty, startup fails |
| `sRenderer ()` | The name of the ANARI device to load, such as `halogen`. Read when a viewport is activated, so a wrong name shows up then |
| `Log (Level, sModule, sMessage)` | Receives every log line, from any thread |

---

## Starting and stopping

`Initialize ()`, or `Initialize (Config)`, starts these in order:

1. `PERSONA`, the local user identity
2. `WASM_RUNTIME`, the sandbox for modules
3. `SPV_PIPELINE`, shader validation
4. `XR_RUNTIME`, headset access
5. `CAPTURE`, live cameras
6. `UI_CONTEXT`, the panel toolkit
7. curl
8. [`CONTROL`](control.md), which starts the worker threads
9. The cache folders
10. `CONSOLE`, `NETWORK`, and `STORAGE`
11. [`RESOURCE_MANAGER`](resources.md)

If any step fails, the engine logs why and returns `false`. Destroy it; there is no retry.

The destructor closes every open context, queues the session folder for deletion, and then goes through the list backward. The resource manager, storage, network, and console go before `CONTROL` because they need its threads to finish work already under way.

---

## Sessions

A [context](context.md) is one session, like a browser tab.

```cpp
CONTEXT* pContext = pEngine->Context_Open (pHost, sUrl, CONTEXT::kSESSION_PERSISTENT, bReset);
```

- `pHost` is the host's `ICONTEXT`, which receives inspector events.
- `kSESSION_PERSISTENT` keeps its files between runs. `kSESSION_TRANSITORY` deletes them at the end.
- `bReset` clears the cache for this fabric as it loads.

`Context_Close (pContext)` ends it.

---

## Settings

`ENGINE::CONFIG` can be passed at startup and changed later with `SetConfig`.

| Field | Effect |
|---|---|
| `bGuides_Body` | Draws axes, equator, and meridians on celestial bodies |
| `bGuides_Orbit` | Draws the geometry of orbits |
| `bLabels_Body` | Draws the names of bodies |
| `Default` | The user's preferred ambient, zoom, spread, time scale, and trail length |

Each value in `Default` has its own flag. It is used only when the flag is set and the fabric doesn't give a value of its own. See [Viewport](viewport.md#presentation-settings).

---

## Folders

```text
<sAppDataPath>/Sneeze/Cache/
├── network_reset.json     when caches were cleared
├── Persistent/            kept between runs
└── Transitory/
    ├── s<8 hex>/          this run
    └── v<8 hex>/          one per context
```

At startup the engine deletes any `s` or `v` folder left by a run that crashed. Before deleting anything it checks that the folder is directly inside `Transitory` and that the name has exactly this form, so a bad path can't cause the wrong folder to be removed.

---

## Sharing RmlUi with the host

In-scene panels use RmlUi, which keeps one set of global state per process and is not thread-safe. If your application also uses RmlUi for its own windows, hold `ENGINE::UI_GUARD` around every RmlUi call you make:

```cpp
{
   SNEEZE::ENGINE::UI_GUARD guard;

   pRml_Context->Update ();
   pRml_Context->Render ();
}
```

The engine loads no fonts. Panels use whatever fonts the host has loaded into RmlUi.

---

## Threading

`Initialize` runs on the caller's thread and starts the others. The list of contexts has its own mutex, held for as long as a context takes to close.

---

## See also

- [Lifecycle](../architecture/lifecycle.md): the same order, with the reasons.
- [Control](control.md), [Context](context.md), and [Persona](persona.md).
- [C++ API](../api/index.md): where each class is declared.

---

[Systems index](index.md) · Next: [Control](control.md)
