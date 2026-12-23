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

Each step should be usable before the next one starts.

1. **Settle the component API.** A derive macro in place of `settings!`, lists and nested settings, and content
   migrations for renames. Everything else depends on this, and changing it later breaks every site.
2. **Make it safe for a team.** Use the app's own users and roles, keep versions, allow restore and delete.
3. **Make it a CMS.** Media, rich text, relations, pagination.
4. **Make editing pleasant.** Undo, drag and drop, reusable page sections, a wider set of UI primitives.
5. **Add outputs.** Static export (B), then the JSON API and types (C), if users ask for them.
6. **Work with other panels.** An adapter that opens the page editor from Halogen or Filament. This turns the
   crowded admin market from competition into distribution.

Test the idea before step 2: build one real site with step 1, and let someone who doesn't write code edit it.

## Risks

| Risk | What to do |
|---|---|
| **Laravel for Rust changes quickly.** It went from 0.1.0 to 0.5.0 in 23 days, and minor versions break APIs. | Pin the exact version, as `example/Cargo.toml` does. Keep framework calls out of `schema`, `registry` and the editor. |
| **Laravel or Filament ships visual editing.** | Move on the page editor first; the admin is the part they will replace. |
| **EmDash sets the expectation.** It already has on-page editing for Astro, is MIT-licensed and backed by Cloudflare. | Don't sell to Astro users. Sell to people who chose Laravel for Rust. |
| **The name is taken.** `surfacekit` is an unrelated, active [crate](https://crates.io/crates/surfacekit) (0.9.0) and an [npm package](https://www.npmjs.com/package/surfacekit). | Pick another package name before the first release. |
| **Few people use Laravel for Rust yet.** | Keep the core small enough for a small team until it reaches 1.0. |
| **Rust compile times slow down design work.** On 4 cores, a first debug build of the framework took 74 seconds and a release build of A took 4.5 minutes. | Keep CSS out of the binary during development. Measure rebuilds as the site grows. |
