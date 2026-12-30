---
title: MSF System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Msf.h
  - src/context/msf/MsfFile.cpp
  - src/context/msf/Chain.cpp
  - src/context/msf/MsfConvert.cpp
  - src/context/scene/Scene.cpp
verified: 0104cd5
nav:
  prev: systems/viewport.md
  next: systems/wasm.md
---

# MSF System

The `MSF` class reads, checks, writes, and signs fabric files. This page covers how the engine decides who signed a file and whether to believe it, and how to make a signed file from C++. What goes *in* the file is in the [file format](../spec/msf-fabric-file.md), and signing from the command line is in [Example 03](../examples/03-signing.md).

---

## Why it exists

A fabric brings code that will run on the user's machine. Before that happens, the engine needs to know whether the file arrived as its author wrote it, who that author is, and whether it is the same author as last time.

---

## Two forms

- **Signed:** a JWS in compact form, `header.payload.signature`. The header carries the signer's certificate chain. Usually saved as `.msf`.
- **Unsigned:** plain JSON. It loads, but nobody vouches for it.

`Parse (sInput, sUrl)` tells them apart by the first character.

---

## Reading and checking

```cpp
SNEEZE::MSF msf (pEngine);

if (msf.Parse (sFile, sUrl))
{
   msf.Signature_Verify ();
   msf.Chain_Verify ();

   std::string              sName   = msf.Container ();
   std::vector<std::string> asName  = msf.Service_Names ();
   bool                     bValid  = msf.IsSignatureValid ();
   bool                     bTrusted = msf.IsChainTrusted ();
}
```

Parsing and checking are separate, and the content can be read whether or not the checks pass. They answer different questions:

- **`Signature_Verify`**: was this signed by the owner of the certificate in it, and is it unchanged?
- **`Chain_Verify`**: does that certificate lead to an authority the user's system trusts, and is it current?

A self-signed file passes the first and fails the second. `SignatureError ()` and `ChainError ()` say why. `TrustedCert_Add` adds an authority of your own.

The engine turns the results into a [trust level](container.md#trust-levels). A file that fails still loads, at a lower level.

---

## Identity

`Fingerprint ()` is the SHA-256 of the certificate's **public key**, not of the certificate. Certificates expire and are reissued. If the signer keeps the same key, the fingerprint and everything stored under it stay the same.

An unsigned file has no key, so its fingerprint is a hash of its URL and content, and changes with every edit.

---

## Content

| Method | Returns |
|---|---|
| `Container ()` | The container name |
| `Modules ()` | A list of `{ sUrl, sHash }` |
| `Service_Names ()`, `Service_Has (sName)`, `Service (sName)` | The declared services. Each is a JSON object with whatever fields the author chose |
| `Successor ()` | The fingerprint of the key that replaces this one |
| `Payload ()` | The whole document, by reference |

The engine reads `Primary` from the payload and gives `Services` and `Data` to modules when they ask. Module hashes are checked by the [network](network.md) as the modules download, before any code runs.

---

## Writing and signing

```cpp
SNEEZE::MSF msf;

msf.Container   ("poker-table");
msf.Module_Add  ("wasm/table.wasm", "sha256-a1b2c3...");
msf.Service_Add ("Game", { { "sConnect", "wss://example.com/table" } });
msf.Cert_Add    (sPem_Leaf);
msf.Cert_Add    (sPem_Authority);

std::string sSigned = msf.Sign (sPem_PrivateKey, "RS256");
```

Add certificates starting with the signer's own. RS256, RS384, RS512, ES256, ES384, and ES512 are supported.

---

## Older formats

`Msf_Convert` brings an older file up to the current format. The scene runs it on everything it loads and warns in the Console when it changes something. It is temporary: **on or after March 31, 2027, it will be removed**, and older files will stop working.

---

## Threading

An `MSF` has no locks. Use each one from a single thread at a time.

---

## Current limitations

- **An expired certificate is recognized by the word "expired"** in BoringSSL's error text.
- **`Successor` is stored but nothing acts on it.**

---

## See also

- [Fabric file format](../spec/msf-fabric-file.md): every key.
- [Trust & Isolation](../architecture/trust-and-isolation.md): what trust levels mean.
- [Building SignMsf](../examples/building-signmsf.md): the command-line signer.
- [C++ API](../api/index.md#msfh).

---

[Systems index](index.md) · Prev: [Viewport](viewport.md) · Next: [WASM](wasm.md)
