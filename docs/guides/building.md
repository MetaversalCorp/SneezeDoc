---
title: Building Sneeze
tier: Guides
audience: [integrator, contributor]
sources:
  - README.md
  - deps/dependencies.json
  - scripts/build-windows.ps1
  - scripts/build-linux.sh
  - scripts/build-macos.sh
  - tests/TestRunner.cpp
verified: 5c6bf69
nav:
  prev: guides/embedding-sneeze.md
  next: guides/contributing.md
---

# Building Sneeze

This page explains how the build is arranged and gives the commands you will use most. The repository's [`README.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/README.md) has the full instructions, including how to install each tool. You only need this to work on the engine or embed it. To build a world, start at the [Fabrics quickstart](../fabrics/quickstart.md) instead.

---

## Two builds

- **`deps/`** builds the outside libraries. It takes an hour or two the first time, and then rarely.
- **`src/`** builds Sneeze. After a small change, it takes seconds.

They are separate CMake projects. A script for each platform runs one or both.

---

## Before you start

You need Git, CMake 3.20 or later (3.24 for `-Fresh`), a C++ compiler, Rust, Python 3, Go, and NASM. On Windows the compiler is Visual Studio 2022. Python is used by every build, not just the first.

---

## The first time

**Windows**, in *Developer PowerShell for VS 2022*:

```powershell
.\scripts\build-windows.ps1 -All
```

**Linux** and **macOS**:

```bash
./scripts/build-linux.sh --all
./scripts/build-macos.sh --all
```

This makes a Release build. For Debug as well, run it again with `-Config Debug` (`--config Debug`). Do Release first: Debug uses a tool that the Release build makes.

---

## After that

Windows flags are shown. On Linux and macOS, use the lowercase form with two dashes, such as `--sync`.

| To | Use |
|---|---|
| Build Sneeze | No flags |
| Build Debug | `-Config Debug` |
| Reconfigure and build, after changing CMake files | `-Fresh` |
| Check whether the libraries are up to date | `-Verify` |
| Bring them up to date | `-Sync` |
| Rebuild one library | `-Only <name> -Rebuild` |
| List the libraries | `-List` |

On Windows you can also open `builds\windows-x64\build\Sneeze.sln` in Visual Studio.

There is an Android script too, `scripts/build-android.ps1`.

---

## Keeping the libraries up to date

`deps/dependencies.json` lists every library and the version Sneeze needs. After pulling new Sneeze code:

1. Run `-Verify`. It only reports.
2. If anything isn't `OK`, run `-Sync`. It moves the libraries to the right versions and rebuilds what is affected, in both Release and Debug. If it is interrupted, run it again and it carries on.
3. Build as usual.

Nothing but `-Sync` moves a library that you have already downloaded. If one is on the wrong version, building the libraries stops and tells you.

---

## What you get

```text
builds/<platform>/install/<config>/
    lib/    Sneeze.lib, or libSneeze.a
    bin/    SneezeTest, SignMsf, GenCerts, and other tools
```

---

## Running the tests

```powershell
builds\windows-x64\install\release\bin\SneezeTest.exe             # everything
builds\windows-x64\install\release\bin\SneezeTest.exe --network   # one suite
```

The suites are `--wasm`, `--chrono`, `--spv`, `--xr`, `--net`, `--ui`, `--capture`, `--compute`, `--vox`, `--jws`, `--network`, `--storage`, `--console`, `--gltf`, `--tileset`, `--url`, and `--camera`. `--help` lists the ones in your build.

Some depend on the machine: `--net` needs the internet. Without a headset, `--xr` reports that there is no active runtime, and without a suitable GPU, `--compute` uses the CPU. Neither of those is a failure.

---

## Using it in your application

Add Sneeze's `src/` folder with CMake's `add_subdirectory` and link the `Sneeze` target, which brings its libraries with it. See [Embedding Sneeze](embedding-sneeze.md).

---

## See also

- [README: Troubleshooting](https://github.com/MetaversalCorp/Sneeze/blob/main/README.md#troubleshooting).
- [Contributing](contributing.md).

---

[Home](../Home.md) · Prev: [Embedding Sneeze](embedding-sneeze.md) · Next: [Contributing](contributing.md)
