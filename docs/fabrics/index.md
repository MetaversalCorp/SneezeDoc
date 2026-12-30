---
title: Building Fabrics
tier: Fabrics
audience: [author]
sources: []
verified: 0104cd5
nav:
  next: fabrics/quickstart.md
---

# Building Fabrics

A **spatial fabric** is to a metaverse browser what a web page is to a web browser: a file
at a web address that the browser opens and turns into something you can see and use. This
section shows how to build one, from a single object to a live, shared space.

**Working with an AI model?** [Install the skill](#install-the-skill), or give it the [AI
Guide](ai-guide.md) first. AI models have not been trained on fabrics, and without one of
these they invent keys that look right and do nothing.

---

## How a fabric works

```mermaid
flowchart LR
   Fabric["Fabric file (.msf or JSON)"] -->|lists| Module["Wasm module"]
   Fabric -->|carries| Data["Data: scene, settings"]
   Module -->|reads| Data
   Module -->|creates nodes| Scene["Scene"]
   Module <-->|WebSocket, HTTP| Server["Your server"]
   Scene -->|loads| Models["Models (.glb)"]
```

Three things to know before you start:

1. **The fabric file describes; a module acts.** The browser runs the WebAssembly modules
   the fabric lists. Nothing appears until one of them creates a node.
2. **You may not need to write a module.** The stock `map.wasm` in the
   [examples](../examples/index.md) builds whatever scene you write in the file.
3. **A scene is a tree of nodes.** Each node is one object, placed relative to its parent.

---

## Which way should I build it?

| You want | Do this | Write code? |
|---|---|---|
| A fixed scene: objects, lights | Write the nodes in the fabric and use `map.wasm` | No |
| Something that moves, reacts, or remembers | Write a [module](modules.md) | Yes |
| Buttons, text, or a form in the scene | A module with a [panel](panels.md) | Yes |
| Data that changes, or visitors who see each other's actions | A module and [a server](real-time.md) | Both ends |
| A world too large for one file | A [map service](map-services.md) | A server |
| A space made of separately published parts | [Attachments](attachments.md) | No |

A fabric's nodes come from **one** source: your module, or a map service. Once a module
hands the fabric to a map service, or asks for nodes from `Data`, let that source own the
tree.

---

## The pages

1. [Quickstart](quickstart.md) -- a fabric on your screen, from a local server.
2. [Building a Scene](scene.md) -- placing models, sizes, lights, and the camera.
3. [Modules](modules.md) -- writing one in Rust with the SneezeSDK.
4. [Panels](panels.md) -- pages in the scene, and handling clicks.
5. [Data and Storage](storage.md) -- reading settings and remembering things.
6. [Real-Time Services](real-time.md) -- a fabric with a server behind it.
7. [Map Services](map-services.md) -- worlds too large for a file.
8. [Attachments](attachments.md) -- putting one fabric inside another.
9. [Publishing](publishing.md) -- signing, hosting, and updating.
10. [Testing and Debugging](testing.md) -- the validator, the Inspector, and what to check.
11. [AI Guide](ai-guide.md) -- everything above on one page, for AI models.

The exact formats are in [Specifications](../spec/index.md).

---

## Install the skill

A skill is a folder of instructions that an AI tool reads when a task calls for it. This one
holds the AI Guide, the exact formats, the validator, a small test server, and a starting
fabric and module. With it, your assistant works from the real format without being told.

```bash
git clone https://github.com/MetaversalCorp/SneezeDoc
```

Then copy the folder
[`skills/spatial-fabrics`](https://github.com/MetaversalCorp/SneezeDoc/tree/main/skills/spatial-fabrics)
to where your tool looks for skills:

| Tool | For all your projects | For one project |
|---|---|---|
| Cursor | `~/.cursor/skills/` | `.cursor/skills/` |
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |

For another tool, look up where it keeps skills, or tell it to read `SKILL.md` in that
folder. Then ask for what you want: "Build a fabric with three stools in a row and a panel
that counts visitors."

Copy the folder again when a new SDK comes out.

---

[Home](../Home.md)
