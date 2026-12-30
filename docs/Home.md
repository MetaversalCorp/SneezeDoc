---
title: Sneeze Documentation
tier: Meta
sources: []
verified: 0104cd5
---

# Sneeze Documentation

**Sneeze is the Open Metaverse Browser Engine** — a reusable software library that renders, runs, and secures interactive 3D spaces delivered over the network. It is to a metaverse browser what a web rendering engine is to a web browser: the component that turns a remote address into a live, navigable experience. Sneeze is not itself an application; it is embedded inside a host application that supplies a window and input, and in return Sneeze produces the rendered world.

This wiki is the reference manual for Sneeze. It is written for readers coming in cold — whether you are evaluating the technology, integrating it into your own product, or contributing to the engine itself.

---

## Choose your path

**I want to understand what this is and why it matters.** Start with [What is the Open Metaverse Browser?](overview/what-is-omb.md), then [Core Concepts](overview/core-concepts.md) and [The Standards Sneeze Builds On](overview/standards.md).

**I want to visit a 3D space.** Get the Rubidium browser and see [Using Rubidium](rubidium/index.md).

**I want to build a 3D space (author a fabric).** Start with [Building Fabrics](fabrics/index.md). Its [Quickstart](fabrics/quickstart.md) puts one on your screen, and the [Examples](examples/index.md) are working fabrics to copy, from a single stool to a live shared scene.

**I am an AI model, or I am working with one.** Read the [AI Guide](fabrics/ai-guide.md): the format, a full module, and the common mistakes, on one page.

**I want to embed Sneeze in my own application.** Read the [Architecture Overview](architecture/overview.md), then follow the [Embedding Sneeze](guides/embedding-sneeze.md) guide. [C++ API](api/index.md) says where everything is declared.

**I want to contribute to the engine.** Read the [Architecture](architecture/overview.md) tier in full, then the [Systems](systems/index.md) pages for the areas you will touch, and the [Contributing](guides/contributing.md) guide.

---

## Rubidium, the browser

- [Using Rubidium](rubidium/index.md) -- installing it, getting around, and settings
- [The Inspector](rubidium/inspector.md) -- what each tab shows

---

## Building fabrics

- [Building Fabrics](fabrics/index.md) -- [Quickstart](fabrics/quickstart.md) · [Scene](fabrics/scene.md) · [Modules](fabrics/modules.md) · [Panels](fabrics/panels.md) · [Data and Storage](fabrics/storage.md) · [Real-Time Services](fabrics/real-time.md) · [Map Services](fabrics/map-services.md) · [Attachments](fabrics/attachments.md) · [Publishing](fabrics/publishing.md) · [Testing](fabrics/testing.md) · [AI Guide](fabrics/ai-guide.md)
- [Examples](examples/index.md) -- [A Single Stool](examples/01-stool.md) · [A Bucket on the Stool](examples/02-stool-and-bucket.md) · [Signing](examples/03-signing.md) · [A Panel with Buttons](examples/04-counter.md) · [Live Data](examples/05-live-data.md) · [Fabrics Inside a Fabric](examples/06-attachments.md) · [Using a Web API](examples/07-web-api.md) · [Visitors Who See Each Other](examples/08-shared-space.md) · [A World from a Map Service](examples/09-map-service.md)
- [Specifications](spec/index.md) -- [Fabric File](spec/msf-fabric-file.md) · [Node Tree](spec/msf-node-tree.md) (draft)

---

## The engine

The rest of the documentation is a descent from ideas to implementation. Read top to bottom the first time through.

### 1. Overview — what and why
- [What is the Open Metaverse Browser?](overview/what-is-omb.md)
- [Core Concepts](overview/core-concepts.md)
- [The Standards Sneeze Builds On](overview/standards.md)

### 2. Architecture — how it fits together
- [Architecture Overview](architecture/overview.md)
- [Lifecycle](architecture/lifecycle.md)
- [Fabric Loading](architecture/fabric-loading.md)
- [Threading Model](architecture/threading.md)
- [Trust & Isolation](architecture/trust-and-isolation.md)
- [Coding Conventions](architecture/conventions.md)

### 3. Systems — one page per subsystem
See the [Systems index](systems/index.md) for the full map. Highlights: [Engine](systems/engine.md) · [Control](systems/control.md) · [Context](systems/context.md) · [Container](systems/container.md) · [Scene](systems/scene.md) · [Resources](systems/resources.md) · [Map Services](systems/map-services.md) · [Network](systems/network.md) · [Storage](systems/storage.md) · [Console](systems/console.md) · [Viewport](systems/viewport.md) · [MSF](systems/msf.md) · [WASM](systems/wasm.md)

### 4. C++ API — a map of the public headers
- [C++ API](api/index.md)

### 5. Guides — task-oriented how-tos
- [Guides index](guides/index.md)
- [Embedding Sneeze](guides/embedding-sneeze.md)
- [Building Sneeze](guides/building.md)
- [Contributing](guides/contributing.md)

---

## About this wiki

These pages are authored from the source code, which is the single source of truth, and are written and kept current by AI coding agents working directly from the source tree. Each page declares the code files it documents and the commit it was last verified against, so the wiki can be checked for drift as the engine evolves. If you maintain or extend this documentation, read [STYLE.md](STYLE.md) first.
