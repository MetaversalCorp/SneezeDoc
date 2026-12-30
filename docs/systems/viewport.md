---
title: Viewport System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Viewport.h
  - include/CameraFrame.h
  - src/context/viewport/Viewport.h
  - src/context/viewport/Viewport.cpp
  - src/context/viewport/AnariRenderer.h
  - src/context/viewport/AnariRenderer.cpp
  - src/context/viewport/GltfMesh.cpp
  - src/context/viewport/UVSphere.cpp
  - src/context/scene/CameraFrame.cpp
  - src/sneeze/control/Compositor.cpp
verified: 0104cd5
nav:
  prev: systems/console.md
  next: systems/msf.md
---

# Viewport System

A `VIEWPORT` is what a user looks through: the camera, the input that moves it, the settings that change how the world is presented, the simulated clock, and the path a finished frame takes to the host's window. Each [context](context.md) has one. This page is for people embedding the engine or changing how it draws.

---

## Why it exists

The renderer has to be created, used, and destroyed on one thread, and that thread is not the host's. The viewport hides this. The host hands it a window and raw input from any thread and gets frames back, without touching the renderer or the scene.

---

## Turning it on and off

`Activate (IVIEWPORT*)` posts a job to the [compositor](control.md), which creates the renderer on its own thread and starts drawing. `Deactivate ()` cancels that job and blocks until the renderer is gone. A viewport that is never activated costs nothing to draw, so a background tab can keep its scene loaded.

The camera, the settings, and the clock belong to the viewport, not to the job, so they survive a deactivate and activate.

The host implements three methods:

| `IVIEWPORT` | Purpose |
|---|---|
| `FrameWindow ()` | A native window handle to draw into, or null |
| `FrameSize (nWidth, nHeight)` | The current size in pixels |
| `OnFrameReady (pFB, nFbW, nFbH)` | A finished frame, when the engine is not drawing into the window itself |

If the host supplies a window and the rendering device supports drawing into it, frames go straight to the screen. Otherwise the engine reads each frame back and calls `OnFrameReady`. `FrameBuffer_Capture` and `FrameBuffer_Release` give locked access to the last frame; always call them as a pair.

---

## The camera

The camera flies freely. There is no orbit point.

- Dragging the mouse turns the head. The wheel glides toward whatever is under the pointer.
- W, A, S, D, Q, and E move. The arrow keys turn. Shift goes faster.
- Speed depends on the height above the nearest surface, so the same keys work inside a room and between planets.
- Inside a planet's bound, up is the +Z axis of the nearest terrestrial object that contains the camera, or of the planet's surface node if there is none, or of the planet itself. It isn't worked out from the ground below. The camera rides along as the planet turns. In open space, up comes from the smallest star system, galaxy, or universe the camera is in. The view never rolls.

The host sends input through `Input_Mouse`, `Input_Key`, and `Input_MoveScale` (a user preference that multiplies travel speed).

### Setting and reading the pose

`Camera (const CAMERA&)` places the camera at a world position in metres with a quaternion. An identity rotation looks along +X with +Z up. Once the user moves, control passes to them. `Camera_Live (dp3Position, dq4Rotation)` reports where the picture on screen is actually drawn from, which is the one to use when you want the user's current position.

When a scene loads, the first of these that exists places the camera:

1. `Position` and `Rotation` in the query string of the fabric's URL.
2. `Primary.Camera` in the fabric.
3. A view that fits the whole scene.

---

## Clicking on panels

`Ray_From_Pointer (nX, nY, dp3Origin, dv3Direction)` turns a pixel into a ray in world metres, using the camera that drew the last frame. It returns `false` until a frame has been drawn. `Input_Ray (dp3Origin, dv3Direction, ePhase)` queues that ray as a move, press, or release.

The compositor finds the panel the ray hits and passes the pointer to that panel's document. If an element with an `id` was clicked, the owning fabric's module is told. A press that lands on a panel holds the pointer until release, so the camera doesn't turn at the same time.

A host with its own pointing device, such as a hand controller, can call `Input_Ray` directly.

---

## Presentation settings

These are per viewport and can be set from any thread:

| Setting | Range | Effect |
|---|---|---|
| `Ambient` | 0 to 1 | Brightness of the scene's ambient light |
| `Zoom` | 0.1 to 10 | Magnification. At 1, things look the size the eye would see them |
| `Spread` | 0.1 to 1 | Pulls celestial systems closer together. At 1, distances are true |
| `TimeScale` | any | Simulated seconds per real second. 0 stops the clock; negative runs it backward |
| `TrailLength` | 0 to 1 | How much of a full orbit each trail covers |

Each time a primary fabric loads, every value is set from the fabric if it gives one, else from the user's saved default (`ENGINE::CONFIG::Default`), else from the engine's built-in value. `SCENE::Presentation_Reset ()` does the same on request, leaving the camera alone.

`DisplayScale` tells the engine how many physical pixels make up a logical one, so that zoom looks the same on every display.

---

## Simulated time

The viewport keeps a clock that drives every orbit and spin. It counts in units of 1/64 second of Terrestrial Time since the J2000.0 epoch. It starts at the time the fabric gives, else the real time, and runs at `TimeScale`.

`Time ()` reads it, `Time (ttNow)` sets it, and `Time_Reset ()` returns to the present. `Time_Parse` and `Time_Format` convert to and from UTC strings such as `2027-01-01T00:00:00Z`.

---

## The renderer

`VIEWPORT::RENDERER` is an internal interface with one implementation, `RENDERER::ANARI`. [ANARI](../overview/standards.md) is the Khronos rendering API. The device is loaded by name from `IENGINE::sRenderer ()`, normally Halogen, which is built on Filament.

The renderer keeps its own copy of the scene between frames and uploads only what changed. `Scene_Invalidate ()` can be called from any thread to make it rebuild from scratch on the next frame. New meshes are admitted a few at a time, so a large scene fills in over several frames instead of freezing.

Placed lights (point, spot, and stars) come from nodes. Ambient and directional light belong to the scene and come only from the primary fabric, so an attached fabric cannot change the lighting of the world it is in.

---

## Threading

- The renderer is touched only by the compositor thread.
- Input, presentation settings, the clock, and `Camera ()` can be used from any thread.
- `Deactivate ()` blocks. Don't call it while holding a lock that your `IVIEWPORT` methods need.
- `Ray_Captured` and `View ()` belong to the compositor.

---

## Current limitations

- **`MOVEMENT`, `POSITION`, `RENDERING`, `Input_Digit`, and `Input_KeyEdge` are marked temporary** in the header and will be removed. Don't build on them.
- **Viewports share one drawing thread**, so several active at once slow each other down.

---

## See also

- [Embedding Sneeze](../guides/embedding-sneeze.md): a working host, step by step.
- [Control](control.md): the frame, in order.
- [Resources](resources.md): how models and textures reach the renderer.
- [Fabric file format](../spec/msf-fabric-file.md): the `Primary` block that sets these values.
- [`Viewport.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/context/viewport/Viewport.md): the engine's own notes, with the constants.

---

[Systems index](index.md) · Prev: [Console](console.md) · Next: [MSF](msf.md)
