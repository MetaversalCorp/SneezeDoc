---
title: "Example 07 - Using a Web API"
tier: Examples
audience: [author]
sources: []
verified: 0104cd5
nav:
  prev: examples/06-attachments.md
  next: examples/08-shared-space.md
---

# Example 07 - Using a Web API

A panel that shows the weather in London now. The module asks a public web service, and
asks again every 15 minutes. There is no server of your own.

**Open it:** `http://localhost:8080/weather.json`

| Part | File |
|---|---|
| The module | [`examples/wasm/weather/src/lib.rs`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/wasm/weather/src/lib.rs) |
| The fabric | [`examples/weather.json`](https://github.com/MetaversalCorp/SneezeDoc/blob/main/examples/weather.json) |

The figures come from [Open-Meteo](https://open-meteo.com), which needs no key. Its free
service is for non-commercial use, and asks for the credit you see on the panel. Read [its
terms](https://open-meteo.com/en/terms) before you publish something that uses it.

---

## The fabric

The place is in `Data`, so one module serves any town:

```json
"Data":
{
   "Place": { "sName": "London", "dLatitude": 51.5, "dLongitude": -0.12 }
}
```

---

## Asking

```rust
let pRequest = pHost.Network ().Request_Open (eSNEEZE_ABI_REQUEST_VERB::kSNEEZE_ABI_REQUEST_VERB_GET, &sUrl);

pRequest.Header_Set ("Accept", "application/json");
pRequest.Timeout_Set (TIMEOUT_MS);
pRequest.Send ();
```

`Send` returns at once. The answer arrives later, in the `Request` hook.

**Make each address new.** The browser keeps the answer to every `GET` and gives it again
for the same address, however old it is. So the module adds the time, in minutes, to the
end: `&t=29976520`. The service ignores it.

---

## Reading the answer

```rust
if bSuccess  &&  pRequest.Status () == 200
{
   pAnswer = ANSWER::deserialize_json (&pRequest.Text ()).ok ();
}
```

Three things can go wrong, and this checks all of them: no answer at all (`bSuccess`), an
answer that says no (`Status`), and an answer in a form the module does not expect
(`deserialize_json`). In each case the panel says so and the module tries again.

**It waits 90 seconds, not one.** The browser keeps error answers too. Asking again in the
same minute would use the same address, and get the same error back.

`pRequest.Close ()` runs in every case. A request that is not closed stays in memory until
the fabric closes.

---

## If the service needs a key

**Do not put the key in the fabric or the module.** Every visitor can read both. Write a
small server that holds the key and calls the service, and have the module ask your server.
[Example 05](05-live-data.md) has a server to start from.

---

## Try it

- Change `Place` to your own town.
- Add `relative_humidity_2m` to the list in the address, and to `CURRENT`, and show it.
- Disconnect from the network and reload. The panel says that it will try again.

---

[Example 06](06-attachments.md) | [Examples](index.md) | Next: [Example 08](08-shared-space.md) | [Home](../Home.md)
