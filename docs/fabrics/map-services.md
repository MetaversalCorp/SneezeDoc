---
title: Map Services
tier: Fabrics
audience: [author]
sources:
  - src/deps/wasm/HostFunctions.cpp
  - src/context/Container.cpp
verified: 5c6bf69
nav:
  prev: fabrics/real-time.md
  next: fabrics/attachments.md
---

# Map Services

A map service is a server that holds a node tree and sends the browser the part of it near
the viewer. Use one for a world too large to write in a file: a city, a planet, a galaxy.

If your scene is hundreds of nodes, you do not need one. Write it in
[the fabric](scene.md). If it is small but changes, use a [real-time
service](real-time.md).

---

## Connecting to one

The fabric describes the service:

```json
"Services":
{
   "Map":
   {
      "sNamespace": "rp1_map_earth",
      "sService": "Socket.IO",
      "sConnect": "secure=true;server=maps.example.com:443;session=Null",
      "wClass": 72,
      "twObjectIx": 1
   }
}
```

and a module asks the browser to connect:

```rust
use sneeze::*;

struct EARTH;

impl INSTANCE for EARTH
{
   fn Open (pHost: &HOST)
   {
      if pHost.Services ().Has ("Map")
      {
         pHost.Fabric ().Node_Map_Service_Ex ("Map");
      }
      else
      {
         pHost.Console ().Error ("earth: the fabric has no Map service");
      }
   }
}

sneeze::instance! (EARTH);
```

That is the whole module. The browser talks to the service from then on.
[Example 09](../examples/09-map-service.md) connects to a real one.

`wClass` and `twObjectIx` name the node to start from. Whoever runs the service tells you
these, along with the namespace and address. The [fabric file
specification](../spec/msf-fabric-file.md#3-services) explains each key.

- **A fabric has one map service at most.**
- **The service owns the tree.** Do not create or change nodes in that fabric from your
  module. To put your own things in the same place, make them a separate fabric and
  [attach](attachments.md) both to a third.
- Deeper nodes arrive as the viewer approaches. The browser judges by each node's
  `dd3Bound`, so a missing or tiny bound keeps a node, and all inside it, from loading.

---

## Running one

The browser speaks to map services through RP1's RMAP protocol, over Socket.IO. That
protocol and its server are not documented here. The JSON body of each node is the same
as in a fabric file; see [the node tree specification](../spec/msf-node-tree.md).

---

## See also

- [Attachments](attachments.md) -- joining several fabrics into one space.

---

[Building Fabrics](index.md) | [Home](../Home.md)
