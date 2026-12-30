---
title: UI System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/deps/ui/Ui_Context.h
  - src/deps/ui/Ui_Context.cpp
  - src/deps/ui/Ui_Panel.h
  - src/deps/ui/Ui_Panel.cpp
  - src/deps/ui/Ui_Render.h
  - src/deps/ui/Ui_Render.cpp
  - src/deps/camera/Capture.h
  - include/Sneeze.h
verified: 0104cd5
nav:
  prev: systems/xr.md
  next: systems/persona.md
---

# UI System

The UI system draws panels: flat surfaces in the world with text, buttons, and pictures, written in a form of HTML and CSS. This page covers how a panel becomes pixels, how clicks reach it, and how the host shares the same library. To write a panel, see [Panels](../fabrics/panels.md).

---

## Why it exists

People need signs, menus, and controls inside a world, and HTML and CSS are the best-known way to describe them. The engine uses **RmlUi**, a small library that understands a subset of both. It is not a web browser: there is no JavaScript, and only part of CSS is supported.

---

## The pieces

- **`UI_CONTEXT`**, one per engine, starts and stops RmlUi.
- **`UI_PANEL`** is one panel: its document, its layout, and its pixels.
- **`UI_RENDER`** draws RmlUi's shapes into an image in memory, using the CPU. All panels share one.

---

## From markup to the screen

1. A node's `Panel` data gives the markup and size.
2. When the panel is near enough to matter, the compositor asks for it.
3. A [RESOURCE thread](control.md) lays it out and draws it into an image.
4. The [viewport](viewport.md) puts the image on a rectangle in the scene.

A panel is drawn again only when something about it changes. Because this happens in the background, a slow panel doesn't slow the frame.

---

## Clicks

The host passes the mouse to the viewport as a ray. The viewport finds the nearest panel it hits, works out the position on its surface, and hands that to RmlUi. If an element with an `id` was clicked, the fabric's module is told which one. Hover styles work the same way.

---

## Live camera pictures

An image whose source is `camera://0` shows the user's camera. The first panel to use it opens the camera, and the last to stop closes it. The code behind it, `CAPTURE`, uses the system's own camera support on Windows, macOS, Linux, and Android.

The operating system may ask the user for permission. The host application must declare that it uses the camera, or the request will fail.

---

## Sharing RmlUi with the host

RmlUi keeps some of its state for the whole program, and a host may want to use it for its own windows. The rules:

- **The engine starts and stops RmlUi.** The host must not.
- **The host loads the fonts**, with `Rml::LoadFontFace`, after `ENGINE::Initialize`. The engine has none, so without this, panels have no text.
- **The host brings its own render interface** for its own windows, and destroys its RmlUi contexts before the engine.
- **The host holds a `UI_GUARD` whenever it calls RmlUi:**

```cpp
{
   SNEEZE::ENGINE::UI_GUARD guard;

   pRmlContext->Update ();
   pRmlContext->Render ();
}
```

---

## Threading

RmlUi is not safe to use from several threads. One lock in the engine, the one `UI_GUARD` takes, covers every use of it.

---

## Current limitations

- **No filters, shadows, or shaders.** The renderer draws color, borders, images, and text.
- **No typing.** Panels receive the pointer but not the keyboard.

---

## See also

- [Panels](../fabrics/panels.md): the author's guide, with a working example.
- [`Panel.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/deps/ui/Panel.md): the engine's own notes.
- [Embedding Sneeze](../guides/embedding-sneeze.md): the host's side.

---

[Systems index](index.md) · Prev: [XR](xr.md) · Next: [Persona](persona.md)
