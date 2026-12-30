---
title: "Building SignMsf from source"
tier: Examples
audience: [author]
sources:
  - tools/SignMsf/main.cpp
  - scripts/build-windows.ps1
  - scripts/build-linux.sh
verified: 5c6bf69
nav:
  prev: examples/03-signing.md
---

# Building SignMsf from source

`SignMsf` is a small command-line program that signs and verifies fabrics without a
browser, for a build server or a machine with no display. Most people do not need it:
[Example 03](03-signing.md) does the same with Rubidium.

---

## Build it

You need a Sneeze checkout whose dependencies are already built; see [Building
Sneeze](../guides/building.md). Run these from its root.

Windows, in PowerShell:

```powershell
.\scripts\build-windows.ps1 -Fresh
cmake --build builds\windows-x64\build --target SignMsf --config Release
```

Linux:

```bash
./scripts/build-linux.sh --fresh
cmake --build builds/linux-x64/build --target SignMsf --config Release
```

On macOS, use `build-macos.sh` and its folder under `builds`. The first command only
prepares the build. The program is written to `builds/<platform>/install/release/bin/`.

---

## Use it

It takes the same options as Rubidium, but needs no `--sign`. From this repository's
`examples` folder:

```bash
SignMsf --payload signed-stool-and-bucket.json --key certs/provider-key.pem --cert certs/provider-cert.pem --chain certs/ca-cert.pem --out signed-stool-and-bucket.msf

SignMsf --verify signed-stool-and-bucket.msf --trust certs/ca-cert.pem
```

---

[Example 03](03-signing.md) | [Examples](index.md) | [Home](../Home.md)
