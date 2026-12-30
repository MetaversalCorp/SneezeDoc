---
title: "Example 03 - Publishing a Signed Fabric"
tier: Examples
audience: [author]
sources:
  - src/context/msf/MsfFile.cpp
verified: 0104cd5
nav:
  prev: examples/02-stool-and-bucket.md
  next: examples/04-counter.md
---

# Example 03 - Publishing a Signed Fabric

The scene of Example 02, prepared for the public. A signature says who made the fabric,
and lets the browser tell if anyone has changed it since. Signed fabrics have the
extension `.msf`.

**Open it:** `http://localhost:8080/signed-stool-and-bucket.msf`

This page works through the example's files. [Publishing a
Fabric](../fabrics/publishing.md) covers the same steps for your own work, with hosting
and updates.

---

## 1. Pin the module

`signed-stool-and-bucket.json` is Example 02's fabric with one key added, `sHash`:

```json
"Modules":
[
   { "sUrl": "wasm/map.wasm", "sHash": "sha256-b9bd6530a114fb2fd2e1616b0fb13dee24e7d1a3744e6240f6a5b53d60d45c56" }
]
```

The signature covers the fabric file, which only *names* the module. The hash extends that
protection to the module: the browser refuses a `map.wasm` with any other content.

`node build.js map` prints the hash when it builds the module. For a file you already have:

```bash
# Windows PowerShell
"sha256-" + (Get-FileHash wasm\map.wasm).Hash.ToLower()

# Linux
echo "sha256-$(sha256sum wasm/map.wasm | cut -d' ' -f1)"

# macOS
echo "sha256-$(shasum -a 256 wasm/map.wasm | cut -d' ' -f1)"
```

The digits must be lowercase.

---

## 2. The test key and certificates

`examples/certs` has a set for practice:

| File | What it is |
|---|---|
| `provider-key.pem` | The private key that signs |
| `provider-cert.pem` | The matching certificate, which says who signed |
| `ca-cert.pem` | The authority that issued that certificate |
| `ca-key.pem` | The authority's own key. Not needed here. |

They are public, so they prove nothing. **Never publish a fabric signed with them.** They
expire on April 17, 2027.

---

## 3. Sign

Rubidium signs from the command line. From the `examples` folder:

```bash
Rubidium --sign --payload signed-stool-and-bucket.json --key certs/provider-key.pem --cert certs/provider-cert.pem --chain certs/ca-cert.pem --out signed-stool-and-bucket.msf
```

If the command is not found, give the full path to the Rubidium program. It answers:

```text
Signed signed-stool-and-bucket.msf (4930 bytes)
```

---

## 4. Verify

```bash
Rubidium --verify signed-stool-and-bucket.msf --trust certs/ca-cert.pem
```

The answer starts with `Signature: VERIFIED`, followed by the certificates and the
payload. Read the payload: it is exactly what visitors will get.

---

## 5. Publish

Upload the `.msf`, with `wasm` and `assets` beside it. **Do not upload `certs`.** Keep the
JSON as your source; to change the fabric, edit it and sign again.

---

## Try it

- Change one character in the middle of the `.msf`, and verify it again.
- Change one digit of `sHash` in the JSON, sign it, and open it. The Console says
  `Failed to fetch WASM`, and nothing is shown.

---

## See also

- [Building SignMsf from source](building-signmsf.md) -- signing on a machine without
  Rubidium, such as a build server.

---

[Example 02](02-stool-and-bucket.md) | [Examples](index.md) | Next: [Example 04](04-counter.md) | [Home](../Home.md)
