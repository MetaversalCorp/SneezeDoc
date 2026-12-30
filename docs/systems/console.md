---
title: Console System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Console.h
  - src/sneeze/console/Console.h
  - src/sneeze/console/Console.cpp
  - src/sneeze/console/Stream.cpp
  - src/sneeze/console/Block.cpp
  - src/sneeze/console/Entry.cpp
verified: 0104cd5
nav:
  prev: systems/storage.md
  next: systems/viewport.md
---

# Console System

The console collects what fabrics log, the way a browser's developer console does. It keeps recent entries in memory for an inspector and writes every source's entries to disk. This page covers how it is organized. To log from a module, see [Modules](../fabrics/modules.md).

---

## Why it exists

Many sources log at the same time. A developer wants to see one source alone, or all of them in order, and to look back at what happened earlier, without a chatty fabric filling memory.

---

## The pieces

- **`CONSOLE`**, one per engine, keeps the most recent entries from every source, in order: 16,384 by default.
- **`STREAM`**, one per [container](container.md), has the logging calls and writes that container's entries to disk.
- **`ENTRY`** is one line: level, message, time, source, and group depth. It never changes once created, so it can be shared without copying.
- **`BLOCK`** (private) is one file on disk.

The levels are Debug, Log, Info, Warn, and Error. Streams also have `Assert`, `Group`, `Count`, and `Time`, which work as they do on the web.

A container's stream is the only one its modules can reach, so one source can't write into another's log.

---

## What happens when something is logged

1. If the current file is full, the stream starts a new one.
2. The console creates the entry, adds it to the list in memory, drops the oldest if the list is full, and tells the host.
3. The stream adds the entry to its file as one line of JSON.

All of this happens on the thread that logged.

---

## On disk

```text
<temporary folder>/<persona>/<fingerprint>/<container>/Console/
    console.meta
    0000.log
    0001.log
```

Each stream keeps four files of 4,096 entries and deletes the oldest when it starts a fifth. They are in the context's temporary folder, so they are deleted when the context closes. A host that wants to keep a log must save it itself.

---

## Reading it

An inspector can list the entries in memory with `Entry_Enum` and the open streams with `Stream_Enum`. It hears about new and dropped entries through `OnConsoleEntryCreated` and `OnConsoleEntryDeleted`. The console is shared by every tab, so to show one, compare `pEntry->Container ()->Context ()`.

`Clear ()` empties the list in memory and leaves the files.

---

## Threading

The console, each stream, and each file have their own recursive locks, so any thread can log.

---

## Current limitations

- **Writing is done on the calling thread**, so heavy logging slows the code that does it.
- **Changing the file size or count affects only streams opened afterward.**
- **Messages from the engine itself aren't here.** They go to the host through `IENGINE::Log`, unless they concern a particular container.

---

## See also

- [Testing and debugging](../fabrics/testing.md): reading the Console in Rubidium.
- [Storage](storage.md): for data rather than log lines.
- [C++ API](../api/index.md#consoleh).

---

[Systems index](index.md) · Prev: [Storage](storage.md) · Next: [Viewport](viewport.md)
