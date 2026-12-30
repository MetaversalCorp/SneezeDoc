---
title: Embedding Sneeze
tier: Guides
audience: [integrator]
sources:
  - include/Sneeze.h
  - include/Context.h
  - include/Viewport.h
  - src/sneeze/Engine.cpp
  - src/context/Context.cpp
  - src/context/viewport/Viewport.cpp
verified: 0104cd5
nav:
  prev: guides/index.md
  next: guides/building.md
---

# Embedding Sneeze

This guide shows how to put Sneeze inside your own application. You supply a window, input, and a folder; the engine loads a world, runs it, and draws it. [Architecture Overview](../architecture/overview.md) explains the parts named here. For a complete host to read, see [Rubidium](https://github.com/MetaversalCorp/Rubidium).

---

## 1. Implement three interfaces

All three are in `include/Sneeze.h`, which includes everything else a host needs.

**`IENGINE`** gives the engine its data folder and the name of its renderer, and receives its log.

```cpp
#include <Sneeze.h>

class ENGINE_HOST : public SNEEZE::IENGINE
{
public:
   std::string const& sAppDataPath () const& override { return m_sAppDataPath; }
   std::string const& sRenderer    () const& override { return m_sRenderer; }

   void Log (eLOGLEVEL Level, const std::string& sModule, const std::string& sMessage) override
   {
      std::printf ("[%s] %s\n", sModule.c_str (), sMessage.c_str ());
   }

private:
   std::string m_sAppDataPath = "C:/Users/me/AppData/Local/MyApp";
   std::string m_sRenderer    = "halogen";
};
```

The engine keeps its files in `Sneeze/Cache` inside that folder. Don't let two running copies share it.

**`ICONTEXT`** receives events about one session. Every method is optional, so this can be empty.

```cpp
class CONTEXT_HOST : public SNEEZE::ICONTEXT
{
public:
   void OnConsoleEntryCreated (std::shared_ptr<const SNEEZE::ENTRY> pEntry) override
   {
      std::printf ("%s\n", pEntry->Message ().c_str ());
   }
};
```

**`IVIEWPORT`** describes the window.

```cpp
class VIEWPORT_HOST : public SNEEZE::IVIEWPORT
{
public:
   VIEWPORT_HOST (void* pWindow, int nWidth, int nHeight) :
      m_pWindow (pWindow),
      m_nWidth  (nWidth),
      m_nHeight (nHeight)
   {
   }

   void* FrameWindow () override { return m_pWindow; }

   bool FrameSize (int& nWidth, int& nHeight) override
   {
      nWidth  = m_nWidth;
      nHeight = m_nHeight;

      return true;
   }

   void OnFrameReady (const uint32_t* pFB, int nFbW, int nFbH) override
   {
   }

private:
   void* m_pWindow;
   int   m_nWidth;
   int   m_nHeight;
};
```

`FrameWindow` returns the native handle, such as an `HWND` on Windows. Halogen draws straight into it, so `OnFrameReady` isn't called. It is for renderers that can't.

The engine calls all three interfaces from its own threads. Keep the methods quick, and use a lock for anything they share with your code.

---

## 2. Start the engine and load fonts

```cpp
ENGINE_HOST     EngineHost;
SNEEZE::ENGINE* pEngine = new SNEEZE::ENGINE (&EngineHost);

if (pEngine->Initialize ())
{
   SNEEZE::ENGINE::UI_GUARD guard;

   Rml::LoadFontFace ("fonts/Inter-Regular.ttf");
}
```

Create one engine for the whole program. If `Initialize` returns `false`, the log says why.

The engine has no fonts. Without at least one, panels have no text. `Rml::LoadFontFace` comes from RmlUi, in `<RmlUi/Core.h>`. Hold a `UI_GUARD` around every use of RmlUi.

---

## 3. Open a world

```cpp
CONTEXT_HOST     ContextHost;
SNEEZE::CONTEXT* pContext = pEngine->Context_Open (&ContextHost, "https://cdn.rp1.com/sneeze/examples/stool.json");
```

This returns at once and loads in the background. Two more arguments are optional:

- The session type. `SNEEZE::CONTEXT::kSESSION_TRANSITORY` keeps nothing after the engine shuts down.
- `bReset`. If `true`, everything is downloaded again rather than taken from the cache.

---

## 4. Draw it

```cpp
VIEWPORT_HOST     ViewportHost (pWindow, nWidth, nHeight);
SNEEZE::VIEWPORT* pViewport = pContext->Viewport ();

pViewport->Resize   (nWidth, nHeight);
pViewport->Activate (&ViewportHost);
```

The engine now draws on its own thread, and there is no draw call to make. When the window changes size, call `Resize`. When a tab is hidden, call `Deactivate`, and `Activate` again when it returns. The world keeps running in between, and the camera stays where it was.

---

## 5. Pass on input

Do this in your event loop, about once a frame:

```cpp
pViewport->Input_Mouse  (nX, nY, nDX, nDY, dScrollY, bMouseLeft, bMouseRight);
pViewport->Input_Key    (bKeyPlus, bKeyMinus, bKeyA, bKeyS, bKeyD, bKeyW, bKeyQ, bKeyE, bKeyLeft, bKeyRight, bKeyUp, bKeyDown, bKeyShift);
pViewport->DisplayScale (fDisplayScale);
```

`nX` and `nY` are the pointer's position in the view, in pixels. `nDX` and `nDY` are how far it moved since the last call. Keys are `true` while held. `DisplayScale` is the display's scale factor, such as 1.5 for 150%.

Panels need one more thing. When the pointer moves, or the left button goes down or up, send a ray:

```cpp
ECLIPS3::DPOINT3  dp3Origin;
ECLIPS3::DVECTOR3 dv3Direction;

if (pViewport->Ray_From_Pointer (nX, nY, dp3Origin, dv3Direction))
   pViewport->Input_Ray (dp3Origin, dv3Direction, SNEEZE::VIEWPORT::kRAY_DOWN);
```

Use `kRAY_MOVE`, `kRAY_DOWN`, or `kRAY_UP` to say which it was. Without this, the camera works but nothing in the world can be clicked.

---

## 6. Go somewhere else

A context shows one address. To change it, or to reload, close the context and open another:

```cpp
pViewport->Deactivate ();
pEngine->Context_Close (pContext);

pContext = pEngine->Context_Open (&ContextHost, sUrl);
```

Then activate the new context's viewport, as in step 4. Any pointer you had into the old context is no longer valid.

---

## 7. Shut down

```cpp
pViewport->Deactivate ();
pEngine->Context_Close (pContext);

delete pEngine;
```

`Deactivate` waits until the engine has stopped drawing, so the window must still exist. Keep all three host objects until the engine is deleted.

---

## What to ship

- `anari_library_halogen`, beside your program. The engine loads it by the name `sRenderer` returns.
- Wasmtime's shared library, if your platform's build uses one.
- Your fonts.
- A camera permission declaration, if the operating system needs one, for panels that show the camera.

---

## Optional

| To | Use |
|---|---|
| Tell users apart | `ENGINE::Login`, before opening a context. See [Persona](../systems/persona.md) |
| Set default light, zoom, and so on | `ENGINE::Initialize (Config)` or `SetConfig` |
| Adjust them for one tab | [Presentation settings](../systems/viewport.md#presentation-settings) |
| Change how fast the keys move | `VIEWPORT::Input_MoveScale` |
| Clear the cache | `CONTEXT::Reset` |
| Build an inspector | The `ICONTEXT` events, and `CONTEXT::Scene` for the tree |

---

## See also

- [Building Sneeze](building.md): compiling and linking it.
- [Lifecycle](../architecture/lifecycle.md): what happens at each step.
- [C++ API](../api/index.md): where everything is declared.

---

[Home](../Home.md) · Prev: [Guides](index.md) · Next: [Building Sneeze](building.md)
