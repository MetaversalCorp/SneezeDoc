---
title: Storage System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Storage.h
  - src/sneeze/storage/Storage.h
  - src/sneeze/storage/Storage.cpp
  - src/sneeze/storage/Silo.cpp
  - src/sneeze/storage/Unit.cpp
verified: 0104cd5
nav:
  prev: systems/network.md
  next: systems/console.md
---

# Storage System

Storage is where a fabric keeps what it wants to remember. It is the engine's version of a web page's `localStorage` and `sessionStorage`, except that it holds JSON documents rather than strings. This page covers how the documents are organized, shared, and protected from a crash. To use storage from a module, see [Storage](../fabrics/storage.md) in the Fabrics section.

---

## Why it exists

A fabric's code runs in a sandbox with no file access, but it still needs to save a score or a preference. What it saves must be visible only to the same signer, must survive a power cut, and should be easy to change one value at a time.

---

## Four documents

Each [container](container.md) gets four JSON documents:

| Scope | Lasts | Shared with |
|---|---|---|
| `kSILO_SCOPE_PERMANENT_ORG` | Until deleted | Every container from the same signer |
| `kSILO_SCOPE_PERMANENT_CONTAINER` | Until deleted | This container only |
| `kSILO_SCOPE_TEMPORARY_ORG` | Until the context closes | Every container from the same signer |
| `kSILO_SCOPE_TEMPORARY_CONTAINER` | Until the context closes | This container only |

In a [transitory session](context.md#persistent-and-transitory-sessions), permanent storage is also deleted, when the engine shuts down.

---

## Three classes

- **`STORAGE`**, one per engine, opens silos and keeps the table of open documents.
- **`SILO`**, one per container, is what callers use. It holds the four documents.
- **`UNIT`** (private) is one document. An organization's document is a single `UNIT` shared by every silo that uses it, including silos in other tabs.

Opening a silo does not load anything. `Attach ()` loads the documents, and `Detach ()` saves and unloads them. A container attaches its silo when it opens, so this only matters to an inspector that opens one itself: before `Attach`, everything looks empty.

---

## Paths

```cpp
SNEEZE::SILO* pSilo = pContainer->Silo ();

pSilo->Set (SNEEZE::kSILO_SCOPE_PERMANENT_CONTAINER, "player.scores[0]", 5000);

nlohmann::json jScore = pSilo->Get (SNEEZE::kSILO_SCOPE_PERMANENT_CONTAINER, "player.scores[0]");
```

A path is made of keys separated by dots, with array positions in brackets. `Set` creates whatever is missing along the way. `Get` returns null for a path that isn't there. An empty path means the whole document.

---

## Surviving a crash

Rewriting a whole document for each change would be slow. Instead, each change adds one line to a log beside the document:

```text
<folder>/Storage/container.json    the document
                 container.log     changes since it was last saved
                 container.meta    owner, size, and dates
```

Organization documents are named `organization.*`, one folder up. When a document is loaded, any log is replayed on top of it. When it is saved, the new file is written under a temporary name and renamed into place, and the log is deleted. After a crash, the log is still there and nothing recorded in it is lost.

---

## Telling the host

The host hears when a silo or document is opened or closed, and `OnStorageUnitChanged` when a value changes. If several tabs share a document, each one is told.

These notices go to the host, not to modules. A module isn't told when another fabric changes a shared document; it has to read it again.

---

## Threading

The table of silos, the table of documents, each silo, and each document have their own locks. `OnStorageUnitChanged` is called while the document is locked, so a host shouldn't call back into storage from it.

---

## Current limitations

- **The log grows until the document is saved**, which happens when the last user detaches. A fabric that writes constantly for hours builds up a long log.
- **There is no size limit** on what a fabric can store.

---

## See also

- [Storage for fabric authors](../fabrics/storage.md).
- [`Storage.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/sneeze/storage/Storage.md): the engine's own notes.
- [C++ API](../api/index.md#storageh).

---

[Systems index](index.md) · Prev: [Network](network.md) · Next: [Console](console.md)
