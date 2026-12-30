---
title: The Inspector
tier: Rubidium
audience: [author]
sources: []
verified: 0104cd5
rubidium: 61dc2d8
nav:
  prev: rubidium/index.md
---

# The Inspector

The Inspector shows what a fabric is made of and what it is doing: its nodes, its messages,
its downloads, and its saved data. It is for people who build fabrics. Press **F12**, or
choose **Inspector** from Rubidium's menu. It opens in its own window and shows the tab it
was opened from.

For what to look at when something is wrong, see
[Testing and Debugging](../fabrics/testing.md#nothing-appears).

---

## At a glance

| Tab | Shows |
|---|---|
| [Elements](#elements) | Every node in the scene, and its values |
| [Console](#console) | Messages from Rubidium and from modules |
| [Network](#network) | Every download and connection |
| [Storage](#storage) | What fabrics have saved |
| [Compositor](#compositor) | The camera, the clock, and drawing speed |
| Sources, Performance, Memory, Security | Not built yet |

### The Origins list

Most tabs have an **Origins** list at the left, with one entry for each signer and
`Container` in the scene. A space with other fabrics attached has several. Choose one to see
only its nodes, messages, or files, or **(all)** for everything.

---

## Elements

The tree shows the scene as it is now: each fabric, and the nodes in it, with children under
their parents. If your module added a node and it isn't here, the engine refused it.

**Ctrl+F** opens a search box. Select a node to see it in two tabs:

- **Details**: the values the node holds, under the same names the fabric file uses. Look here
  to check that what you wrote is what arrived.
- **Computed**: where that puts it. Position, rotation, latitude, longitude, and altitude,
  measured from the surface the node stands on.

The third tab, Event Listeners, is empty for now.

---

## Console

Messages from the browser, and everything your modules write with
[`CONSOLE`](https://github.com/MetaversalCorp/SneezeSDK/blob/main/docs/api/CONSOLE.md). Click
a level (Debug, Log, Info, Warning, or Error) to show or hide it, or type in **Filter** to show
only messages containing that text. The first button clears the list.

Errors are red and warnings are yellow. A fabric or module that could not be downloaded or
started says so here, so look here first.

---

## Network

One row for each file and connection, with its status, type, size, and time. The buttons
above the list show one kind at a time: MSF (fabrics), WASM (modules), glTF (models), Socket,
Img, and Other.

`(cache)` in the Size column means the file was not downloaded this time. If you changed it on
your server, reload with **Ctrl+F5**.

Select a row for the details:

| Tab | Shows |
|---|---|
| Headers | The address, the status, and both sets of headers |
| Preview | A readable view. A `.glb` model appears in 3D. A fabric shows its services and modules, and who signed it |
| Response | The bytes that arrived |
| Timing | When it was asked for, started, and finished |

For a signed fabric, **Preview** is the quickest way to see whether the signature is good, who
the certificate names, and when it expires.

The **Disable cache** and **No throttling** controls do nothing yet.

---

## Storage

What each fabric has saved, as a tree of keys and values. Choose one in the Origins list
first. The **Overview** tab says whose storage it is; the other four are the four places a
module can save to:

| | Shared by the signer's fabrics | This container only |
|---|---|---|
| **Kept after you leave** | Permanent/Organization | Permanent/Container |
| **Gone when the session ends** | Temporary/Organization | Temporary/Container |

[Data and Storage](../fabrics/storage.md) explains when to use each.

---

## Compositor

Live numbers about the view. The copy button beside a value or a section puts it on the
clipboard.

| Section | Shows |
|---|---|
| Time | The real time and the tab's simulated time, in local time, UTC, and Mars time (MTC) |
| Anchors | The nodes that the camera, its movement, and its location are measured from |
| Camera | Position, direction, and rotation, in the world and relative to the surface |
| Movement | Current speed, and how far the keys and the wheel will take you |
| Location | Latitude, longitude, altitude, heading, and pitch |
| Rendering | Frame rate, the number of meshes, and the time each step of a frame takes |
| View | The [settings](index.md#settings) in effect, such as zoom and ambient light |

Two of these save work:

- **Setting the opening camera.** Fly to the view you want and copy the position and rotation
  in the **World** part of **Camera** into the fabric's
  [`Primary.Camera`](../spec/msf-fabric-file.md). The position is in kilometres and the fabric
  wants metres, so multiply it by 1000.
- **Finding what is slow.** Under **Rendering**, compare the frame time with the steps below
  it, first with your fabric and then with an empty one.

---

[Using Rubidium](index.md) · [Home](../Home.md)
