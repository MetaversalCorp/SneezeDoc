---
title: Publishing a Fabric
tier: Fabrics
audience: [author]
sources:
  - src/context/msf/MsfFile.cpp
verified: 0104cd5
nav:
  prev: fabrics/attachments.md
  next: fabrics/testing.md
---

# Publishing a Fabric

Publishing is putting files on a web server. Signing first says who made the fabric, and
lets the browser detect a changed one. [Example 03](../examples/03-signing.md) goes
through it with real files.

---

## Checklist

1. Run the [validator](testing.md#the-validator) until it reports no errors.
2. Replace every `localhost` address, and use `https://` and `wss://`.
3. Build the modules for release, and add each one's `sHash`.
4. Sign the fabric.
5. Verify the signed file.
6. Upload the modules and models first, then the `.msf`.
7. Open the public address in Rubidium and check the Console.

---

## Pin the modules

```json
{ "sUrl": "wasm/map.wasm", "sHash": "sha256-b9bd6530a114fb2fd2e1616b0fb13dee24e7d1a3744e6240f6a5b53d60d45c56" }
```

The browser refuses a module whose content does not match. To get the hash:

```bash
node -e "console.log ('sha256-' + require ('crypto').createHash ('sha256').update (require ('fs').readFileSync ('map.wasm')).digest ('hex'))"
```

The hexadecimal must be **lowercase**. Every rebuild changes the hash, so leave it out
while you are developing.

---

## Sign

You need a private key and a certificate, as PEM files. Rubidium does the signing from the
command line:

```bash
Rubidium --sign --payload garden.json --key my-key.pem --cert my-cert.pem --chain ca-cert.pem --out garden.msf
```

| Option | Meaning |
|---|---|
| `--payload` | The JSON fabric. |
| `--key` | Your private key. **Never publish it or commit it.** |
| `--cert` | Your certificate. |
| `--chain` | The certificate of the authority that issued yours. Optional. |
| `--alg` | `RS256` (the default), `RS384`, `RS512`, `ES256`, `ES384`, or `ES512`. It must suit the key: `RS` for RSA, `ES` for elliptic curve. |
| `--out` | The file to write. |

Then check it:

```bash
Rubidium --verify garden.msf --trust ca-cert.pem
```

It prints `Signature: VERIFIED`, the certificates, and the payload. Keep the JSON file; it
is your source, and the `.msf` is made from it.

### Certificates

For practice, use the test key and certificate in `examples/certs`. **Anyone can sign with
them**, so never publish with them.

For real work, get a certificate from a certificate authority, or create an authority of
your own if only your own organization needs to recognize it.

**Your key is your identity.** The browser recognizes you by the public key in your
certificate. Fabrics signed with the same key can share a container and storage. When a
certificate expires, renew it **with the same key**; with a new key you are a stranger, and
visitors' saved data is left behind.

---

## Host

Any web server will do. A fabric's relative URLs are resolved against its own address, so
keep the folders in the same arrangement as on your computer:

```text
garden/
   garden.msf
   wasm/map.wasm
   assets/Tree.glb
```

- Rubidium does not need CORS headers. It is not a web page.
- Do not link to someone else's copy of a module or model. If they change it, your fabric
  breaks.
- Never upload the private key.

---

## Update

- **To change the scene**, edit the JSON, sign again, and replace the `.msf`.
- **To change a module**, upload it, put its new `sHash` in the JSON, and sign again. The
  changed hash makes the browser download it even if an old copy is in the cache.
- **To change a model**, give the new file a new name, such as `Tree-2.glb`, and use that
  name in the scene. Models have no hash, so visitors may otherwise keep the old one.
- Upload new files before the fabric that names them. Replacing a module in place breaks the
  published fabric until its `.msf` is replaced too; a new file name avoids that.

---

## Fabrics in the older format

The browser converts fabrics written in the older format until **March 31, 2027**. After
that they will not load. If the Console says `This fabric is in an older format`, convert
the JSON source and sign it again:

```bash
Rubidium --convert-msf old.json --out new.json
```

Check the result with the validator. [Appendix A of the node tree
specification](../spec/msf-node-tree.md) lists what changed.

---

[Building Fabrics](index.md) | [Home](../Home.md)
