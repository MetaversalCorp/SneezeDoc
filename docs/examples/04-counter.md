---
title: "Example 04 - A Panel with Buttons"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/03-signing.md
  next: examples/05-live-data.md
---

# Example 04 - A Panel with Buttons

The first examples with modules of their own. The first shows a page in the scene. The
second adds buttons, and remembers a number between visits.

**Open them:** `http://localhost:8080/panel.json` and
`http://localhost:8080/counter.json`

---

## Part 1: a page in the scene

`panel.json` has no scene. Its `Data` holds one string, `sPanel`: a page written in RML
and CSS. Its module, `panel.wasm`, makes a panel 1.6 m wide and 1 m tall and gives it that
page.

The source is
[`examples/wasm/panel/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/panel/src/lib.rs).
Because the page is in the fabric, you can change it without building anything. Try
editing the text inside `<h1>` in `panel.json`, and reload.

RML looks like HTML but is stricter. Read [RML is not HTML](../fabrics/panels.md#rml-is-not-html)
before you write a page of your own.

---

## Part 2: a counter

`counter.json` shows the stool with a panel above it: a number, and buttons for -1, Reset,
and +1. The whole of it is built by the module, so the fabric has no `Data`.

The source is
[`examples/wasm/counter/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/counter/src/lib.rs).
These are the parts that matter.

### Building the nodes

`Open` runs when the fabric opens. The stool is the root, and the panel is its child:

```rust
let pStool = pFabric.Node_Root (&pStoolObject);

let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
pPanelObject.Parent (pStool.Class (), pStool.ObjectIx ())
            .Name ("Counter")
            .Position (0.0, 0.0, 0.55)
            .Bound (0.0, 0.64, 0.36);

let pPanel = pFabric.Node_Open (&pPanelObject);
```

A panel's `Bound` is thickness, width, and height. It stands on its position, so this one
starts 0.55 m up, a little above the seat.

### Hearing a click

Each button in the page has an `id`. A click calls `Pointer` with it:

```rust
let nCount = match sId
{
   "less"  => pState.nCount - 1,
   "more"  => pState.nCount + 1,
   "reset" => 0,
   _       => pState.nCount,
};
```

### Showing the result

A page cannot be changed in part. `Document (nCount)` builds the whole page with the new
number in it, and `Panel_Set` replaces the old one:

```rust
pState.pPanel.Panel_Set (&Document (nCount));
```

### Remembering it

```rust
pHost.Storage ().Set (SCOPE, COUNT_PATH, &nCount.to_string ());
```

`Open` reads the number back, so it is still there after the browser restarts. It belongs
to this visitor on this computer. Editing `counter.json` resets it, because an unsigned
fabric gets a new identity when its file changes; see
[Data and Storage](../fabrics/storage.md).

### Keeping state

One running module may serve several fabrics, so the state is in a map keyed by
`pHost.Index ()`, and `Close` removes it. Use this pattern in every module.

---

## Try it

Change the module, then build it from `examples` and press **Ctrl+F5** in Rubidium:

```bash
node build.js counter
```

- Add a button that adds 10. It needs a new `id`, and a new line in the `match`.
- Make the bucket appear on the stool when the count reaches 5.

---

[Example 03](03-signing.md) | [Examples](index.md) | Next: [Example 05](05-live-data.md) | [Home](../Home.md)
