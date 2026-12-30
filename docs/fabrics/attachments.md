---
title: Attachments
tier: Fabrics
audience: [author]
sources:
  - src/context/scene/Node.cpp
  - src/context/scene/RmcObject.cpp
  - src/context/scene/Scene.cpp
verified: 0104cd5
nav:
  prev: fabrics/map-services.md
  next: fabrics/publishing.md
---

# Attachments

A fabric can contain other fabrics, as a web page contains frames. Each one is published
separately, by anyone, and keeps its own modules and storage. A shopping street can be
one fabric whose shops each belong to someone else.
[Example 06](../examples/06-attachments.md) is a small one to open and change.

---

## Attaching a fabric

Give a node `sAttachment`, the address of the other fabric:

```json
{
   "sType": "physical",
   "wsName": "Corner shop",
   "sAttachment": "https://shop.example.com/shop.msf",
   "dp3Position": [12.0, 4.0, 0.0],
   "dq4Rotation": [0.0, 0.0, 0.7071, 0.7071],
   "dd3Bound": [10.0, 8.0, 5.0]
}
```

The other fabric's top node goes inside this one, so `dp3Position`, `dq4Rotation`, and
`dd3Scale` place the whole of it.

- Use the same `sType` as the attached fabric's top node.
- Do not give the node a `Resource` or an `aChild`. It is only a place.
- A relative address is resolved against the fabric that contains it. It is at most 127
  bytes.

---

## What the attached fabric keeps

| | |
|---|---|
| Its modules, storage, and console | Its own, unless both fabrics have the same `Container` name and the same certificate. |
| Its relative URLs | Resolved against **its own** address. |
| Its `Primary` block | **Ignored.** Only the fabric the viewer opened sets the light and the camera. |

So a fabric meant to be attached should bring its own light nodes if it needs special
light, and must not depend on its `Primary`.

There is no built-in way for two attached fabrics to talk to each other. Use a
[server](real-time.md) both connect to.

---

## Things to watch

- **Never attach a fabric to itself**, directly or through another. An attached fabric
  loads as soon as its node is created, whatever its distance, and nothing stops the loop.
- For the same reason, attaching a hundred fabrics loads a hundred at once.
- If an attached fabric cannot be loaded, its place stays empty and the Console says
  `Failed to fetch MSF from`. The rest of the scene is unaffected.

---

[Building Fabrics](index.md) | [Home](../Home.md)
