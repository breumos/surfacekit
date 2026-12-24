# Roadmap

## What the prototypes leave out

They show that the approach works. They are not a CMS yet. Missing:

- **People:** user accounts, roles, and who changed what
- **Content:** images and other media, rich text, repeated and nested settings, links between entries,
  translations, scheduled publishing, version history, deleting an entry
- **Scale:** pagination (`list` loads a whole collection), a response cache
- **Editing:** undo, drag and drop, on-page editing of entries such as posts (they use a form)
- **Files (B):** only one server process may write to a content directory

## Order to build it in

See [framework patterns](patterns.md#12-order-of-work). Test the idea early: build one real site on the first two steps,
and let someone who doesn't write code edit it.

## Risks

| Risk | What to do |
|---|---|
| **Laravel for Rust changes quickly.** It went from 0.1.0 to 0.5.0 in 23 days, and minor versions break APIs. | Pin the exact version, as `example/Cargo.toml` does. Keep framework calls out of `schema`, `registry` and the editor. |
| **Laravel or Filament ships visual editing.** | Move on the page editor first. The admin has to be good at content, not at everything. |
| **EmDash sets the expectation.** It already has on-page editing for Astro, is MIT-licensed and backed by Cloudflare. | Don't sell to Astro users. Sell to people who chose Laravel for Rust. |
| **The name is taken.** `surfacekit` is an unrelated, active [crate](https://crates.io/crates/surfacekit) (0.9.0) and an [npm package](https://www.npmjs.com/package/surfacekit). | Pick another package name before the first release. |
| **Few people use Laravel for Rust yet.** | Keep the core small enough for a small team until it reaches 1.0. |
| **Rust compile times slow down design work.** On 4 cores, a first debug build of the framework took 74 seconds and a release build of A took 4.5 minutes. | Keep CSS out of the binary during development. Measure rebuilds as the site grows. |
