---
title: Quickstart
tier: Fabrics
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: fabrics/index.md
  next: fabrics/scene.md
---

# Quickstart

This page puts a fabric on your screen from your own computer, then changes it.

You need two things:

- **Rubidium**, the metaverse browser:
  [Windows](https://cdn.rp1.com/rubidium/download/RubidiumSetup.exe),
  [macOS](https://cdn.rp1.com/rubidium/download/Rubidium.dmg), or
  [Linux](https://cdn.rp1.com/rubidium/download/Rubidium.tar.gz).
- [Node.js](https://nodejs.org) 18 or later, for the local server.

You do not need Rust until you write a module of your own.

---

## 1. Get the examples and start the server

```bash
git clone https://github.com/MetaversalCorp/SneezeDoc
cd SneezeDoc/examples/server
npm install
npm start
```

It serves the `examples` folder at `http://localhost:8080/`. A fabric has to come from a
web server; the browser does not open files from disk.

## 2. Open the fabric

In Rubidium's address bar, enter:

```text
http://localhost:8080/stool.json
```

A stool appears. Hold **W**, **A**, **S**, or **D** to move, and drag to look around. [Using
Rubidium](../rubidium/index.md#get-around) has the rest of the keys.

## 3. Look at the file

`examples/stool.json` is the whole fabric:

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

`Modules` names the program to run. `map.wasm` builds the node it finds at `Data.Scene`:
one physical object, showing the model at `assets/Stool.glb`.

## 4. Change it

Give the stool a child. Add this after the `dd3Bound` line, with a comma between them:

```json
"aChild":
[
   {
      "sType": "physical",
      "wsName": "Bucket",
      "Resource": { "sReference": "assets/Bucket.glb" },
      "dp3Position": [0.0, 0.0, 0.428],
      "dd3Bound": [0.25, 0.24, 0.21]
   }
]
```

Check the file, from the `SneezeDoc` folder:

```bash
node tools/validate-fabric.js examples/stool.json
```

Then press **Ctrl+F5** in Rubidium, which reloads without the cache. The bucket is on the
seat, 0.428 m above the floor.

**Always run the validator.** The browser skips a misspelled key without telling you.

## If nothing appears

Press **F12** for the Inspector and open its Console. [Testing and
Debugging](testing.md#nothing-appears) lists what each message means.

---

## Next

- [Building a Scene](scene.md) explains positions, sizes, lights, and the camera.
- [Examples](../examples/index.md) walks through larger fabrics.

---

[Building Fabrics](index.md) | [Home](../Home.md)
