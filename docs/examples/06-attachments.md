---
title: "Example 06 - Fabrics Inside a Fabric"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/05-live-data.md
  next: examples/07-web-api.md
---

# Example 06 - Fabrics Inside a Fabric

One fabric that contains two others: the stool and bucket from example 02 on the left, and
the counter from example 04 on the right. Neither had to be changed, and the buttons still
work.

**Open it:** `http://localhost:8080/attachments.json`

The whole example is one file,
[`examples/attachments.json`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/attachments.json).
It uses the stock `map.wasm`, so there is nothing to build.

---

## How it works

The top node is an empty space, with no model. Each of its two children names another
fabric instead of a model:

```json
{
   "sType": "physical",
   "wsName": "Right: the counter",
   "sAttachment": "counter.json",
   "dp3Position": [0.0, -0.8, 0.0],
   "dd3Bound": [0.3, 0.64, 1.0]
}
```

`dp3Position` places the whole of that fabric, 0.8 m to the right (+Y is left). The
address is relative to `attachments.json`. It could as well be an `https://` address on
someone else's server.

Three rules matter here:

- `sType` is `physical` because the top node of both attached fabrics is `physical`. The
  two must match.
- The node has no `Resource` and no `aChild`. It only marks the place.
- Only the fabric you opened sets the camera and the general light. The `Primary` blocks
  of the other two are ignored.

---

## Who owns what

Each attached fabric runs its own modules and keeps its own storage, because each has its
own `Container` name. Press **+1** a few times, then open `counter.json` by itself.

The three fabrics cannot reach into each other. To make them work together, connect them
to the same [server](../fabrics/real-time.md).

---

## Try it

- Turn the counter to face another way: give its node a `dq4Rotation` of
  `[0.0, 0.0, 0.7071, 0.7071]`, a quarter turn to the left. The stool turns; the panel
  still faces you, because panels do unless told otherwise.
- Attach `live.json` as a third child, 3 m further away. Its top node is `physical` too.
- Misspell one address. Its place stays empty, and the rest still works.

Do not attach `attachments.json` to itself. Nothing stops the loop.

---

[Example 05](05-live-data.md) | [Examples](index.md) | Next: [Example 07](07-web-api.md) | [Home](../Home.md)
