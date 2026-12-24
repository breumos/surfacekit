# Examples

Three apps with the same site and the same editor, and the proofs for the framework draft. [Architectures](../docs/architectures.md) compares them.

| Directory | What it is |
|---|---|
| `surfacekit/` | The prototype core: settings, components, admin, editor, storage |
| `site/` | **Start reading here.** The components, the collection and the layout a developer writes |
| `a-native/` | A. Pages rendered per request, content in SQLite |
| `b-static/` | B. Content in JSON files, pages written to `dist/` |
| `c-headless/` | C. A JSON API, with an Astro frontend in `web/` |
| `patterns/` | Not an app: small proofs, as tests, for [framework patterns](../docs/patterns.md) |

You need Rust 1.99 or later (`rustup update stable`), and Node 22.23.4 or later for C. The first build takes a
minute or two.

Each app has an admin at `/admin`. Set `SURFACE_PASSWORD` in `.env` to a password of your choice; without one,
nobody can log in. Then open Pages → home, click something on the page, and change it. Visitors see the
change after you press Publish.

## A. Native

```bash
cd a-native && cp .env.example .env
```

Set `SURFACE_PASSWORD` in `.env`, then:

```bash
cargo run -- key:generate && cargo run -- migrate && cargo run -- surface:seed
```

```bash
cargo run
```

The site is at <http://localhost:8000>.

## B. Static

```bash
cd b-static && cp .env.example .env
```

Set `SURFACE_PASSWORD` in `.env`, then:

```bash
cargo run -- key:generate
```

```bash
cargo run
```

Edit at <http://localhost:8000/admin>. Publishing writes to `content/`, which you commit. To write the static site
to `dist/`:

```bash
cargo run -- surface:build
```

## C. Headless

```bash
cd c-headless && cp .env.example .env
```

Set `SURFACE_PASSWORD` in `.env`, then:

```bash
cargo run -- key:generate && cargo run -- migrate && cargo run -- surface:seed
```

```bash
cargo run
```

In a second terminal, start the Astro site:

```bash
cd c-headless/web && npm install && npm run dev
```

The site is at <http://localhost:4321> and the admin at <http://localhost:8000/admin>.

After you change a component in Rust, update the TypeScript types and let Astro find what no longer fits:

```bash
cargo run -- surface:types web/src/surface.d.ts && npm --prefix web run check
```

## Checks

```bash
cargo test --workspace
```

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
