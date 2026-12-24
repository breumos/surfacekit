# Architectures

Each option is a runnable app in [`example/`](../example/README.md). They share one core crate
(`example/surfacekit`) and one site definition (`example/site`), so the differences below come from the
architecture and not from the demo.

## Recommendation

**Start with A.** Then add B's export and C's API to it as optional outputs, when users ask for them.

This isn't a hedge. The prototypes run all three on the same registry, the same editor and the same admin.
What differs is where content is stored (the `Store` trait) and who renders it.

| | A. Native package | B. Static, content in Git | C. Headless with Astro |
|---|---|---|---|
| Content lives in | The app's database | JSON files in the repository | The app's database |
| Pages are rendered by | Rust, per request | Rust, at build time | Astro, per request |
| In production you run | One Rust binary and a database | Static files on any host | A Rust binary, a database and Node |
| Going live | Press Publish | Publish, commit, build, deploy | Press Publish |
| Component code | Once, in Rust | Once, in Rust | Settings in Rust, markup again in Astro |
| Pages can use app data (users, orders) | Yes | Only at build time | Through an API you add |
| Several editors at once | Yes | One process, usually one person | Yes |
| Content history | To be built | Git | To be built |
| Languages to know | Rust | Rust, Git | Rust and TypeScript |
| **Best for** | **Products and sites on Laravel for Rust** | **Docs, blogs, small marketing sites** | **Teams with an Astro frontend** |

### How the four requested features fare

| | A | B | C |
|---|---|---|---|
| Typed collections and UI in code | Full | Full | Collections and settings; UI is untyped by Rust |
| UI primitives | Rust | Rust | Must be rebuilt in Astro |
| Content edited in the admin | Full | Full, on the machine that holds the files | Full |
| On-page editing | Full | Full | Full, but each Astro block must mark its fields |

## A. Native package

```mermaid
flowchart LR
  Editor([Editor]) -->|/admin| App
  Visitor([Visitor]) -->|/| App
  subgraph App[Laravel for Rust app, one binary]
    SK[SurfaceKit: admin, editor, renderer]
    Own[Your routes and models]
  end
  App --> DB[(App database)]
```

SurfaceKit is a service provider. An existing app adds it, declares components, and points some routes at it.
The whole integration is [about 25 lines](../example/a-native/src/lib.rs).

- **For:** one language, one deployable, no build step for content. Components can query the app's own data.
- **Against:** a server renders every page, so busy sites will need a response cache. Editors depend on the
  production server.

## B. Static site, content in Git

```mermaid
flowchart LR
  Editor([Editor]) -->|/admin, locally or on a private host| Server[SurfaceKit server]
  Server --> Files[content/*.json in Git]
  Files -->|surface:build in CI| Dist[dist/ HTML]
  Dist --> CDN[Any static host]
  Visitor([Visitor]) --> CDN
```

This is closest to Astro itself. Publishing writes a JSON file. `surface:build` renders every published page.
Drafts sit in `content/.drafts`, which Git ignores.

- **For:** cheap and fast to host, nothing to attack in production, and Git gives history and review for free.
- **Against:** a change is live only after a deploy. Editors who don't use Git need a hosted server that commits
  for them, which is not built. Forms, search and logins need another service.
- **Good to know:** the build renders everything before it replaces `dist/`, so a page that fails to render
  leaves the last good build in place.

## C. Headless, with an Astro frontend

```mermaid
flowchart LR
  Editor([Editor]) -->|/admin| Rust[SurfaceKit: admin and JSON API]
  Rust --> DB[(Database)]
  Astro[Astro server] -->|/api/content| Rust
  Visitor([Visitor]) --> Astro
  Rust -.->|frames the Astro page, with a preview token| Astro
```

This is closest to Payload with a separate frontend. `surface:types` writes TypeScript types from the Rust
components, so `astro check` fails when the two sides disagree: adding a component or renaming a setting each
produced exactly one error, in the file that needed the change.

- **For:** all of Astro and its ecosystem, and any other frontend can use the same API.
- **Against:** every component's markup is written a second time, in Astro. That gives up much of the reason
  to build on Rust. There are also two servers to deploy and keep in step.

## Considered and not prototyped

| Idea | Why not now |
|---|---|
| Collections defined in the admin (schema in the database) | Rust code can't have types for them, and typed collections are the first requirement. The field descriptions are plain data, so a separate untyped kind can be added later. |
| An editor that rewrites `.rs` or `.astro` source | Fragile, and every text change becomes a code change. EmDash and Payload both keep edits in content. |
| Islands in Rust and WebAssembly (Leptos, Dioxus) | A second toolchain and a larger download for small interactions. Custom elements need no framework, and the browser also upgrades the ones the editor swaps in. |
| [Topcoat](https://github.com/tokio-rs/topcoat) as the component layer | Promising, but it calls itself early-stage and experimental, and islands and static export are still on its roadmap. That would put a second fast-moving dependency under the core. |
| A general admin panel for orders, users and reports | Halogen, Larakit and others exist, and Filament is coming. SurfaceKit's [own admin](patterns.md#10-the-admin) is for content only. |
