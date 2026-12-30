---
title: Panels
tier: Fabrics
audience: [author]
sources:
  - src/deps/ui/Ui_Panel.cpp
  - src/deps/ui/Ui_Render.cpp
  - src/sneeze/control/Compositor.cpp
  - src/context/scene/RmcObject.cpp
verified: 0104cd5
nav:
  prev: fabrics/modules.md
  next: fabrics/storage.md
---

# Panels

A panel is a page standing in the scene: a sign, a menu, a form, a chart. A module writes
the page and hears about clicks.

---

## RML is not HTML

Panel pages are written in **RML** and CSS, drawn by
[RmlUi](https://mikke89.github.io/RmlUiDoc/). It looks like HTML, but a page written as
HTML usually comes out as one run-on line, or empty. The differences that matter:

| In HTML | In a panel |
|---|---|
| `<div>` and `<h1>` start their own lines | **Everything is inline** until CSS says `display: block`. Set `display` on every element. |
| `<html>` | `<rml>` |
| `&nbsp;`, `&middot;`, and other names | Not understood. Type the character itself. |
| Any installed font | `font-family: Inter`. The page has no text without a font. |
| `border: 1px solid red` | `border-width` and `border-color`. There are no border styles. |
| `<script>` | None. Your module does the work. |
| Images from the web | Not loaded. Put pictures in the scene as models instead. |
| `box-sizing: border-box` in most frameworks | Not the default. Set it on anything with both a percentage size and padding. |

Colours may be `#RRGGBB`, `#RRGGBBAA`, or `rgba(22, 25, 30, 224)`, where the last number
is from 0 to 255.

A page to start from:

```html
<rml>
<head>
<style>
   body  { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
   #card { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 48dp; background-color: #16191EE6; border-radius: 32dp; }
   h1    { display: block; font-size: 56dp; margin-bottom: 24dp; }
   p     { display: block; font-size: 32dp; line-height: 44dp; }
</style>
</head>
<body>
   <div id="card">
      <h1>Hello, metaverse</h1>
      <p>This page is drawn on a panel standing in the scene.</p>
   </div>
</body>
</rml>
```

---

## Placing a panel

```rust
let mut pObject = SNEEZE_ABI_MAPOBJECT::Panel ();
pObject.Parent (pRoot.Class (), pRoot.ObjectIx ())
       .Position (0.0, 0.0, 1.2)
       .Bound (0.0, 1.6, 1.0);

let pPanel = pHost.Fabric ().Node_Open (&pObject);

pPanel.Panel_Set (&sRml);
```

- **`Bound` is `(thickness, width, height)` in metres.** This panel is 1.6 m wide and 1 m
  tall. With no width or height it is not drawn.
- It stands on the **middle of its bottom edge**.
- It turns to face the viewer. To fix it in place, write the panel as a node in the fabric
  with `"sBillboard": "off"`; its front then faces its own **+X**.

A panel node can be written in the fabric file, but its page cannot. A module has to
supply it with `Panel_Set`. Without one, the panel shows a built-in sample page.

### Page size

The page is **512 pixels tall**, whatever the panel's size in metres, and as wide as its
shape asks: a 1.6 m by 1 m panel has a page 819 by 512. Text that is 32 pixels tall is
therefore 1/16 of the panel's height. To choose the size yourself, write `nWidth` and
`nHeight` on the node in the fabric.

**Anything past the bottom is cut off, with no message.** Add up the page before you build it:
a line of text takes about 1.2 times its font size, plus margins, plus the padding at the top
and bottom. The total has to be 512 or less.

Write sizes in `dp`, not `px`. They are the same until you set `bDensity`, which draws the
page more sharply and scales `dp` with it.

---

## Clicks

Give an element an `id`, and implement `Pointer`:

```html
<div id="more" class="btn">+1</div>
```

```rust
fn Pointer (pHost: &HOST, sId: &str)
{
   if sId == "more"
   {
      // change your state, then draw the page again with Panel_Set
   }
}
```

`sId` is the `id` of the element clicked, or of the nearest one around it that has one. It
does not say which panel, so use different names on different panels.

`:hover` rules work, and are the best way to show that something can be clicked.

---

## Changing a page

A page has no parts you can reach into. To change it, build the whole document again and
call `Panel_Set`. The browser then draws it all again, so do it when something changes,
not on every tick of a timer or every message from a server.

**Text from a user or a server must be escaped** before it goes into a page. Replace `&`
with `&amp;`, `<` with `&lt;`, and `>` with `&gt;`.

---

## See also

- [Example 04](../examples/04-counter.md) -- a panel with buttons, complete.
- [Node keys for panels](../spec/msf-node-tree.md#57-panels)
- [RmlUi's documentation](https://mikke89.github.io/RmlUiDoc/) -- the full list of elements and properties.

---

[Building Fabrics](index.md) | [Home](../Home.md)
