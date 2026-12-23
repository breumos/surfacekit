# SurfaceKit documentation

1. [Research](research.md): what exists for Laravel for Rust, what other ecosystems do, and where the gap is.
2. [Architectures](architectures.md): three options, compared, with a recommendation.
3. [Design](design.md): how components, collections and the editor work in the prototypes.
4. [Roadmap](roadmap.md): what the prototypes leave out, the order to build it in, and the risks.

## The short version

**Your observation holds, with one correction.** Laravel for Rust has no mature CMS and nothing like Astro.
It does have a crowd of admin panels, though: at least six have shipped since the beta three weeks ago, and
the Filament team is building an official one. Another admin panel would compete with all of them.

**The gap is typed components that people edit on the page.** None of the panels examined advertises that.
Make it the product, and keep the admin small.

**Build [architecture A](architectures.md#a-native-package) first:** a package inside a Laravel for Rust app,
with content in the app's database. It is the only option that delivers all four features with one language,
one process and one component definition. Static export (B) and a JSON API for Astro (C) run on the same core,
so they can follow as output modes instead of being separate products.

## How two of the requested features were read

- **"Content based collection"**: the collection is declared in code, and its *entries* are edited in the admin.
  Collections that people *define* in the admin are not in the prototypes. See
  [rejected for now](architectures.md#considered-and-not-prototyped).
- **"Integrated build mode"**: an edit mode of the real site, where people assemble a page from components and
  change only the settings each component declares. Separately, architecture B has a build command that writes
  static files.
