# Research

As of 23 December 2026.

**How to read the claims.** "Read" means the published package's source or bundled docs were read. "Reported"
means it comes from an article or a search result. laravel.com could not be reached from the research environment,
so statements from Laravel's own announcements are *reported*.

## Laravel for Rust

Official, MIT-licensed, in beta since 1 December 2026
([announcement](https://laravel.com/blog/introducing-laravel-for-rust), reported). The crate is
[`laravel-rust`](https://crates.io/crates/laravel-rust), at 0.5.0 since 22 December. An unofficial port with a
similar name also exists.

What it gives a CMS (read):

- Routing, validation, sessions, CSRF protection, ORM, migrations, queues, storage, authentication, localization
- **Packages as a first-class idea.** A service provider can add routes, views, migrations, commands, config and
  embedded assets. Its docs name an admin panel as something a package could be.
- `X-Frame-Options: SAMEORIGIN` by default, which is what an editor that frames its own site needs

What it doesn't have (read): a CMS, an admin panel, static site generation, or islands.

What to watch (read):

- Minor versions break APIs; five shipped between 29 November and 22 December.
- A package can't register an authentication guard, so the app must wire up admin login.
- Rust 1.99 or later is required.

## Admin panels

This is where the original observation needs correcting. From crates.io and the packages themselves:

| Package | Version | State |
|---|---|---|
| [Halogen](https://github.com/halogenhq/halogen) | 0.6.0 | About 238,000 lines of Rust. Forms, tables, panels; React interface. Has `Repeater` and `Builder` form fields. |
| [Larakit](https://github.com/larakitdev/larakit) | 0.6.3 | About 22,000 lines, 16 releases since 4 December |
| [laravel-admin](https://github.com/Majkie/laravel-admin) | 0.1.0 | About 38,500 lines, one release |
| dcat-rust | 0.12.0 | 25 releases since 3 December |
| alfakit | 0.2.5 | Early |
| crenspire-admin | 0.2.0 | Small, server-rendered |
| filament-laravel | 0.1.0-alpha.1 | **From the Filament team.** Marked "not ready for use". |

There are community ports of Filament too ([1](https://github.com/firlus/filarust),
[2](https://github.com/Filament-Rust/filament)), and a port of Livewire.

One CMS exists: `jeffersongoncalves-laravel-rust-cms` 0.1.0 has pages, posts, revisions, media and menus, but no
interface.

**What's missing everywhere:** the source and docs of Halogen, Larakit and laravel-admin were searched for live
preview, page building and visual editing. None offers editing on the page. Halogen's `Builder` field is the
nearest thing: blocks inside a form. A crates.io search for a page builder, visual editor or static export for
Laravel for Rust found nothing.

## Rust outside Laravel

| Project | What it is | Use to SurfaceKit |
|---|---|---|
| [derived-cms](https://github.com/nitn3lav/derived-cms) | Rust types become an admin and an API | Proves "a struct is the schema". Last release October 2025. |
| [Maudit](https://github.com/bruits/maudit) | Static sites in Rust, with content collections | Closest to Astro in Rust. No editing. |
| [Taxus](https://get-taxus.org/) | Static sites with WebAssembly islands | No editing |
| [Topcoat](https://github.com/tokio-rs/topcoat) | Server-rendered components from the Tokio team | A possible component layer later. Calls itself experimental. |
| Leptos, Dioxus | Full frontend frameworks | Heavier than content pages need |

A [survey of Rust CMSs](https://pushword.piedweb.com/blog/best-rust-cms) covers more. None found combines typed
components with on-page editing.

## What to learn from JavaScript

**[Payload](https://payloadcms.com/docs/live-preview/overview)** (3.97 stable, 4.0 in beta). Collections and
[blocks](https://payloadcms.com/docs/v3/fields/blocks.md) are declared in code, and the admin and types follow from
them. Live preview is an open package: a frame that exchanges `postMessage` events with the admin and checks the
origin (read). SurfaceKit uses the same mechanism. Whether Payload's visual editor is included in the open-source
licence was not confirmed.

**[EmDash](https://github.com/emdash-cms/emdash)** (1.8.0, by
[Cloudflare](https://blog.cloudflare.com/emdash-wordpress), MIT). **The closest thing to this idea**, built on
Astro. Elements carry a `data-emdash-ref` attribute, and a toolbar turns on typing directly into the page (read).
It shows the idea works, and it sets the bar. **The difference:** EmDash keeps its
collection schema in the database and generates types from it (read). SurfaceKit declares it in Rust.

**[Puck](https://puckeditor.com/docs)** (0.24, MIT). A React page builder in which a component is `fields` plus
`render`. SurfaceKit's `Component` has the same shape, with the Rust struct in place of `fields`.

**[Sanity](https://www.sanity.io/docs/visual-editing/visual-editing-architecture)** hides invisible characters in
text to find its source. Clever, but explicit attributes are simpler when you own the renderer.

**[Astro](https://astro.build/blog/astro-7/)** (7.5). Pages ship no JavaScript unless a component asks for it, and
[content collections](https://docs.astro.build/en/guides/content-collections/) have a schema. Both ideas carry over.

## Where the gap is

| | Typed in code | Admin | Editing on the page | On Laravel for Rust |
|---|---|---|---|---|
| Halogen, Larakit, Filament | Yes | Yes | No | Yes |
| Maudit | Yes | No | No | No |
| Payload | Yes | Yes | Live preview; visual editor's licence unconfirmed | No |
| EmDash | No, schema in the database | Yes | Yes | No |
| **SurfaceKit** | Yes | Small | **Yes** | Yes |

## More sources

- [Laravel News on the beta](https://laravel-news.com/laravel-rust)
- [Laravel for Rust and Laravel Cloud](https://laravel.com/blog/laravel-rust-and-laravel-cloud-for-every-framework)
- [An overview of the beta](https://vinish.dev/laravel-rust-beta-released-full-stack-framework)
- [Packages still missing for Laravel for Rust](https://www.ignathedev.com/en/blog/laravel-rust-packages-still-missing)
- [Payload drafts](https://payloadcms.com/docs/v3/versions/drafts.md) and [releases](https://github.com/payloadcms/payload/releases)
- [EmDash's plugin registry](https://blog.cloudflare.com/emdash-cms-plugin-registry/)
