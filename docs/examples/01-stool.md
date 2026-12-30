---
title: "Example 01 - A Single Stool"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/index.md
  next: examples/02-stool-and-bucket.md
---

# Example 01 - A Single Stool

One 3D model, shown with no code and no lights of your own. It introduces the parts every
other fabric is built from.

**Open it:** [start the server](index.md#running-them), then go to
`http://localhost:8080/stool.json` in Rubidium.

---

## The fabric

```json
{
   "Container": "example-stool",
   "Services": {},
   "Modules":
   [
      { "sUrl": "wasm/map.wasm" }
   ],
   "Data":
   {
      "Scene":
      {
         "sType": "physical",
         "wsName": "Stool",
         "Resource": { "sReference": "assets/Stool.glb" },
         "dd3Bound": [0.3, 0.32, 0.43]
      }
   }
}
```

**`Container`** names the private space this fabric runs in. Fabrics you sign with the same
key and give the same container name share their modules, storage, and console. Give
unrelated fabrics different names.

**`Services`** describes servers the fabric's modules connect to. This one uses none.

**`Modules`** lists the programs to run. `map.wasm` is a ready-made one that builds the
scene it finds at `Data.Scene`. Without a module, nothing is shown.

**`Data`** is for the modules to read. You can put anything in it. Here it holds the scene,
which is one node:

- `sType` is the kind of object. `physical` is an ordinary solid thing.
- `wsName` is its name, for people. The Inspector shows it.
- `Resource.sReference` is the address of the model.
- `dd3Bound` is its size in metres: 0.3 wide, 0.32 deep, and 0.43 tall.

---

## Addresses

`wasm/map.wasm` and `assets/Stool.glb` are relative. The browser resolves them against the
fabric's own address, as it would the links on a web page, so the folder works unchanged
on your computer and on a public server.

---

## Where the light comes from

This fabric describes no light. The browser then adds plain white light from every
direction, so the stool is visible but looks flat. The next example adds lights.

---

## Try it

- Add `"dp3Position": [1.0, 0.0, 0.0]` to the node. Which way does the stool move?
- Change `assets/Stool.glb` to `assets/Crate.glb`.
- Misspell `Resource` and reload. Nothing is shown and **nothing is reported**. Now run the
  [validator](../fabrics/testing.md#the-validator) on the file.

---

## Put it on your own server

Upload these three files, keeping the folders, and open the address of `stool.json`:

```text
my-fabric/
   stool.json
   wasm/map.wasm
   assets/Stool.glb
```

An unsigned fabric like this is for learning. [Example 03](03-signing.md) shows how to
publish one properly.

---

[Examples](index.md) | Next: [Example 02](02-stool-and-bucket.md) | [Home](../Home.md)
