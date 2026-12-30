---
title: "Example 08 - Visitors Who See Each Other"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/07-web-api.md
  next: examples/09-map-service.md
---

# Example 08 - Visitors Who See Each Other

A room with a stool in it, where everyone sees everyone else. Each visitor is a coloured
cube that floats just above where they are, and turns as they look around. A panel over the
stool says how many others are here.

**Open it:** `http://localhost:8080/shared.json`, in **two** windows. Then:

1. Both windows start in the same place, so at first you see no cube. In the first window,
   hold **W** to walk to the stool.
2. Look at the second window. A cube is now ahead of you: that is the first window's visitor.
3. Drag to look around in the first window, and watch the cube turn in the second.
4. Close the first window. The cube disappears, and the panel says that nobody else is here.

The cube is a little above eye level. If you lose it, back away with **S** or look up.

| Part | File |
|---|---|
| Front end: a module | [`examples/wasm/shared/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/shared/src/lib.rs) |
| Back end: the "Shared space" part | [`examples/server/server.js`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/server/server.js) |
| The fabric that joins them | [`examples/shared.json`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/shared.json) |

Read [Example 05](05-live-data.md) first. This one connects and reconnects in the same way,
and explains only what is new.

---

## The messages

A module sends its visitor's pose, which is where they are and which way they look:

```json
{ "dp3Position": [-3.0, 0.0, 1.2], "dq4Rotation": [0.0, 0.0, 0.0, 1.0] }
```

Ten times a second, the server sends each visitor a list of the **others**:

```json
{ "aVisitor": [ { "nId": 7, "Pose": { "dp3Position": [2.0, 1.0, 1.5], "dq4Rotation": [0.0, 0.0, 1.0, 0.0] } } ] }
```

The server leaves you out of your own list, so the module never has to work out which
visitor it is.

---

## The front end

**Read the camera.** `pHost.Viewport ()` gives the viewer's position and rotation:

```rust
if let (Some (pSocket), Some ((dX, dY, dZ)), Some ((qX, qY, qZ, qW))) = (&pState.pSocket, pViewport.Position (), pViewport.Rotation ())
```

The module looks 10 times a second, and sends only if something changed. A visitor who
stands still costs nothing.

**Add, move, and remove.** For each visitor in the list, the module makes a cube, or notes
where an existing one should go. A cube whose visitor is no longer listed is removed with
`Node_Close`.

**Smooth the movement.** Ten updates a second would look jerky. A timer runs 30 times a
second and moves each cube a quarter of the way to its latest pose, so it glides.

**Clear up when the connection ends.** `Socket_Closed` removes every cube. The others may
be gone by the time the server is back.

---

## The back end

In example 05 the server accepts no positions. Here it must, because only you know where
you are. So it checks each pose before passing it on:

- There are exactly three numbers and four numbers, and each one is finite.
- The position is within 1000 m of the middle.
- The rotation has a length of 1.

It then passes on only those seven numbers, and nothing else that was in the message. A
pose that fails is ignored, and the last good one stays.

It gives each visitor their number itself, and accepts at most 32. Every visitor is told
about every other, so twice the visitors means four times the traffic.

**This does not stop cheating.** A visitor can still claim to be anywhere in the room. If
that matters, as in a game, have the server also check how far they moved since last time.

---

## Know the limits

The camera is measured from the centre of the fabric that was **opened**. Open this fabric
directly. If you [attach](06-attachments.md) it inside another at some distance, the
cubes appear in the wrong place.

---

## Try it

- Swap `ColorCube.glb` for another model.
- Give each visitor a name: a [panel](../fabrics/panels.md) as a child of the cube.
- Set `SMOOTHING` to 1.0 and see how the cubes jump.

---

[Example 07](07-web-api.md) | [Examples](index.md) | Next: [Example 09](09-map-service.md) | [Home](../Home.md)
