# Real-Time Services

A shared game, a live dashboard, a chat, visitors who see each other move: these need a
server as well as a fabric. This page explains how the two halves fit together.
[Example 05](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/05-live-data.md) is a complete one to start from, and [Example
08](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/08-shared-space.md) lets visitors see each other.

---

## The two halves

```mermaid
flowchart LR
   subgraph Browser A
      A[Module]
   end
   subgraph Browser B
      B[Module]
   end
   A <-->|WebSocket| Server["Your server: holds the state"]
   B <-->|WebSocket| Server
```

**The server owns the truth. The module shows it.** A module sends what the visitor
*asked for* ("scatter the cubes"), the server decides what happens, and every module shows
the result. If a module moves something by itself, visitors stop seeing the same world.

Your server can be written in anything that speaks WebSocket or HTTP. Nothing about it is
special to the metaverse.

---

## Choosing a connection

| | Use it for |
|---|---|
| **HTTP request** | Loading something once, saving a form, calling an existing API. |
| **WebSocket** | Anything that changes while people watch. Start here. |
| **Socket.IO** | A server that already uses Socket.IO. |

There is no peer-to-peer connection between browsers.

Put the address in the fabric, not in the module, so the same module works for testing and
in production:

```json
"Services": { "Live": { "sConnect": "wss://example.com/live" } }
```

---

## WebSocket

```rust
let pSocket = pHost.Network ().Socket_Open ("wss://example.com/live");
```

The address must be absolute. Nothing can be sent yet; wait for `Socket_Opened`.

```rust
fn Socket_Opened (_pHost: &HOST, pSocket: SOCKET)
{
   pSocket.Send_Text ("{\"sAction\":\"hello\"}");
}

fn Socket_Received (_pHost: &HOST, pSocket: SOCKET, _bBinary: bool, _nSize: i64)
{
   let sText = pSocket.Recv_Text ();      // take it even if you do not want it
}

fn Socket_Closed (_pHost: &HOST, pSocket: SOCKET, _nCode: i32, _bClean: bool)
{
   pSocket.Free ();                       // then set a timer and connect again
}
```

- **Every `Socket_Received` needs one `Recv` or `Recv_Text`.** Messages wait in a queue of
  16 MB; when it is full, new ones are lost.
- **Every socket needs one `Free`**, in `Socket_Closed`. That hook runs after a failure
  too, so it is the one place to clean up.
- **Reconnect.** Networks drop. Set a timer in `Socket_Closed` and open a new socket when
  it fires.

---

## HTTP

```rust
fn Open (pHost: &HOST)
{
   let pRequest = pHost.Network ().Request_Open (eSNEEZE_ABI_REQUEST_VERB::kSNEEZE_ABI_REQUEST_VERB_GET, "api/scores.json");

   pRequest.Header_Set ("Accept", "application/json");
   pRequest.Send ();
}

fn Request (pHost: &HOST, pRequest: REQUEST, bSuccess: bool)
{
   if bSuccess  &&  pRequest.Status () == 200
   {
      let sJson = pRequest.Text ();
      pHost.Console ().Log (&sJson);
   }
   else
   {
      pHost.Console ().Error (&format! ("scores: {} {}", pRequest.Status (), pRequest.Error ()));
   }

   pRequest.Close ();
}
```

- **`bSuccess` means the server answered**, not that it said yes. A 404 is a success.
  Check `Status ()`.
- **Every request needs one `Close`.**
- `GET` answers are cached, **even errors**. To ask again, add something that changes to
  the URL, such as the time. [Example 07](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/07-web-api.md) does this. For data
  that changes every second, use a WebSocket.
- Use `Send_Text` to send a body with `POST`, `PUT`, or `PATCH`.
- A relative URL is resolved against the fabric's.

---

## Socket.IO

```rust
let pIo = pHost.Network ().Io_Open ("https://example.com");
```

Then `Emit_Text (sEvent, sText)` to send, and in `Io_Received`, `Recv_Event ()` for the
event's name followed by `Recv_Text ()` for its content. `Emit_Text_Ex` asks for an
acknowledgement, which arrives in `Io_Acked` and is read with `Recv_Ack_Text ()`. The
same rules apply: take every message, `Free` in `Io_Closed`. One message is at most 16 MB.

---

## Designing the messages

**Send the state, not the history.** If each message holds everything that matters, a
visitor who joins late or reconnects is right at once, and a lost message does no harm.
Only when that gets too large, send everything on joining and changes after.

**Keep a node for each thing, keyed by the server's id.** On an update, move the node if
you have one, and make it if you do not:

```rust
match pState.umpCube.get (&Cube.nId)
{
   Some (pNode) => pNode.Position_Set (dX, dY, dZ),
   None         => { /* Node_Open, then remember it */ }
}
```

If things can also disappear, call `Node_Close` on the nodes the server no longer lists.

**10 to 20 updates a second is plenty.** For smoother movement, run a 30 or 60 Hz timer
and move each node a part of the way to its latest position on every tick, rather than
sending more.

**Redraw a panel only when its text changes.** It is far slower than moving a node.

---

## The server

- **Check every message.** Anyone can connect and send anything. Limit its size, ignore
  what you do not recognise, and never trust a position, a score, or a name.
- **A module holds no secrets.** Visitors can read everything in a fabric and its modules.
  Keep API keys on the server, and have the server call the other service.
- **Know who is connected.** The module can read an identity with `pHost.Container ()`,
  but it reaches your server as an ordinary message that anyone could forge. For anything
  that matters, give visitors a login of your own.
- **Use `wss://` and `https://`** for anything published.

---

## Testing with two visitors

Open the fabric in two tabs or two windows. An action in one should show in the other.
Then stop the server and start it again: both should reconnect by themselves. The
Inspector's Network tab lists each connection.

---

## See also

- [Example 05](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/05-live-data.md) -- both halves, complete and explained.
- [Example 07](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/07-web-api.md) -- asking a web API, and what to do when it fails.
- [Example 08](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/examples/08-shared-space.md) -- visitors who see each other move.
- [Map Services](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/fabrics/map-services.md) -- when the *world itself* comes from a server.

---

[Building Fabrics](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/fabrics/index.md) | [Home](https://github.com/MetaversalCorp/SneezeDoc/blob/main/docs/Home.md)
