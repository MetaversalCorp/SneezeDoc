---
title: Coding Conventions
tier: Architecture
audience: [contributor]
sources:
  - src/sneeze/Engine.h
  - src/sneeze/Types.h
  - src/sneeze/Thread.cpp
verified: 0104cd5
nav:
  prev: architecture/trust-and-isolation.md
  next: systems/engine.md
---

# Coding Conventions

These are the rules Sneeze's own C++ follows. Read them before changing the engine, or to make sense of its names. They don't apply to fabrics: write modules in whatever style you like. The code will look unusual if you are used to mainstream C++, but it is consistent, so when in doubt, match what is around you.

---

## Design

- **Shutdown mirrors startup**, exactly, at every level.
- **Add before starting, remove after stopping.** See [Lifecycle](lifecycle.md#two-rules).
- **One owner.** An object keeps a pointer to its owner and reaches everything else through it. It doesn't keep copies of pointers it could look up.
- **Hard boundaries.** The engine knows nothing of windows, and the renderer's types stay in the renderer.
- **Everything is in `namespace SNEEZE`.**
- **Separate reading from writing** in data structures, even where only one thread uses them today.
- **Use the engine's math types**, never a library's. They come from Eclips3.

---

## Threads

Two rules that well-meant cleanups tend to break:

- **`THREAD::Wait` doesn't check for shutdown.** The condition passed to it does. Don't add a check inside `Wait` or around it.
- **Every class derived from `THREAD` calls `Join ()` first in its destructor.** The base destructor is too late, because the derived members are already gone.

---

## Layout

- Indent 3 spaces, never tabs.
- Braces go on their own line, and so does `else`.
- Put a space before `(`: `if (`, `Node_Add (`.
- Put two spaces around `&&` and `||`: `if (a  &&  b)`.
- Line up related declarations.
- End initializer lists with a comma.
- Keep a call or declaration on one line, however long.
- Headers declare; `.cpp` files implement.
- Return once, on the last line of the function.
- Comment on why, not what.
- Start every `.h` and `.cpp` with the Apache 2.0 header.

Assignments inside conditions need their own parentheses, because `=` binds more loosely than `&&`:

```cpp
if ((m_pNetwork = new NETWORK (m_pEngine))  &&  m_pNetwork->Initialize (sPath))
```

---

## Names

- **Types and constants** are in capitals: `FABRIC`, `MAP_OBJECT`.
- **Functions** start with a capital and put the object before the action: `Node_Add ()`, `Queue_Post_Fetch ()`.
- **Getters and setters** share a name, without Get or Set: `Zoom ()` and `Zoom (fZoom)`. Yes-or-no getters start with `Is`.
- **Parameters** match the member they set: `nAgentIz` sets `m_nAgentIz`.
- **Collections** are singular: `m_apNode`, not `m_apNodes`.
- **Names say what a thing is for.** The prefix already says what type it is.

### Prefixes

Members add `m_` in front.

| Prefix | Type | Prefix | Type |
|---|---|---|---|
| `p` | Pointer or object | `s` | String |
| `n` | Integer | `d` | Double |
| `f` | Float | `b` | Boolean |
| `a` | Array | `fn` | Function |
| `ump` | Unordered map | `map` | Ordered map |
| `mx` | Mutex | `cv` | Condition variable |
| `th` | Thread | `pth` | Pointer to a thread |
| `w`, `dw`, `qw` | 16-, 32-, and 64-bit words | `tw` | 48-bit index, held in 64 bits |

They combine: `apNode` is an array of pointers.

The Eclips3 math types have prefixes too:

| Prefix | Type | Prefix | Type |
|---|---|---|---|
| `dp3` | `DPOINT3` | `dv3` | `DVECTOR3` |
| `dq4` | `DQUAT4` | `dm33` | `DMATRIX33` |

### Time

Time has several scales, and mixing them up is an easy mistake, so each has a prefix:

| Prefix | Scale | Unit | Counted from |
|---|---|---|---|
| `ut` | Unix Time | 1 ms | 1970, UTC |
| `wt` | Windows Ticks | 1/64 s | 1601, UTC |
| `nt` | NT Time | 100 ns | 1601, UTC |
| `tt` | Terrestrial Ticks | 1/64 s | J2000.0, in Terrestrial Time |
| `mt` | Metaversal Time | 1/100 metaversal second | J2000.0 |

A difference between two times adds `x`: `ttx` in 32 bits, and `dttx` in 64. The scene's clock and orbits use `tt`.

---

## See also

- [Contributing](../guides/contributing.md): where things go, and how to add to them.
- [Threading](threading.md): the reasons behind the thread rules.

---

[Home](../Home.md) · Prev: [Trust & Isolation](trust-and-isolation.md) · Next: [Engine](../systems/engine.md)
