---
title: Persona System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - include/Persona.h
  - src/persona/Persona.cpp
  - src/context/Container.cpp
verified: 0104cd5
nav:
  prev: systems/ui.md
  next: api/index.md
---

# Persona System

A persona is the engine's stand-in for "who is using this browser." It is a name and a hash of that name, and it keeps one user's saved data apart from another's. This page explains what it does and, just as important, what it doesn't.

> **This is not a login.** There is no password and nothing is checked. Anyone can type any name. It holds the place of a real identity system that doesn't exist yet, so don't rely on it for security.

---

## Why it exists

Saved data has to be filed under someone. Real identity across independent worlds is an unsolved problem, and the rest of the engine couldn't wait for it. The persona supplies the missing piece in a form that can be replaced later.

---

## How it works

There is one persona per [engine](engine.md).

```cpp
pEngine->Login  ("Ada", "Lovelace");   // the name becomes "Ada.Lovelace"
pEngine->Logout ();
pEngine->ChangePersona ("Grace", "Hopper");
```

The hash is the first 12 hex characters of the name's SHA-256. With nobody logged in, it is `000000000000`.

The hash is part of every [container's identity](container.md#identity) and the first folder in every path under the cache:

```text
<cache>/<persona hash>/<fingerprint>/<container>/...
```

So the same fabric opened under two personas has two separate caches and two separate sets of saved data.

---

## Current limitations

- **Containers already open keep the old persona.** After changing it, reopen the context.
- **Not for use from several threads.** Set the persona before opening contexts.

---

## See also

- [Storage](storage.md) and [Container](container.md).
- [C++ API](../api/index.md#personah).

---

[Systems index](index.md) · Prev: [UI](ui.md) · Next: [C++ API](../api/index.md)
