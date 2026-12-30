---
title: Contributing
tier: Guides
audience: [contributor]
sources:
  - include/Sneeze.h
  - src/CMakeLists.txt
  - tests/TestRunner.cpp
  - tools/DocDrift/docdrift.py
verified: 0104cd5
nav:
  prev: guides/building.md
  next: Home.md
---

# Contributing

This page is for people changing Sneeze or this documentation. It covers where things are, how to add a part to the engine, and how these pages are kept true to the code. Read [Coding Conventions](../architecture/conventions.md) first.

---

## Where things are

```text
Sneeze/
    include/            public headers
    src/
        sneeze/         the engine and its shared services
            control/    threads, pools, and timers
            network/    downloads, the cache, and sockets
            storage/    saved documents
            console/    logs
            resource/   shared models and textures
        context/        contexts and containers
            scene/      scenes, fabrics, nodes, and map services
            viewport/   the camera and renderer
            msf/        fabric files
        persona/        the user's local identity
        deps/           wrappers around outside libraries
    tests/              one file per suite, all built into SneezeTest
    tools/              SignMsf, GenCerts, DocDrift, and others
    deps/               builds the outside libraries
    scripts/            build scripts
```

The `.md` files beside the source are the engine's own notes. They go deeper than these pages, and some are out of date, so check them against the code.

Related repositories:

| Repository | Holds |
|---|---|
| SneezeSDK | The SDKs for writing modules, and their documentation |
| SneezeDoc | This documentation |

---

## Adding a part to the engine

1. **Decide who owns it.** If every tab shares it, the engine does, as with `NETWORK`. If each tab has its own, the context does, as with `SCENE`.
2. **Declare it** in `include/` if hosts need it, as a class with a single `Impl*` member. Otherwise keep the header beside the source.
3. **Implement it** under `src/sneeze/` or `src/context/`, with its state and its lock in `Impl`.
4. **Start it** at the right point in its owner's `Initialize`, and stop it at the mirror point in the destructor.
5. **Test it.** Add a file in `tests/`, and register it in `tests/TestRunner.cpp` and `tests/CMakeLists.txt`.
6. **Document it** here, with a page in [Systems](../systems/index.md).

To add an outside library, follow [the steps in the README](https://github.com/MetaversalCorp/Sneeze/blob/main/README.md#adding-a-new-dependency).

If modules should be able to use it, the SDK needs to change too. Method numbers are permanent: never reuse one.

---

## Keeping these pages true

**The code is the authority.** When a page and the code disagree, fix the page. Read the code before writing about it; don't paraphrase another document.

Each page about the engine says what it was written from:

```yaml
sources:
  - include/Scene.h
  - src/context/scene/Scene.cpp
verified: 0104cd5
```

`sources` are files in the Sneeze repository, and `verified` is the Sneeze commit the page was last checked against. **DocDrift** uses them to list the pages whose sources have changed since. Run it from the Sneeze repository and point it at this one:

```powershell
python tools/DocDrift/docdrift.py --docs ..\SneezeDoc\docs
```

For each page it lists, compare the page with the code, correct it, and set `verified` to the current commit. Don't update `verified` without checking.

DocDrift can only watch files that are listed. When a page starts to describe another file, add it.

---

## Writing a page

[STYLE.md](../STYLE.md) has the rules. The most important:

- Write for someone who hasn't seen the engine, in plain words.
- Say what works today. Put what doesn't under "Current limitations."
- Test every example before publishing it.
- Say it once, and link to it from elsewhere.

Many readers are AI assistants working for someone. They copy examples exactly and can't ask what you meant, so an example that is wrong does more harm than one that is missing.

---

## See also

- [Building Sneeze](building.md).
- [Coding Conventions](../architecture/conventions.md).

---

[Home](../Home.md) · Prev: [Building Sneeze](building.md)
