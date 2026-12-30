---
title: Network System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Network.h
  - src/sneeze/network/Network.h
  - src/sneeze/network/Network.cpp
  - src/sneeze/network/Cache.cpp
  - src/sneeze/network/Asset.cpp
  - src/sneeze/network/File.cpp
  - src/sneeze/network/Socket.cpp
  - src/sneeze/network/SocketIO.cpp
  - src/deps/wasm/Wasm_Network.cpp
verified: 0104cd5
nav:
  prev: systems/map-services.md
  next: systems/storage.md
---

# Network System

Everything that comes from outside the engine comes through here: fabric files, modules, models, the requests modules make, and live sockets. This page covers how fetches are shared and cached, how a cache is cleared, how sockets work, and the locking that holds it together. To call a server from a module, see [Real-time data](../fabrics/real-time.md).

---

## Why it exists

The same file is often wanted by several parts of the engine at once, and by several tabs. The network system downloads it once, keeps it on disk, checks it against a hash if one is given, and tells everyone who asked, without blocking any of them.

---

## Four classes

| Class | One per | Job |
|---|---|---|
| `NETWORK` | Engine | Owns the shared files, the sockets, and the record of cleared caches |
| `CACHE` | [Container](container.md) | Opens files on behalf of one source |
| `FILE` | Request | What a caller holds. Keeps a copy of the status, size, and timing, so an inspector can still show it after it closes |
| `ASSET` (private) | Cached file | The shared download and the bytes on disk |

Because files are stored under a container's identity, two sources that fetch the same URL each get their own copy.

---

## Fetching a file

```cpp
class LISTENER : public SNEEZE::IFILE
{
public:
   void OnFileReady (SNEEZE::FILE* pFile) override
   {
      std::vector<uint8_t> aData;

      pFile->ReadData (aData);
      pFile->Close ();
   }

   void OnFileFailed (SNEEZE::FILE* pFile) override
   {
      pFile->Close ();
   }
};

SNEEZE::FILE* pFile = pContainer->Cache ()->File_Open (sUrl, &Listener);
```

The listener is always called later, on a fetch thread, even when the file is already cached. Pass a hash as the second argument to have the bytes checked, in the form `sha256-<hex>` (`sha384` and `sha512` also work). With no listener, `File_Open` returns a handle and fetches nothing.

A `REQUEST` adds a verb, headers, a body, a timeout, a size limit, and `bAnyStatus`, which treats a reply such as 404 as an answer rather than a failure. Only GET is cached.

Sixteen threads do the downloading. Anything beyond that waits in a queue.

---

## What modules can do

Requests from modules use the same machinery, with three differences:

- Any HTTP status counts as a completed request, as with `XMLHttpRequest`.
- A response is limited to 256 MB.
- The result reaches the module through a [NETWORK agent](control.md#timers-and-network-events-for-modules), never straight from the download thread.

When a fabric closes, whatever it left open is dropped.

---

## On disk

```text
<container folder>/Network/<key 0-1>/<key 2-23>.data    the file
                                               .meta    URL, hash, headers, time fetched
                                               .temp    a download in progress
```

The key is a shortened SHA-1 of the URL. Downloads are written to `.temp` and renamed when complete, so a crash never leaves half a file in place.

---

## Clearing the cache

A web page has one origin, so it is clear what clearing its cache means. A [context](context.md) may have loaded files from hundreds of sources. The engine separates two questions:

- **What is cleared?** Everything the context uses. Any file fetched before the clear is fetched again when next needed.
- **Where is that recorded?** Under the primary fabric's container, because that is what stays the same across reloads.

A clear is only a time. `network_reset.json`, at the top of the cache folder, holds one per primary container, plus an overall one that applies to everything. A cached file is used only if it was fetched after the later of the two. No files are deleted.

Two consequences:

- Two tabs on the same primary fabric share a clear.
- If a fabric is attached in tab A and primary in tab B, clearing A does not clear B.

If `network_reset.json` is lost or damaged, the overall time is set to now, so everything is fetched again once.

`CACHE::Discard (sUrl)` drops a single file.

---

## Sockets

A socket is a conversation, so nothing about it is cached or saved.

| | `SOCKET` | `SOCKETIO` |
|---|---|---|
| Speaks | WebSocket | Socket.IO: named events and acknowledgements |
| URLs | `ws://`, `wss://` | `http://`, `https://`, `ws://`, `wss://` |
| Largest message | 16 MB | 16 MB |
| Threads | One shared by all sockets | One per connection |

A Socket.IO server won't understand a plain WebSocket message, so use the one that matches the server.

Both connect in the background and report through a listener, `ISOCKET` or `ISOCKETIO`. Neither reconnects on its own. Callbacks arrive on the I/O thread, and the data they carry is valid only during the call.

There are two ways to finish. `Close ()` on the object says goodbye to the server, and the closed callback still arrives. `NETWORK::Socket_Close` or `SocketIO_Close` destroys it, and no callback arrives afterward.

---

## Threading model

`NETWORK` has separate locks for the reset record, the caches, the assets, the sockets, and the Socket.IO connections. Each `CACHE`, `ASSET`, and `FILE` has its own. When more than one is needed, the order is: list of caches, cache, table of assets, asset. The reset lock is taken last and never together with an asset's.

One case needs special care. When a download finishes, the asset is locked while its listeners are called, and a listener usually closes its file, which needs the cache's lock: the wrong order. So each file has a **guard flag**. While it is set, closing the file only makes a note, and the close happens after the asset is unlocked.

---

## Current limitations

- **Shutdown waits for downloads** in a short sleep loop until every asset is gone.
- **`FetchQueuedTime` is always 0**, and the `VALIDATING` state is never used.
- **Sockets don't appear in the inspector events.** A host can list them with `Socket_Enum` and `SocketIO_Enum`.

---

## See also

- [Real-time data](../fabrics/real-time.md): requests and sockets from a module, with a working server.
- [Storage](storage.md): data a source writes, rather than fetches.
- [`Network.md`](https://github.com/MetaversalCorp/Sneeze/blob/main/src/sneeze/network/Network.md): the engine's own notes, with the full locking rules.
- [C++ API](../api/index.md#networkh).

---

[Systems index](index.md) · Prev: [Map Services](map-services.md) · Next: [Storage](storage.md)
