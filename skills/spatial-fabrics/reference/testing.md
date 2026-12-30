# Testing and Debugging

The browser forgives mistakes in a fabric without a word: a misspelled key is skipped and
the rest loads. So check the file first, then look in the browser.

---

## The validator

`scripts/validate-fabric.js` in the [SneezeDoc
repository](https://github.com/MetaversalCorp/SneezeDoc) reads a fabric, signed or plain,
and reports what the browser would silently ignore. It needs Node.js and nothing else.

```bash
node scripts/validate-fabric.js my-fabric.json
```

```text
WARNING  Data.Scene: sType "spotlight" is treated as a physical object. Did you mean "spot-light"?
```

It ends with exit code 0 when there are no errors and 1 when there are, so it can run in a
build. It checks the file only. It does not fetch the models or run the modules.

---

## The work cycle

1. Serve the folder over HTTP. For a project of your own, `node
   skills/spatial-fabrics/scripts/serve.js <folder>` in the same repository does it, and
   needs nothing installed.
2. Edit, then run the validator.
3. Press **Ctrl+F5** in Rubidium. It reloads without the cache; **F5** alone may keep an
   old module or model.
4. Read the Console.

---

## The Inspector

**F12** opens it. [The Inspector](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/rubidium/inspector.md) describes each tab in full.

| Tab | Use it to see |
|---|---|
| Elements | The nodes that exist, with their positions and sizes |
| Console | Messages from the browser and from your modules |
| Network | Each download and connection, and whether it failed |
| Storage | What your modules have saved. Pick the fabric in the Origins list first |
| Compositor | The camera's position, the frame rate, and the time each step of a frame takes |

The Origins list at the left of most tabs names each fabric by its signer and its
`Container`, so it also shows who signed a fabric. The Sources, Performance, Memory, and
Security tabs are not built yet.

---

## Nothing appears

Go down the list. The first line that fails is the cause.

| Look for | If it is missing or wrong |
|---|---|
| The fabric in the Network tab | Wrong address, or the server is not running. Console: `Failed to fetch MSF from`. |
| No `Failed to parse MSF from` in the Console | The JSON is broken: often a missing or extra comma. Run the validator. |
| `Fetching N WASM module(s)` | The fabric has no `Modules`. It needs at least one to show anything. |
| `Loaded WASM:` | `Failed to fetch WASM:` is a wrong `sUrl` or `sHash`. `Failed to load WASM:` is a module built for the wrong target or an old SDK. |
| Your module's own messages | The hook did not run. Check its spelling, and that you wrote `sneeze::instance! (...)`. |
| Your nodes in Elements | The node was refused, or `Data` has nothing at the path the module asks for. `map.wasm` wants `Data.Scene`. |
| The model in the Network tab | Wrong `sReference`. It is relative to the **fabric**, not to the module. |
| The object in view | You may be inside it, or facing away. Set `Primary.Camera`. |

---

## It appears, but wrongly

| Symptom | Likely cause |
|---|---|
| Lying on its side, or up and sideways are swapped | Positions written for Y-up. This world is Z-up; see [Space](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/fabrics/scene.md#space). |
| Far too large or small | The model is not in metres. |
| Vanishes at a distance | `dd3Bound` is missing or too small. |
| Black on one side | `Directional` light with no `Ambient`. |
| A setting does nothing | A misspelled key, or one that kind of node does not use. Run the validator. |
| A panel's text runs together on one line | RML elements are inline. Set `display: block`. |
| A panel is blank | No `font-family`, or the RML is not well formed: every tag must be closed. |
| A panel shows a page you did not write | That is the built-in sample. The module has not called `Panel_Set`. |
| Clicks do nothing | The element has no `id`, or the module is not written with the Rust SDK. |
| Saved data has gone | The fabric is unsigned and its file changed; see [Storage](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/fabrics/storage.md). |
| Live updates stop | The module is not taking every message with `Recv_Text`, or does not reconnect. |

---

## Before you publish

- Restart the browser and open the fabric. Does saved data come back?
- Stop your server while the fabric is open, then start it. Does the fabric recover?
- Open it in two windows. Do both show the same thing?
- Is anything at `localhost` left in the file?

---

[Building Fabrics](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/fabrics/index.md) | [Home](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/Home.md)
