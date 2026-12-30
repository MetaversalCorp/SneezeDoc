---
title: "Example 05 - Live Data"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/04-counter.md
  next: examples/06-attachments.md
---

# Example 05 - Live Data

A fabric with a server behind it. Eight cubes circle in the scene, moved by the server, and
everyone who has the fabric open sees them in the same places. A panel shows how many
people are watching, and has a button that scatters the cubes for all of them.

**Open it:** `http://localhost:8080/live.json`, in **two** windows. Click **Scatter** in
one and watch the other.

| Part | File |
|---|---|
| Front end: a module | [`examples/wasm/live/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/live/src/lib.rs) |
| Back end: a Node.js server | [`examples/server/server.js`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/server/server.js) |
| The fabric that joins them | [`examples/live.json`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/live.json) |

---

## The messages

There are two, both JSON. The server sends this 20 times a second (shortened here to one
cube):

```json
{ "nViewer": 2, "aCube": [ { "nId": 0, "dp3Position": [1.5, 0.0, 0.5] } ] }
```

A module sends this when the button is clicked:

```json
{ "sAction": "scatter" }
```

Each server message holds **everything**. Someone who joins late, or loses the connection
for a moment, is right again after one message.

---

## The fabric

The server's address is in `Services`:

```json
"Services":
{
   "Live": { "sConnect": "ws://localhost:8080/live" }
}
```

To move to a public server, change this line. The module stays the same.

---

## The back end

The server keeps each cube's angle and radius. Every 50 ms it moves them and sends the
result to every viewer. When a message arrives, it checks it before doing anything:

```js
try { Message = JSON.parse (aByte.toString ()); } catch { /* not JSON: ignored below */ }

if (Message?.sAction === "scatter")
   Scatter ();
```

Anyone can connect and send anything, so the server ignores what it does not recognize,
and refuses messages over 1 KB. It never takes a *position* from a viewer.

---

## The front end

**Connect.** `Open` reads the address, builds an empty root node and the panel, and opens
the socket with `Socket_Open`.

**Apply each message.** `Socket_Received` takes the text with `Recv_Text`, and parses it
into Rust structures. Then, for each cube, it moves the node if there is one, and makes it
if there is not:

```rust
match pState.umpCube.get (&Cube.nId)
{
   Some (pNode) => pNode.Position_Set (dX, dY, dZ),
   None => { /* Node_Open, then keep the node in umpCube */ }
}
```

**Ask, do not act.** The button sends a message and changes nothing itself. The cubes move
when the server says so, which is what keeps every visitor's view the same.

**Reconnect.** `Socket_Closed` runs when the connection ends for any reason. It frees the
socket and sets a timer for 3 seconds, and the timer connects again.

**Redraw only on change.** The panel is updated only when its text is different. Drawing a
page 20 times a second would be wasted work.

---

## Try it

- Stop the server with **Ctrl+C**. The panel says `Offline, retrying`. Start it again, and
  the cubes return by themselves.
- Add a `"sAction": "gather"` that sets every `dTarget` to 0.5, with a second button for
  it. You need to change both ends.
- Change `TICK_MS` to 200. The cubes now move in steps. [Real-Time
  Services](../fabrics/real-time.md#designing-the-messages) says how to smooth them.

---

## Putting it on the internet

Run the server where the public can reach it, behind a web server that provides HTTPS. Set
`sConnect` to its `wss://` address, then [sign and publish](../fabrics/publishing.md) the
fabric. The fabric and the server do not have to be on the same machine.

---

[Example 04](04-counter.md) | [Examples](index.md) | Next: [Example 06](06-attachments.md) | [Home](../Home.md)
