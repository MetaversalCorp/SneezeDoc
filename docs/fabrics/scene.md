---
title: Building a Scene
tier: Fabrics
audience: [author]
sources:
  - src/context/scene/RmcObject.cpp
  - src/context/scene/Scene.cpp
verified: 0104cd5
nav:
  prev: fabrics/quickstart.md
  next: fabrics/modules.md
---

# Building a Scene

How to place objects, give them sizes, light them, and choose where the viewer starts.
Everything here is written in the fabric file. The [node tree
specification](../spec/msf-node-tree.md) has every key.

---

## Space

- **Z is up.** +X is forward (east), +Y is left (north), +Z is up.
- Distances are in **metres**.
- Every position, rotation, and scale is **relative to the parent node**.

Most 3D tools and most code you will find online use Y-up. Convert before you write
positions: `[x, y, z]` in glTF or three.js is `[x, -z, y]` here. A glTF **model** needs no
conversion; the browser stands it up for you.

---

## Nodes

```json
{
   "sType": "physical",
   "wsName": "Table",
   "Resource": { "sReference": "assets/Table.glb" },
   "dp3Position": [2.0, 0.0, 0.0],
   "dq4Rotation": [0.0, 0.0, 0.7071, 0.7071],
   "dd3Scale": [1.0, 1.0, 1.0],
   "dd3Bound": [1.6, 0.8, 0.75],
   "aChild": []
}
```

| Key | Meaning |
|---|---|
| `sType` | The kind of node. For ordinary objects use `physical`. Lights are `point-light` and `spot-light`. |
| `Resource.sReference` | A glTF or GLB model. At most 127 bytes. |
| `dp3Position` | Where the node's origin goes in its parent. |
| `dq4Rotation` | A quaternion, `[x, y, z, w]`. |
| `dd3Bound` | The node's size: `[width in x, width in y, height]`, before scaling. The box stands on the node's origin. |
| `aChild` | The nodes inside this one. They move, turn, and scale with it. |

A node without a `Resource` draws nothing and is useful as a group: place it, put parts in
its `aChild`, and move them all together.

### Model origins

Give models an origin **at the middle of their base**. Then `dp3Position` is where the
object stands, and stacking one thing on another is adding heights. `dd3Bound` assumes the
same origin.

### Bounds

Always write `dd3Bound`, and make a parent's cover its children. The browser compares it
with the screen to decide when a node is worth drawing; a bound that is far too small
makes an object vanish at a distance.

### Rotations

To turn an object by an angle `a` about the up axis:

```text
dq4Rotation = [0, 0, sin (a / 2), cos (a / 2)]
```

| Turn, seen from above | `dq4Rotation` |
|---|---|
| None | `[0, 0, 0, 1]` |
| 90 degrees left | `[0, 0, 0.7071, 0.7071]` |
| 180 degrees | `[0, 0, 1, 0]` |
| 90 degrees right | `[0, 0, -0.7071, 0.7071]` |

To aim something's +X (a spot light, the sun, a camera) along a direction `[x, y, z]`:

```js
// Returns the dq4Rotation that turns +X to the given direction, without rolling.
function Aim (x, y, z)
{
   const dYaw   = Math.atan2 (y, x) / 2;
   const dPitch = -Math.atan2 (z, Math.hypot (x, y)) / 2;

   return [ -Math.sin (dYaw) * Math.sin (dPitch), Math.cos (dYaw) * Math.sin (dPitch), Math.sin (dYaw) * Math.cos (dPitch), Math.cos (dYaw) * Math.cos (dPitch) ];
}
```

---

## Lights

There are two kinds, written in two places.

**Light for the whole scene** goes in the `Primary` block:

```json
"Primary":
{
   "Ambient":     { "fBrightness": 0.3, "rgbColor": "FFFFFF" },
   "Directional": { "fBrightness": 0.6, "rgbColor": "FFF4E0", "dq4Rotation": [0.0, 0.5808, 0.6663, 0.468] }
}
```

`Ambient` comes from everywhere. `Directional` is parallel light, like the sun's;
`dq4Rotation` turns +X to the way the light travels.

- With neither, the scene gets full white ambient light, so nothing is dark by accident.
- With `Directional` alone there is no ambient light, and unlit sides are black. Write both.

**Lights in the scene** are nodes, placed like any other:

```json
{ "sType": "point-light", "dp3Position": [0, 0, 2.2], "fBrightness": 20, "rgbColor": "FFE0B0" }
```

```json
{
   "sType": "spot-light", "dp3Position": [-0.5, -0.45, 0.514], "dq4Rotation": [0.0, -0.0119, 0.3582, 0.9336],
   "fBrightness": 0.4, "rgbColor": "B8CCFF", "fAngleOpening": 40, "fAngleFalloff": 12
}
```

A spot light shines along its own +X. `fAngleOpening` is the full width of its cone and
`fAngleFalloff` how far inside the edge it starts to fade, both in degrees. Brightness
falls with the square of the distance: a light twice as far away needs four times the
`fBrightness`.

---

## The camera

`Primary.Camera` says where the viewer starts:

```json
"Camera": { "dp3Position": [-3.0, 0.0, 1.6], "dq4Rotation": [0.0, 0.0, 0.0, 1.0] }
```

This stands 3 m behind the origin at eye height, looking along +X at it. Leave `Camera`
out and the browser chooses a view.

Only the fabric the viewer opened has its `Primary` read. A fabric
[attached](attachments.md) inside another cannot change the light or the camera.

---

## Large scenes

A tree written in the file is loaded all at once. That suits hundreds of nodes, not
millions. For a world too large to send in one piece, use a [map service](map-services.md),
which sends only what is near.

---

## See also

- [MSF Node Tree Format](../spec/msf-node-tree.md) -- planets, orbits, terrain, and every other type.
- [Example 02](../examples/02-stool-and-bucket.md) -- a lit scene, explained line by line.

---

[Building Fabrics](index.md) | [Home](../Home.md)
