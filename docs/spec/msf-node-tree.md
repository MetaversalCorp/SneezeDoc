---
title: MSF Node Tree Format
tier: Specifications
audience: [author, integrator, contributor]
sources:
  - src/context/scene/RmcObject.cpp
  - src/context/scene/RmcObject.h
  - src/context/Container.cpp
  - src/context/scene/Node.cpp
  - src/context/msf/MsfConvert.cpp
verified: 0104cd5
nav:
  prev: spec/index.md
---

# MSF Node Tree Format

**Status: DRAFT.** Items still to be decided are listed under "Open items" at the end.

This document defines how map nodes are written in JSON: the node tree inside an MSF
fabric file, and the node body that a map service sends to the browser. It says what
every key means, what type of value it takes, which nodes use it, and what the browser
does with anything it cannot accept.

The rest of the fabric file (`Container`, `Services`, `Modules`, `Primary`, and where the
node tree goes inside `Data`) is defined in [MSF Fabric File](msf-fabric-file.md).

**The browser does not report mistakes in a node tree.** A misspelled key or a value of
the wrong type is skipped without a message, and the default is used. If a node looks
wrong, check its spelling and types first, or run the
[validator](../fabrics/testing.md), which reports what the browser does not.

---

## 1. What a node tree is

A metaverse scene is a tree of **nodes**. Each node is one object: a galaxy, a planet, a
city, a parcel of land, a chair, a lamp. A node can hold other nodes, its **children**,
and every child is placed relative to its parent. The browser builds its scene (the
Scene Object Model, or SOM) from this tree, much as a web browser builds its DOM from
HTML.

Here is a small tree, a planet system holding a planet that has a textured surface:

```json
{
   "sType": "planet-system",
   "wsName": "Mercury System",
   "dq4Rotation": [0.0602, 0.0102, 0.6244, 0.7787],
   "Orbit": { "dA": 57909024450.297, "dB": 56671416246.758, "dttxPeriod": 486435303, "dttxOrigin": 236185751 },
   "dd3Bound": [2452732.65, 2452732.65, 2452732.65],
   "fMass": 3.302e23,
   "rgbColor": "AAAAAA",
   "aChild":
   [
      {
         "sType": "planet",
         "wsName": "Mercury",
         "dq4Rotation": [0.0447, 0.0421, 0.0862, 0.9944],
         "dd3Bound": [2452732.65, 2452732.65, 2452732.65],
         "fMass": 3.302e23,
         "aChild":
         [
            {
               "sType": "surface",
               "wsName": "Mercury Surface",
               "Resource": { "sReference": "https://cdn.rp1.com/res/texture/celestial/mercury.jpg" },
               "Spin": { "dttxPeriod": 324289728, "dttxOrigin": 296904117 },
               "dd3Bound": [2440530, 2440530, 2440530]
            }
         ]
      }
   ]
}
```

Every node is a JSON object. `sType` says what kind of object it is, the other keys
describe it, and `aChild` lists the nodes inside it.

---

## 2. Conventions

### 2.1 JSON

- Files are UTF-8 JSON. Keys are case-sensitive. The order of keys in a node does not
  matter.
- A key that is absent takes its default (listed with each key below).
- 64-bit integers (`twObjectIx`, `dttxPeriod`, `dttxOrigin`, `qwResource`) must be written
  as plain integers, with no decimal point and no exponent. The browser reads them
  exactly. Many general-purpose JSON tools (JavaScript among them) cannot hold integers
  above 2^53 exactly; keep such values as text when generating files with them.

### 2.2 Key names

Every key starts with a prefix that says what kind of value it holds. A key without a
prefix, written in Proper Case, is a **group**: a JSON object holding a few values that
only mean something together (`Resource`, `Orbit`, `Spin`, `Ring`).

| Prefix | Value | JSON form | Example |
|---|---|---|---|
| `s` | text | string | `"sType": "planet"` |
| `ws` | text held as UTF-16, so its limit counts UTF-16 code units | string | `"wsName": "Mercury"` |
| `b` | small whole number (0 to 255), or 0/1 for no/yes | number | `"bFiction": 1` |
| `n` | whole number | number | `"nWidth": 1024` |
| `tw`, `qw` | 64-bit whole number | number | `"twObjectIx": 96` |
| `f` | single-precision number | number | `"fMass": 3.302e23` |
| `d` | double-precision number | number | `"dA": 57909024450.3` |
| `dttx` | a time offset or period in ticks (see 2.4) | number | `"dttxPeriod": 486435303` |
| `rgb` | a colour, six hex digits `RRGGBB`, no `#` | string | `"rgbColor": "AAAAAA"` |
| `d3` | three numbers with no geometric meaning | array of 3 | `"d3Precession": [0, 0, 1e-14]` |
| `dp3` | a point: x, y, z | array of 3 | `"dp3Position": [0, 0, 10]` |
| `dv3` | a vector (a direction or rate): x, y, z | array of 3 | `"dv3Axis": [0, 0, 1]` |
| `dd3` | a diagonal: one value per axis (sizes, scales) | array of 3 | `"dd3Scale": [1, 1, 1]` |
| `dq4` | a rotation quaternion: x, y, z, w | array of 4 | `"dq4Rotation": [0, 0, 0, 1]` |
| `a` | an array; the name is singular (one element) | array | `"aChild": [ ... ]` |

### 2.3 Space

- The world is right-handed and **Z-up**: +X east, +Y north, +Z up. Distances are in
  **metres**.
- Every node's position, rotation and scale are **relative to its parent**.
- A rotation is a unit quaternion `[x, y, z, w]`. The identity (no rotation) is
  `[0, 0, 0, 1]`.
- Angles are in **radians**, except light cone angles, which are degrees (section 5.6).

### 2.4 Time

- Time is counted in **ticks of 1/64 second**.
- The clock that drives orbits and spins counts ticks of Terrestrial Time (TT) since
  J2000.0 (2000-01-01 12:00:00 TT). Call it `t`.
- A **period** (`dttxPeriod`) is the length of one full cycle in ticks. A negative period
  runs the cycle backwards (retrograde).
- An **origin** (`dttxOrigin`) shifts where in its cycle an object is: the cycle's phase at
  time `t` is `(dttxOrigin + t) mod dttxPeriod`, divided by `dttxPeriod`.

---

## 3. A node

### 3.1 Keys every node may have

| Key | Type | Default | Meaning |
|---|---|---|---|
| `sType` | text | (required, except for physical objects) | What the node is. See section 4. |
| `sSubtype` | text | the type's first subtype | A variety of the type, for the types that have one. See section 4.4. |
| `twObjectIx` | 64-bit whole number | assigned by the browser | The node's number, unique within its container. Leave it out to have the browser assign the next free number. |
| `wsName` | text | `""` | The name shown to people. At most 47 characters (UTF-16 code units). |
| `bFiction` | 0 or 1 | 0 | 1 marks an object that does not exist in the real world. |
| `sAttachment` | text (URL) | none | Makes this node an attachment point: the fabric at this URL is loaded in its place. See section 6. |
| `Resource` | group | none | The file that gives the node its appearance. See section 5.1. |
| `dp3Position` | point | `[0, 0, 0]` | Where the node sits in its parent, in metres. Not used by every type; see section 5. |
| `dq4Rotation` | quaternion | `[0, 0, 0, 1]` | How the node is turned in its parent. |
| `dd3Scale` | diagonal | `[1, 1, 1]` | How the node is stretched along its own axes. |
| `dd3Bound` | diagonal | `[0, 0, 0]` | The node's size, in metres. What the three numbers measure depends on the type: see section 3.3. |
| `Cut` | group | none | A hole to cut in 3D Tiles terrain where this node stands. See section 5.8. |
| `aChild` | array of nodes | `[]` | The nodes inside this one. |

### 3.2 Keys for particular types

These are defined in section 5, by type: `Orbit`, `Spin`, `dv3Precession`, `Ring`,
`fMass`, `fGravity`, `fBrightness`, `fReflectivity`, `fTemperature`, `rgbColor`, the
panel keys and the light keys. A key a type does not use is ignored (section 7).

### 3.3 Bounds

`dd3Bound` is written before the node's own scale, in the node's own axes. It means one
of three things:

| Node | `dd3Bound` is | Placed |
|---|---|---|
| Any celestial type; a `mantle` with subtype `cylindrical` or `geodetic` | three **radii**, `[x, y, z]` | centred on the node's origin |
| Any other terrestrial type; any physical object | a **box**: `[width in x, width in y, height in z]`, full sizes | standing on the node's origin: centred in x and y, from 0 up to z |
| A panel | `[thickness, width, height]` | standing on the middle of its bottom edge (section 5.7) |

So a stool 0.3 m across and 0.43 m tall, whose model has its origin on the floor, has
`"dd3Bound": [0.3, 0.32, 0.43]`. A planet of radius 6,371 km has
`"dd3Bound": [6371000, 6371000, 6371000]`.

The browser uses the bound to decide when a node is large enough on screen to be worth
drawing and, with a map service, worth loading. Give every node one, and make a
parent's bound cover its children.

---

## 4. Node types

### 4.1 The types

`sType` names the kind of object. The name also tells the browser which of the five
classes (celestial, terrestrial, physical, panel, light) the node belongs to, so no
class is ever written separately. Every name is unique.

The celestial and terrestrial tables list their types from the outside in: each type
may only sit inside a type listed above it (section 4.2).

**Celestial** (space, from the universe down to the surface of a world):

| `sType` | What it is |
|---|---|
| `universe` | The whole universe. |
| `supercluster` | A supercluster of galaxies. |
| `galaxy-cluster` | A cluster of galaxies. |
| `galaxy` | A galaxy. |
| `galaxy-sector` | A region of a galaxy. |
| `nebula` | A nebula. |
| `star-cluster` | A cluster of stars. |
| `black-hole` | A black hole. |
| `star-system` | A star and everything that orbits it, or a group of stars orbiting each other. |
| `star` | A star's body. |
| `planet-system` | A planet and everything that orbits it. |
| `planet` | A planet's body. |
| `moon-system` | A moon and everything that orbits it. |
| `moon` | A moon's body. |
| `debris-system` | A comet, asteroid or ring and anything that travels with it. |
| `debris` | A comet's, asteroid's or ring's body. |
| `satellite-system` | A satellite and anything that travels with it. |
| `satellite` | A satellite's body. |
| `transport` | A vessel. |
| `surface` | The ground of a body: what you stand on and what carries its texture. |

A **system** (`star-system`, `planet-system`, `moon-system`, `debris-system`,
`satellite-system`) is the thing that moves, along its orbit. A **body** (`star`,
`planet`, `moon`, `debris`, `satellite`) sits at the centre of its system and is what
has size, mass and a tilt. A **surface** sits on a body and is what is drawn.

**Terrestrial** (places on a surface):

| `sType` | What it is |
|---|---|
| `mantle` | The top of a surface's places. |
| `water` | A body of water. |
| `land` | A land mass. |
| `country` | A country. |
| `territory` | A territory. |
| `state` | A state or province. |
| `county` | A county. |
| `city` | A city. |
| `community` | A community or neighbourhood. |
| `sector` | A sector. |
| `parcel` | A parcel of land: the only place physical objects may stand. |

**Panel** and **light**:

| `sType` | What it is |
|---|---|
| `panel` | A flat user-interface page (RML and CSS) placed in the scene. |
| `point-light` | A light shining in every direction from a point. |
| `spot-light` | A light shining in a cone. |

**Physical**: any `sType` not listed above is a physical object (a building, a chair, a
tree). The name is the author's choice, for example `"sType": "chair"`, and may be
left out. The browser does not keep the name; to it, the node is simply physical.

### 4.2 Where a node may go

These are the rules for a well-formed tree. The browser does not check them yet, so a
node in the wrong place loads today and may stop loading later. A node may only be
placed where its type belongs:

1. A **celestial** node's parent is a celestial node listed **above** it in the
   celestial table. A black hole cannot sit inside a star system; a planet system can.
2. A few celestial types may also sit inside a node of the **same** type:
   - the clusters: `supercluster`, `galaxy-cluster`, `star-cluster`;
   - `galaxy-sector` (a region inside a region);
   - the systems: `star-system` (several stars orbiting each other), `planet-system`
     (two planets orbiting each other), `moon-system`, `debris-system`,
     `satellite-system`.
3. A **surface**'s children are terrestrial nodes. Nothing celestial goes inside a
   surface.
4. A **terrestrial** node's parent is a surface, or a terrestrial node listed above it
   in the terrestrial table.
5. The terrestrial types from `territory` to `sector` (`territory`, `state`, `county`,
   `city`, `community`, `sector`) may also sit inside a node of the same type.
6. A **parcel**'s children are physical objects, panels and lights only.
7. A **physical** object, panel or light sits inside a parcel or inside another physical
   object.
8. The top node of a fabric may be of any type.

In short: celestial, then surface, then terrestrial, then parcel, then physical.

### 4.3 Nested nodes of the same type

A node inside a node of the same type is numbered by its depth: the outermost is 0,
the one inside it 1, the one inside that 2. The browser works this out from the tree;
it is never written in the file.

### 4.4 Subtypes

Some types come in varieties, written as `sSubtype`. A type without a subtype list
takes no `sSubtype`.

| `sType` | `sSubtype` values | Default |
|---|---|---|
| `surface`, `mantle` | `cartesian`, `cylindrical`, `geodetic` | none |
| `debris`, `debris-system` | `ring`, `comet`, `asteroid` | none |
| `water` | `ocean`, `sea` | none |
| `land` | (none defined yet) | none |

The subtype of a surface or mantle says what kind of coordinates the places on it
follow: `cartesian` (flat: a ship, a station, a plain scene), `cylindrical` (the inside
of a spinning habitat), or `geodetic` (the outside of a planet, as an ellipsoid). It is
a hint to whoever reads the tree. On a `mantle` it also decides how the bound is read
(section 3.3).

---

## 5. Keys by type

### 5.1 Resource (every type)

`Resource` names the file that gives a node its appearance: a texture for a surface or
ring, a glTF/GLB model for a physical object.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `sReference` | text (URL) | `""` | The file. A relative URL is resolved against the fabric's own URL. At most 127 bytes. |
| `sName` | text | `""` | A name for the resource. At most 63 bytes. |
| `qwResource` | 64-bit whole number | 0 | A resource number. |
| `aSupplementary` | array | `[]` | Extra files, each `{ "sKey": "...", "sReference": "..." }`. `sKey` says what the file is for, e.g. `"vrma"` for an avatar animation. |

### 5.2 Systems: Orbit, or Spin

A system moves along its **orbit**, or turns in place with a **spin**. It has one or
the other, or neither.

So may any celestial node listed above `star-system` (a galaxy, a cluster). Real ones
of that size barely move in a human lifetime, but a fictional one may.

`Orbit` places the system on an ellipse around its parent's centre:

| Key | Type | Meaning |
|---|---|---|
| `dA` | number | Semi-major axis, metres. |
| `dB` | number | Semi-minor axis, metres. |
| `dttxPeriod` | ticks | Time for one full orbit. Negative is retrograde. |
| `dttxOrigin` | ticks | Phase shift (section 2.4). At phase 0 the system is at periapsis. |
| `d3Precession` | 3 numbers | How fast the orbit itself turns, radians per tick: its node, its inclination and its argument of periapsis. Default `[0, 0, 0]`. |
| `dv3Axis` | vector | The pole the orbit precesses about: a unit vector with z of 0 or more. Default `[0, 0, 1]`. |

An orbit needs both `dA` and `dttxPeriod`; without either one the system does not move.

The ellipse lies in the system's XY plane with periapsis on +X, turned by
`dq4Rotation` (the orbit's orientation at J2000.0). A system with an orbit ignores
`dp3Position`. The turning of a planet, moon, debris or satellite system's orbit is not
passed to its children: everything inside keeps its own orientation.

`Spin` turns a planet, moon, debris or satellite system about its parent's +Z axis,
once per period. Its position and everything inside it turn together:

| Key | Type | Meaning |
|---|---|---|
| `dttxPeriod` | ticks | Time for one full turn. Negative turns the other way. |
| `dttxOrigin` | ticks | Phase shift (section 2.4). |

A spinning system starts from `dp3Position` and is carried round by the spin. Example: a
space station that stays above one spot of a planet sits inside the planet body with the
same `Spin` as the planet's surface.

A system with neither sits at `dp3Position`. A planet, moon, debris or satellite system
without an orbit ignores `dq4Rotation`; turn the body inside it instead.

`fMass` (kg) on a system is its total mass, used to find the centre its members orbit.
`rgbColor` is the colour its orbit trail is drawn in.

### 5.3 Bodies

A body (`star`, `planet`, `moon`, `debris`, `satellite`) sits at its system's centre and
ignores `dp3Position`.

| Key | Type | Meaning |
|---|---|---|
| `dq4Rotation` | quaternion | The body's tilt at J2000.0. |
| `dv3Precession` | vector | How fast the tilt turns: an angular velocity, radians per tick. Default `[0, 0, 0]`. |
| `dd3Bound` | diagonal | The top of the body's atmosphere, metres. Inside it, the camera belongs to the body (it rides the body's spin and takes its "up"). |
| `fMass` | number | Mass, kg. |
| `fGravity` | number | Surface gravity, m/s^2. |
| `fReflectivity` | number | Albedo, 0 to 1. |
| `rgbColor` | colour | The body's colour. |

A `star` also takes:

| Key | Type | Meaning |
|---|---|---|
| `fTemperature` | number | Surface temperature, kelvin. Sets the colour of the star and of its light. Without it the star is white. A star ignores `rgbColor`. |
| `fBrightness` | number | Luminosity, watts. |

A `debris` node with `"sSubtype": "ring"` is a flat ring in the equatorial plane of
the planet or moon body it sits in, textured by its `Resource`. `Ring` gives its size:

| Key | Type | Meaning |
|---|---|---|
| `dInner` | number | Inner radius, metres. |
| `dOuter` | number | Outer radius, metres. |

### 5.4 Surfaces

A `surface` sits at its body's centre and ignores `dp3Position`.

| Key | Type | Meaning |
|---|---|---|
| `Spin` | group | `{ dttxPeriod, dttxOrigin }`: the body's rotation (section 5.2). Without it the surface does not turn. |
| `dd3Bound` | diagonal | The surface's own radius, metres: the sphere the texture is wrapped on. |
| `Resource` | group | The surface texture. |
| `rgbColor` | colour | The colour the surface is drawn in until (or unless) its texture arrives. |

### 5.5 Other celestial types, terrestrial types and physical objects

These sit at `dp3Position`, turned by `dq4Rotation` and stretched by `dd3Scale`.
`dd3Bound` is their size (section 3.3). A physical object's look comes from its
`Resource` (a glTF/GLB model). A glTF model is Y-up in its file; the browser stands it
up in this Z-up world, so it needs no turning.

### 5.6 Lights

| Key | Type | Default | Meaning |
|---|---|---|---|
| `fBrightness` | number | 0 | Intensity, candela. |
| `rgbColor` | colour | `FFFFFF` | The light's colour. |
| `fAngleOpening` | number | 0 | `spot-light` only: the full width of the cone, degrees. |
| `fAngleFalloff` | number | 0 | `spot-light` only: how far inside the cone's edge the light starts to fade, degrees. |

A light shines from its position. A spot light shines along its own +X axis.

### 5.7 Panels

A panel is a flat rectangle showing a page. `dd3Bound` is `[thickness, width, height]` in
metres, times the panel's scale; a panel whose width or height is 0 is not drawn. It
stands on the middle of its bottom edge at `dp3Position`, and its front faces its own +X.

The page is an RML and CSS document that a Wasm module supplies; it cannot be written in
the node. A panel without one shows a built-in sample page. See
[Panels](../fabrics/panels.md).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `nWidth`, `nHeight` | whole numbers | 0 | Size of the panel's page in pixels, at most 4096. 0 makes the page 512 pixels tall and as wide as the panel's shape asks. |
| `bDensity` | 0 to 4 | 0 | Extra sharpness: 2 to 4 draws the page at that multiple. Sizes in `dp` keep their place; sizes in `px` do not grow. 0 and 1 are the same. |
| `sBillboard` | text | `world` | `world`: faces the viewer, upright to the world. `camera`: faces the viewer, upright to the screen. `off`: does not turn; uses `dq4Rotation`. |
| `sFilter` | text | `mipmap` | How the page is smoothed: `mipmap` smooth at any size, `nearest` none (crisp pixels), `linear` smooth at full size only. |

### 5.8 Cut (any type)

A model that replaces part of a 3D Tiles surface, such as a building modelled by hand
over a scanned city, needs the scan removed from where it stands. `Cut` on the node that
carries the model removes it:

| Key | Type | Default | Meaning |
|---|---|---|---|
| `aRing` | array of `[x, y]` | (required) | The outline of the hole, three or more points in the node's own axes, metres. It is treated as convex. |
| `aRing_Inner` | array of outlines | `[]` | Areas inside the hole to leave alone, each written like `aRing`. |
| `dMin`, `dMax` | numbers | (required) | The bottom and top of the hole on the node's own +Z, metres. `dMax` must be greater. |

```json
"Cut": { "aRing": [[-20, -15], [20, -15], [20, 15], [-20, 15]], "dMin": -2, "dMax": 60 }
```

Only 3D Tiles are cut. The node's own model is not.

---

## 6. Attachment points

A node with `sAttachment` is a placeholder for another fabric. The browser loads the
fabric at that URL (resolved against this fabric's URL) and puts its top node in this
node's place. The attachment node keeps its own placement and has no `aChild` of its
own. Its `sType` should be the same as the attached fabric's top node's. A node with
`sAttachment` ignores `Resource.sReference` and `sSubtype`. The URL is at most 127 bytes.

```json
{ "sType": "star-system", "twObjectIx": 94, "wsName": "Solar System", "sAttachment": "solarsystem.msf" }
```

---

## 7. Errors

The browser never stops loading a fabric because of a bad node, and **it does not report
any of the problems below**. They have to be found by reading the file or by running the
[validator](../fabrics/testing.md).

| Problem | What the browser does |
|---|---|
| Two nodes of the same class (celestial, terrestrial, physical, panel, light) in one container have the same `twObjectIx`. | Skips the second, and everything inside it. |
| A key the browser does not know, including one with the wrong case. | Ignores the key. |
| A key the node's type does not use (e.g. `fMass` on a light). | Ignores the key. |
| A value of the wrong JSON type, or an array of the wrong length. | Ignores the key; the default applies. |
| A `twObjectIx` that is not a positive whole number. | The browser assigns a number, as if it were left out. |
| A `dv3Axis` that is not a unit vector (within 1e-6), or has z below 0. | Ignores it; `[0, 0, 1]` applies. |
| A node with both `Orbit` and `Spin`. | A surface keeps `Spin`, anything else keeps `Orbit`; the other is ignored. |
| An unknown `sSubtype`. | Ignores it. |
| An unknown or misspelled `sType` (e.g. `"spotlight"`). | Treats the node as a physical object. |
| A text value longer than its limit. | Cuts it to the limit. A cut-off URL then fails to load. |
| A node in a place its type may not go (section 4.2). | Loads it. This is not checked yet. |
| An attached fabric whose top node's `sType` differs from the attachment node's. | Attaches it. This is not checked yet. |

---

## 8. A complete example

A star with its surface, and a planet system whose planet has a ring:

```json
{
   "sType": "star-system", "twObjectIx": 94, "wsName": "Solar System",
   "dd3Bound": [5.61e13, 5.61e13, 5.61e13],
   "fMass": 1.991e30,
   "aChild":
   [
      {
         "sType": "star", "twObjectIx": 95, "wsName": "Sol",
         "dq4Rotation": [0.0232, 0.0588, 0.1274, 0.9898],
         "dd3Bound": [699178500, 699178500, 699178500],
         "fMass": 1.98841e30, "fGravity": 274.2, "fTemperature": 5900, "fBrightness": 3.828e26,
         "aChild":
         [
            {
               "sType": "surface", "twObjectIx": 2000, "wsName": "Sun Surface",
               "Resource": { "sReference": "https://cdn.rp1.com/res/texture/celestial/sun.jpg" },
               "Spin": { "dttxPeriod": 140341220, "dttxOrigin": 32814922 },
               "dd3Bound": [695700000, 695700000, 695700000]
            }
         ]
      },
      {
         "sType": "planet-system", "twObjectIx": 196, "wsName": "Saturn System",
         "dq4Rotation": [0.0078, 0.0202, 0.7048, 0.7091],
         "Orbit": { "dA": 1433234677607.175, "dB": 1431040939157.889, "dttxPeriod": 59767041567, "dttxOrigin": 53184009200, "d3Precession": [-2.2754e-14, 2.854e-16, 5.3871e-13] },
         "dd3Bound": [45035505729.49, 45035505729.49, 22574110145.93],
         "fMass": 5.684805e26,
         "rgbColor": "CCBB77",
         "aChild":
         [
            {
               "sType": "planet", "twObjectIx": 197, "wsName": "Saturn",
               "dq4Rotation": [-0.0617, 0.2344, 0.8777, 0.4134],
               "dv3Precession": [-2.2486e-16, -9.966e-16, -2.9587e-15],
               "dd3Bound": [60569340, 60569340, 54635820],
               "fMass": 5.6834e26, "fGravity": 11.186405, "fReflectivity": 0.11,
               "aChild":
               [
                  {
                     "sType": "surface", "twObjectIx": 198, "wsName": "Saturn Surface",
                     "Resource": { "sReference": "https://cdn.rp1.com/res/texture/celestial/saturn.jpg" },
                     "Spin": { "dttxPeriod": 2455194, "dttxOrigin": 274184 },
                     "dd3Bound": [60268000, 60268000, 54364000]
                  },
                  {
                     "sType": "debris", "sSubtype": "ring", "twObjectIx": 568, "wsName": "Saturn Rings",
                     "Resource": { "sReference": "https://cdn.rp1.com/res/texture/celestial/saturn_ring.png" },
                     "Ring": { "dInner": 68980000, "dOuter": 141740000 }
                  }
               ]
            }
         ]
      }
   ]
}
```

The values are the test Solar System's, rounded for reading.

A parcel holding a crate with a lamp on it:

```json
{
   "sType": "parcel", "wsName": "Lot 12",
   "dd3Bound": [20, 20, 10],
   "aChild":
   [
      {
         "sType": "crate",
         "dp3Position": [2, 3, 0],
         "Resource": { "sReference": "assets/Crate.glb" },
         "dd3Bound": [1.0, 1.0, 1.0],
         "aChild":
         [
            { "sType": "point-light", "dp3Position": [0, 0, 1.2], "fBrightness": 800, "rgbColor": "FFE0B0" }
         ]
      }
   ]
}
```

---

## 9. The map-service form

A map service sends each node as its own JSON record rather than as one tree. A record
is a node exactly as above, with three differences:

- It has no `aChild`. Instead, an `ObjectHead` group links it into the tree and carries
  the service's bookkeeping. It has no `twObjectIx` of its own; the head carries it.
- It carries `nChildren`, the number of records whose parent it is, so a client knows
  how many to expect.
- An update may send only the keys that changed.

| `ObjectHead` key | Meaning |
|---|---|
| `Self` `{ wClass, twObjectIx }` | This node. |
| `Parent` `{ wClass, twObjectIx }` | Its parent. |
| `wFlags` | What the record is (an insertion, a deletion, an update). |
| `twEventIz` | The event the record belongs to. |

`ObjectHead` and `nChildren` exist only in the map-service form. They never appear in a
fabric file.

---

## Appendix A. Converting older files

Older fabrics wrote nodes differently. The browser reads them until **March 31, 2027**,
with one warning per fabric in the inspector's System Console. After that they will not
load. Its converter rewrites them in this format:

```
Rubidium --convert-msf <old.msf.json> --out <new.msf.json>
```

The input may be a plain JSON fabric or a signed `.msf`; a signed input's payload is
converted and the output must be signed again. The converter lists every key it drops
and every guess it makes, with how many nodes each affected and the first of them. It
does not work out new bounds: check every `dd3Bound` against section 3.3 by hand.

Outside the node trees it changes three things: a `Services` list becomes an empty
object (any entries are dropped and must be written again, keyed by name), the `Primary`
keys `Camera.Position`, `Camera.Rotation`, `Directional.Rotation` and `fColor` become
`dp3Position`, `dq4Rotation`, `dq4Rotation` and `rgbColor`, and everything else is copied
unchanged. In the node trees, each older key maps as follows.

| Older key | This format |
|---|---|
| `Head.Self` `"C-96"` (class letter and number) | `sType` (from the class and `Type.bType`, table A.1) and `twObjectIx` `96` |
| `Head.Self` `"P-?"` | `twObjectIx` left out |
| `Name` | `wsName` |
| `Type.bType` | `sType` (table A.1) |
| `Type.bSubtype` | `sSubtype` (table A.2); dropped for nested nodes of the same type (section 4.3) and for 255 (see `sAttachment`) |
| `Type.bFiction` | `bFiction` |
| `Owner` | dropped |
| `Resource.sReference` on a node with `Type.bSubtype` 255 | `sAttachment` |
| `Resource` | `Resource`; `aSupplementary` entries written `{ "sKey", "sValue" }` or `{ "<key>": "<url>" }` become `{ "sKey", "sReference" }` |
| `Transform.Position` | `dp3Position`; on an orbiting system, `Orbit.d3Precession`; on a body, `dv3Precession` |
| `Transform.Rotation` | `dq4Rotation` |
| `Transform.Scale` | `dd3Scale` |
| `Orbit` `{ dA, dB, dtxPeriod, dtxOrigin }` | `Orbit` on a system; `Spin` on a surface (period and origin); `Ring` `{ dInner: dB, dOuter: dA }` on a ring. `dtxPeriod` and `dtxOrigin` become `dttxPeriod` and `dttxOrigin` |
| `Orbit.Precession` | `Orbit.d3Precession` |
| `Orbit.Axis` `[x, y]` | `Orbit.dv3Axis` `[x, y, sqrt (1 - x^2 - y^2)]` |
| `Properties.fBrightness`, `Properties.fReflectivity` on a system | `Orbit.dv3Axis` (as `Orbit.Axis`) |
| `Tilt.Precession` | `dv3Precession` |
| `Spin` | `Spin` |
| `Ring` `{ dInner, dOuter }` | `Ring` |
| `Bound` `[x, y, z]` or `Bound.Max` | `dd3Bound` |
| `Properties.fColor` (integer, `"0xRRGGBB"` or `"#RRGGBB"`) | `rgbColor` `"RRGGBB"`; dropped on a star (its colour comes from `fTemperature`) |
| `Properties.fTemperature` | `fTemperature` on a star; dropped elsewhere |
| any other `Properties.<key>` | `<key>` |
| `aChildren` | `aChild` |
| `Properties.bScale` | dropped: a panel is always sized in metres by `dd3Bound` |
| `Properties.bBillboard` 0 / 1 / 2 | `sBillboard` `world` / `camera` / `off` |
| `Properties.bFilter` 0 / 1 / 2 | `sFilter` `mipmap` / `nearest` / `linear` |
| `Orbit.tmPeriod`, `Orbit.tmOrigin` | not converted (reported) |

### A.1 Older type numbers

Older files wrote a class letter in `Head.Self` and a number in `Type.bType`.

| Class letter | `bType` | `sType` |
|---|---|---|
| `C` | 1 to 20 | `universe`, `supercluster`, `galaxy-cluster`, `galaxy`, `galaxy-sector`, `nebula`, `star-cluster`, `black-hole`, `star-system`, `star`, `planet-system`, `planet`, `moon-system`, `moon`, `debris-system`, `debris`, `satellite-system`, `satellite`, `transport`, `surface`, in that order |
| `T` | 1 to 11 | `mantle`, `water`, `land`, `country`, `territory`, `state`, `county`, `city`, `community`, `sector`, `parcel`, in that order |
| `T` | missing or 0 | guessed: `parcel` if it holds physical objects, panels or lights, else `sector` (reported) |
| `P` | any | the physical object; `sType` left out |
| `L` | 1 or 3 / 2 or 4 | `point-light` / `spot-light` |
| `N` | any | `panel` |

### A.2 Older subtype numbers

| `sType` | `bSubtype` | `sSubtype` |
|---|---|---|
| `surface` | 0 / 1 / 2 | `geodetic` / `cylindrical` / `cartesian` |
| `debris`, `debris-system` | 1 / 2 / 3 | `ring` / `comet` / `asteroid` |
| `water` | 1 / 2 | `ocean` / `sea` |

---

## Open items

1. **More subtypes.** Further debris and water subtypes, and those of `land`, are still
   to be named.
2. **A debris system inside a debris system.** Its subtype names its kind (`comet`), so
   its nesting depth (section 4.3) cannot also be kept in the subtype.
3. **Keeping physical type names.** The browser does not keep the author's `sType`
   (`"crate"`). A way to keep it will be found later.
4. **Not built yet:** checking the placement rules of section 4.2, and reporting the
   problems of section 7 in the inspector. Spin above the level of a planet system is
   read but does nothing.

---

## See also

- [MSF Fabric File](msf-fabric-file.md) -- the file that holds the tree.
- [Building Fabrics](../fabrics/index.md) -- how to use all of this, step by step.
- [MSF system](../systems/msf.md) -- signing and verifying the fabric file that holds the tree.
- [Scene system](../systems/scene.md) -- how the browser builds its scene from the tree.
- [Examples](../examples/index.md) -- complete fabrics to copy and edit.

---

[Specifications](index.md) | [Home](../Home.md)
