---
title: "Example 02 - A Bucket on the Stool"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/01-stool.md
  next: examples/03-signing.md
---

# Example 02 - A Bucket on the Stool

The stool gets three children: a bucket and two spot lights. This example shows how nodes
are placed, and the two kinds of light.

**Open it:** `http://localhost:8080/stool-and-bucket.json`

---

## The fabric

```json
{
   "Container": "example-stool-bucket",
   "Services": {},
   "Modules":
   [
      { "sUrl": "wasm/map.wasm" }
   ],
   "Primary":
   {
      "Ambient":     { "fBrightness": 0.05, "rgbColor": "FFFFFF" },
      "Directional": { "fBrightness": 0.5,  "rgbColor": "FFFFFF", "dq4Rotation": [0.0, 0.5808, 0.6663, 0.468] }
   },
   "Data":
   {
      "Scene":
      {
         "sType": "physical",
         "wsName": "Stool",
         "Resource": { "sReference": "assets/Stool.glb" },
         "dd3Bound": [0.3, 0.32, 0.64],
         "aChild":
         [
            {
               "sType": "physical",
               "wsName": "Bucket",
               "Resource": { "sReference": "assets/Bucket.glb" },
               "dp3Position": [0.0, 0.0, 0.428],
               "dd3Bound": [0.25, 0.24, 0.21]
            },
            {
               "sType": "spot-light",
               "wsName": "Fill Light",
               "dp3Position": [-0.5, -0.45, 0.514],
               "dq4Rotation": [0.0, -0.0119, 0.3582, 0.9336],
               "rgbColor": "B8CCFF",
               "fBrightness": 0.4,
               "fAngleOpening": 40.0,
               "fAngleFalloff": 12.0
            },
            {
               "sType": "spot-light",
               "wsName": "Rim Light",
               "dp3Position": [-0.15, 0.55, 0.814],
               "dq4Rotation": [0.0, 0.2846, -0.5489, 0.786],
               "rgbColor": "FFE0B0",
               "fBrightness": 0.4,
               "fAngleOpening": 35.0,
               "fAngleFalloff": 10.0
            }
         ]
      }
   }
}
```

---

## Children

`aChild` holds the nodes inside the stool. They are placed relative to it, so moving the
stool moves the bucket and the lights too.

The bucket's `dp3Position` is `[0, 0, 0.428]`: no change sideways, and 0.428 m **up**, the
height of the seat. Z is up. Both models have their origin in the middle of their base,
which is why the height of the seat is the only number needed.

---

## Light for the whole scene

`Primary` sets up the view, and applies when the fabric is opened directly.

- **`Ambient`** comes from everywhere. At 0.05 it only keeps the shadows from being black.
- **`Directional`** is parallel light, like the sun's. Its `dq4Rotation` turns +X to the
  way the light travels: here, down and to one side.

As soon as you write `Directional`, the browser stops adding its own ambient light, so
write both.

---

## Lights in the scene

The spot lights are nodes, with a position and a direction. A spot light shines along its
own +X, so `dq4Rotation` aims it. [Building a Scene](../fabrics/scene.md#rotations) has a
short function that works out the numbers.

- `fBrightness` is in candela. It looks small because the lights are half a metre away.
- `fAngleOpening` is the full width of the cone, in degrees.
- `fAngleFalloff` is how much of the edge fades out, in degrees.

The fill light is cool and comes from the front, softening the shadows. The rim light is
warm and comes from behind and above, picking out the edge of the bucket.

---

## Try it

- Set the bucket's `dp3Position` to `[0.5, 0.0, 0.0]` to stand it on the floor.
- Move the **stool**, and see the bucket follow.
- Remove `Primary`. The scene goes flat, as in Example 01.

---

[Example 01](01-stool.md) | [Examples](index.md) | Next: [Example 03](03-signing.md) | [Home](../Home.md)
