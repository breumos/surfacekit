# SurfaceKit

A content framework for [Laravel for Rust](https://github.com/laravel/rust-framework): components and
collections are declared in Rust, and people edit the content on the page itself.

**Status: research and prototypes.** Nothing here is published or ready for production. The repository
compares three architectures, each with a small app that runs.

![The editor: settings on the left, the live page on the right](docs/images/editor.png)

| Feature | How the prototypes do it |
|---|---|
| Typed collections and UI in code | A Rust struct is the form, the validation and the stored shape |
| UI primitives | `section`, `stack`, `button` and `card`, styled by the site's own CSS |
| Content edited in an admin | `/admin`, with drafts and publishing |
| On-page editing within a component's settings | Click a block, change the settings it declares, see the page update |

- [`docs/`](docs/README.md): the research, the architectures and the recommendation
- [`docs/patterns.md`](docs/patterns.md): the draft of the framework itself, from routing to build mode
- [`example/`](example/README.md): how to run each architecture
