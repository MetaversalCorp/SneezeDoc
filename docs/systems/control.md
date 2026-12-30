---
title: Control System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/sneeze/Engine.h
  - src/sneeze/Thread.cpp
  - src/sneeze/control/Control.h
  - src/sneeze/control/Control.cpp
  - src/sneeze/control/Pool.cpp
  - src/sneeze/control/Pool_Queue.cpp
  - src/sneeze/control/Pool_Cycle.cpp
  - src/sneeze/control/Agent.cpp
  - src/sneeze/control/Compositor.cpp
  - src/sneeze/control/Scrub.cpp
  - src/sneeze/control/Fetch.cpp
  - src/sneeze/control/AgentTimer.cpp
  - src/sneeze/control/AgentNetwork.cpp
  - src/sneeze/control/AgentResource.cpp
  - src/sneeze/control/AgentC.cpp
  - src/sneeze/control/IJob.cpp
verified: 0104cd5
nav:
  prev: systems/engine.md
  next: systems/context.md
---

# Control System

The control system is the engine's scheduler. It owns one thread that creates every pool of worker threads, keeps time for them, and shuts them down in order. This page covers the thread base class, the pools and their agents, the jobs they run, and what the compositor does in a frame. None of these classes is public; they are what runs behind [`ENGINE`](engine.md).

---

## Why it exists

The engine downloads files, builds models, runs sandboxed code, and draws frames, all at once. Threads started wherever they are needed tend to outlive the objects they use and to race each other at shutdown. `CONTROL` replaces that with a fixed set of threads, created in one place, fed through typed queues, and joined in one place.

---

## THREAD

Every engine-managed thread here derives from `THREAD` (`Engine.h`, `Thread.cpp`), which wraps a `std::thread`, a mutex, a condition variable, and a shutdown flag. The derived class implements `Main ()`.

- `Initialize ()` starts the thread and waits until `Main ()` calls `Ready (bResult)`, so the caller knows whether startup worked.
- `Signal (bShutdown)` wakes the thread. Passing `true` also sets the shutdown flag, which is never cleared.
- `Wait (predicate)` and `Wait (duration)` sleep on the condition variable.
- `Join ()` signals shutdown and joins.

Two rules matter when you edit this code:

1. **`Wait` does not check for shutdown.** The predicate does. Agents wait on `Job ()` or `Tick ()`, which does the work and returns `IsShutdown ()`. Do not add a second check in `Main ()`.
2. **Every derived destructor calls `Join ()` first.** C++ destroys a derived class's members before the base destructor runs, so joining in `~THREAD ()` alone would leave `Main ()` using freed members.

---

## CONTROL and the metronome

`CONTROL::Main ()` builds the pools from a table in `Control.cpp`, then loops: work out the time since a fixed starting point, tick every pool, wait 1 ms. Measuring from a fixed point rather than adding up intervals keeps the schedule from drifting. On Windows it raises the system timer resolution to 1 ms while it runs. On shutdown it stops and deletes the pools.

| Pool | Agent | Threads | Rate | Work |
|---|---|---|---|---|
| 0 | `COMPOSITOR` | 1 | on demand | Draws every active viewport |
| 1 | `SCRUB` | 2 | on demand | Deletes temporary folders |
| 2 | `FETCH` | 16 | on demand | HTTP downloads |
| 3 | `TIMER` | 4 | 1000 Hz | Fires modules' timers |
| 4 | `NETWORK` | 4 | 1000 Hz | Delivers request and socket events to modules |
| 5 | `C` | 1 | 30 Hz | Placeholder; does nothing |
| 6 | `RESOURCE` | 4 | on demand | Opens and builds models, textures, tilesets, and panels |

That is 32 agents plus the engine thread. Sockets add their own I/O threads; see [Network](network.md#sockets).

---

## Pools and jobs

A `POOL` owns its agents and, if it has a rate, wakes them on each tick. Two kinds add a queue:

- **`POOL_QUEUE`** holds jobs that run once. `Post ()` adds a job and wakes the first idle agent. `FETCH`, `SCRUB`, and `RESOURCE` use it.
- **`POOL_CYCLE`** holds the compositor's jobs, which stay in the pool until removed because a viewport is drawn again and again from the same job.

Jobs derive from `IJOB`, which carries a cancelled flag.

| Job | Carries |
|---|---|
| `JOB_FETCH` | URL, paths, integrity hash, and a `NETWORK::REQUEST` (verb, headers, body, timeout, size cap). A notify-only fetch does no download; it exists to deliver a cached result asynchronously. |
| `JOB_SCRUB` | One folder to delete. The agent refuses any path that isn't under `/Transitory/`. |
| `JOB_RESOURCE` | One step of the [resource manager](resources.md)'s work, or a panel or model build for a node. |
| `JOB_COMPOSITOR` | A viewport and a state: `CREATE`, `RENDER`, `PRESENT`, `DESTROY`. |

`JOB_COMPOSITOR::Cancel ()` blocks the caller until the compositor has destroyed the renderer, which is what makes `VIEWPORT::Deactivate ()` safe.

---

## Timers and network events for modules

A module's timer, or the arrival of a response, has to become a call into WebAssembly. Those calls must be made one at a time per [WASM store](wasm.md), and never while holding a network lock.

The `TIMER` agents take due entries from the engine's timer service, and the `NETWORK` agents take queued events from its network service. Each service gives an agent work only for a store that has nothing in flight, so agents never wait on each other for the same store. The code that finished the download only adds to the queue; these agents make the call.

---

## What the compositor does in a frame

There is one compositor thread because the renderer must be created, used, and destroyed on a single thread. All viewports take turns on it.

For each viewport, `Execute_Render`:

1. Applies the user's input to the camera and sets the frame's simulated time from the viewport's clock.
2. Walks the scene tree from the root fabric, following attachments into other fabrics, and collects what to draw: bodies, orbit trails, rings, models, tilesets, panels, labels, guides, and lights.
3. Asks the [resource manager](resources.md) for the files belonging to nodes that are large enough on screen to matter. Anything not ready is left out of this frame.
4. Converts positions from double-precision metres to single-precision offsets from a point near the eye, and submits them to the renderer.
5. After the frame, collapses and expands [map nodes](map-services.md) that crossed a distance threshold, and releases resources nobody asked for.

`Execute_Present` then copies the frame to the host, unless the renderer is drawing straight into the host's window.

Everything is drawn at true size in metres. There is no global scale factor. The user's *spread* setting can pull celestial systems closer together, and it is the only thing that moves a body from its true position.

State that must survive a tab switch, such as whether the camera has been placed and which resources are held, lives in `VIEWPORT::COMPOSITOR_STATE`, not on the job. `Deactivate` and `Activate` destroy and recreate the job.

The thresholds and formulas change often, so they are not repeated here. See [`Control.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/sneeze/control/Control.md) in the engine repository.

---

## Current limitations

- **One thread draws every viewport**, so the frame time grows with the number of active viewports.
- **Queues have no upper limit.** A producer can post far more fetches than sixteen agents can keep up with.
- **The `C` pool does no work.**

---

## See also

- [Threading Model](../architecture/threading.md): the same machinery from above, and the locks around it.
- [Viewport](viewport.md): the camera, input, and the frame handoff.
- [Resources](resources.md), [Network](network.md), and [WASM](wasm.md): who posts the work.

---

[Systems index](index.md) · Prev: [Engine](engine.md) · Next: [Context](context.md)
