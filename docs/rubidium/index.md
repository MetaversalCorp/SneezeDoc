---
title: Using Rubidium
tier: Rubidium
audience: [user, author]
sources: []
verified: 0104cd5
rubidium: 61dc2d8
nav:
  next: rubidium/inspector.md
---

# Using Rubidium

Rubidium is an open metaverse browser. Give it the address of a spatial fabric and it takes
you there, the way a web browser opens a page. It is free, open source, and built on the
[Sneeze](../overview/what-is-omb.md) engine. This page covers installing it, getting around,
and its settings. The [Inspector](inspector.md), for people who build fabrics, has its own
page.

---

## Install it

| System | Download | Then |
|---|---|---|
| Windows | [RubidiumSetup.exe](https://cdn.rp1.com/rubidium/download/RubidiumSetup.exe) | Run it. It adds Rubidium to the Start menu and the desktop. |
| macOS | [Rubidium.dmg](https://cdn.rp1.com/rubidium/download/Rubidium.dmg) | Open it and drag Rubidium to Applications. |
| Linux | [Rubidium.tar.gz](https://cdn.rp1.com/rubidium/download/Rubidium.tar.gz) | Make a folder for it, unpack it there, and run `bin/Rubidium`. |

When it starts, Rubidium looks for a new version, at most once a day, and asks before
installing one. **Check for Updates** in the menu looks right away, and offers a version you
skipped before.

To build it yourself, see the
[Rubidium repository](https://github.com/MetaversalCorp/Rubidium).

---

## Open a fabric

Type or paste the fabric's full address, including `https://` or `http://`, and press
**Enter**. A fabric's address usually ends in `.msf` or `.json`. The arrow at the end of the
address bar lists places you have been, and typing filters that list.

Rubidium starts at a model of the solar system. To start somewhere else, change the home
page in [Settings](#settings).

To open a fabric at a chosen spot, add a position to its address:

```text
https://example.com/garden.msf?Position=0,-5,1.7&Rotation=0,0,0.7071068,0.7071068
```

`Position` is X, Y, and Z in metres. `Rotation` is a quaternion; with none (`0,0,0,1`) you
face +X, which is east, and the one above faces north. Either works without the other.

A fabric has to come from a web server. Rubidium does not open files from disk.

---

## Get around

| To | Do this |
|---|---|
| Look around | Drag with the left mouse button, or use the arrow keys |
| Move forward, left, back, or right | **W**, **A**, **S**, or **D** |
| Move down or up | **Q** or **E** |
| Go faster | Hold **Shift** |
| Fly toward something | Point at it and roll the mouse wheel |
| Use a panel | Click it |
| Zoom in or out | **Ctrl** with **+** or **-**, or **Ctrl** and the wheel |
| Go back to normal zoom | **Ctrl** with **\*** |
| Move faster or slower from now on | **+** or **-** |
| Go back to normal speed | **/** |

**W** goes where you are looking, so look down and it takes you to the ground.

Your speed also depends on how high you are. Near the ground you walk; out in space the same
key crosses the distance between planets. If a key seems to do nothing, you may be very far
from everything: use the wheel, or hold Shift.

If the keys stop working, click in the scene. While the address bar has the cursor, they
type.

### Keys for the browser itself

| Key | What it does |
|---|---|
| **F5** or **Ctrl+R** | Reload the fabric |
| **Ctrl+F5** or **Ctrl+Shift+R** | Reload and download everything again |
| **F12** | Open the [Inspector](inspector.md) |

On a Mac, use **Cmd+R** and **Cmd+Shift+R** to reload.

---

## Tabs and windows

**+** opens a tab. Each window holds up to 24.

**New Incognito Window**, in the menu at the right of the address bar, opens a window that
keeps nothing. What fabrics save there is separate from what they saved in your other
windows, and it is deleted when you close Rubidium. The addresses you visit still go into the
address bar's list.

---

## Settings

Open **Settings** from the menu.

**On startup** sets the home page.

**UI** changes how the tab in front looks and moves:

| Setting | Range | What it does |
|---|---|---|
| Zoom | 0.1x to 10x | Magnifies the view, like binoculars |
| Speed | 0.1x to 10x | How fast the movement keys travel |
| Ambient Light | 0 to 1 | Brightens everything evenly, including the dark sides |
| Celestial Spread | 0.1 to 1 | Pulls planets and moons closer together. 1 is the true distance |
| Time Scale | a year per second, backward or forward | How fast simulated time runs: orbits, spins, and daylight. The middle freezes it |
| Orbit Trails | 0 to 1 | How much of each orbit is drawn as a line |

Speed is remembered. The others last until the tab loads or reloads a fabric, because a
fabric can choose its own. **Save as my defaults** keeps your values for every fabric that doesn't
choose. **Reset my defaults** forgets them and puts the tab, including its clock, back to what
the fabric asked for.

**About** shows the version.

---

## The rest of the menu

- **Log Level** sets how much Rubidium writes to its log.
- **Release Notes** shows what changed in this version.
- On Windows, **Show Orbit Guides**, **Show Body Guides**, and **Show Body Labels** turn
  helper lines and names on planets and moons on or off. **Show Developer Console** opens a
  window with the log, starting the next time you run Rubidium.

---

## Where your data is kept

| System | Folder |
|---|---|
| Windows | `%APPDATA%\Metaversal\Rubidium` |
| macOS | `~/Library/Application Support/Metaversal/Rubidium` |
| Linux | `~/.config/Metaversal/Rubidium` |

`settings.json` holds your settings and the addresses you visited. The `Sneeze` folder beside
it holds downloaded files and what fabrics have saved. Close Rubidium before changing or
deleting either.

---

## From the command line

Rubidium also signs, checks, and converts fabrics, without opening a window. See
[Publishing](../fabrics/publishing.md).

---

[Home](../Home.md) · Next: [The Inspector](inspector.md)
