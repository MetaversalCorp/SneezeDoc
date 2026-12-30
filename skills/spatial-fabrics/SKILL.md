---
name: spatial-fabrics
description: >-
  Build, change, and debug spatial fabrics: the 3D scenes that the Sneeze engine and the
  Rubidium browser open (.json or .msf files, with WebAssembly modules written in Rust using
  SneezeSDK). Use when the user mentions a fabric, Rubidium, Sneeze, SneezeSDK, an MSF file,
  the open metaverse, or omb.wiki, or asks for a 3D scene, panel, live data, or shared space
  that will open in a metaverse browser.
---

# Spatial Fabrics

You were probably not trained on this format, and older examples you may have seen are
retired. Work from the files here, not from memory.

## Start

1. **Read `reference/ai-guide.md` in full** before you write anything. It has the rules, the
   file format, a complete module, and every call you are likely to need.
2. Choose the smallest thing that does the job: a fabric with the stock `map.wasm` for a
   fixed scene, a module only for behaviour, and a server only for data that visitors share.
3. Start from `template/`. Copy what you need into the user's project; do not edit it here.

| File in `template/` | Use |
|---|---|
| `scene.json` | A fixed scene. Needs `wasm/map.wasm` and nothing built. |
| `module.json` | A fabric whose module builds the scene. |
| `wasm/garden/` | That module: nodes, a panel, clicks, storage, and a WebSocket. |
| `wasm/map.wasm` | The stock module. Do not rebuild it. |
| `assets/` | Two models to test with. |

## Work

Repeat until it is right:

1. Edit the fabric or the module.
2. After every edit to a fabric, run `node scripts/validate-fabric.js <fabric.json>`, giving
   the script's full path. Fix every error, and fix or explain every warning. **The browser
   does not report these mistakes**, so nobody else will.
3. After every edit to a module, build it and copy the `.wasm` to where the fabric's `sUrl`
   points:
   `cargo build --target wasm32-unknown-unknown --release --target-dir target`
4. Serve the project's folder: `node scripts/serve.js <folder>`. It prints the address.
5. Ask the user to open that address in Rubidium, or to press **Ctrl+F5** if it is already
   open, and to tell you what they see.

**You cannot see the result.** Never say that a fabric works because it validates or builds.
Say what you checked, and what the user has to look at.

## When something is wrong

Ask for the text in the Inspector's **Console** tab (**F12**) before you change anything.
Then read `reference/testing.md`, which lists symptoms and their causes.

## Read when you need it

| File | For |
|---|---|
| `reference/fabric-file.md` | Every block and key of the file |
| `reference/node-tree.md` | Every node type and key, including planets and places |
| `reference/panels.md` | RML and its styles. It is not HTML. |
| `reference/real-time.md` | WebSocket, HTTP, and Socket.IO, and how to write the server |
| `reference/testing.md` | Testing, and what each symptom means |
| `reference/publishing.md` | Hashes, signing, and hosting |

Working examples, with their servers:
<https://github.com/MetaversalCorp/SneezeDoc/tree/main/examples>. Every SDK call:
<https://github.com/MetaversalCorp/SneezeSDK/tree/main/docs/api>.

## Never

- Never invent a key, an SDK call, or a model's address. If the reference does not have it,
  say so.
- Never put a password or an API key in a fabric or a module. Visitors can read both.
- Never use `sneeze` 0.2 from crates.io. Use the git tag shown in the guide.
