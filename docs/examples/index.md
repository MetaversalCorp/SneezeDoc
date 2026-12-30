---
title: Examples
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  next: examples/01-stool.md
---

# Spatial Fabric Examples

Complete, working fabrics to open, read, and change. Each adds one idea to the one before.
[Building Fabrics](../fabrics/index.md) explains the ideas; these show them at work.

| Example | Fabric | What it adds |
|---|---|---|
| [01 - A Single Stool](01-stool.md) | `stool.json` | The smallest fabric that shows something |
| [02 - A Bucket on the Stool](02-stool-and-bucket.md) | `stool-and-bucket.json` | Child nodes, positions, and lights |
| [03 - Publishing a Signed Fabric](03-signing.md) | `signed-stool-and-bucket.msf` | Pinning a module, and signing |
| [04 - A Panel with Buttons](04-counter.md) | `panel.json`, `counter.json` | A module of your own, panels, clicks, and storage |
| [05 - Live Data](05-live-data.md) | `live.json` | A server, and visitors who share what they see |
| [06 - Fabrics Inside a Fabric](06-attachments.md) | `attachments.json` | One fabric that contains two others |
| [07 - Using a Web API](07-web-api.md) | `weather.json` | Asking a web service for data |
| [08 - Visitors Who See Each Other](08-shared-space.md) | `shared.json` | The camera, and a cube for each visitor |
| [09 - A World from a Map Service](09-map-service.md) | `solar-system.json` | A world loaded from a server as you approach |

---

## Running them

You need [Node.js](https://nodejs.org) 18 or later.

```bash
git clone https://github.com/MetaversalCorp/SneezeDoc
cd SneezeDoc/examples/server
npm install
npm start
```

Then open `http://localhost:8080/stool.json` in Rubidium, or any of the other names above.
[Quickstart](../fabrics/quickstart.md) has the steps in full.

---

## What is in the folder

```text
examples/
   *.json, *.msf      the fabrics
   assets/            the models
   wasm/              the built modules, and a folder of Rust source for each
   server/            the local server, and the back ends of examples 05 and 08
   certs/             a test key and certificates, for example 03
   build.js           builds the modules
```

To rebuild the modules after changing one, install Rust as described in
[Modules](../fabrics/modules.md#set-up), then, from `examples`:

```bash
node build.js            # every module
node build.js counter    # one module
```

---

[Home](../Home.md)
