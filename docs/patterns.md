# Framework patterns (draft)

How SurfaceKit should be put together: what Laravel and Inertia provide, routing, configuration, plugins, build mode,
agents and the admin. Each section compares how others do it, then makes one choice.

**How far to trust this.** Statements about other products were read in their published packages
([versions](#sources)), unless marked *reported*. **Proved** means that a test in
[`example/patterns`](../example/patterns) shows it on Laravel for Rust 0.5.0. The rest is a proposal.

1. [The decisions](#1-the-decisions)
2. [The model: code declares, content fills](#2-the-model-code-declares-content-fills)
3. [What we build on: Laravel for Rust and Inertia](#3-what-we-build-on-laravel-for-rust-and-inertia)
4. [Routing](#4-routing)
5. [From configuration to a working system](#5-from-configuration-to-a-working-system)
6. [Plugins](#6-plugins)
7. [What to take from Next.js and Astro](#7-what-to-take-from-nextjs-and-astro)
8. [Build mode](#8-build-mode)
9. [Agents](#9-agents)
10. [The admin](#10-the-admin)
11. [UI primitives and theme](#11-ui-primitives-and-theme)
12. [What a project looks like](#12-what-a-project-looks-like)
13. [Order of work](#13-order-of-work)
14. [Not settled](#14-not-settled)

## 1. The decisions

| Question | Choice | Closest to | Instead of |
|---|---|---|---|
| File-based routing? | **Yes, for the site's own pages.** App routes stay explicit, and content gets every URL that is left | Topcoat, Astro | Files for everything (Next.js) |
| Where is the schema? | In Rust structs | Payload, Keystone | In the database (EmDash, Directus) |
| How does config become a system? | It is built once at boot into a checked, read-only **blueprint**. Everything else is derived from that | Payload's sanitize step, Astro's manifest | Each feature reading the config itself |
| How do plugins work? | They **add** through typed extension points, in two phases | Astro, Sanity | Rewriting the whole config (Payload) |
| What is build mode? | Editing *content* on the real page, within what components declare | Puck, EmDash | Editing source code in the browser |
| How do agents take part? | Through the same operations and rules as people | Payload 4's MCP plugin, which checks the user's access | A separate agent API |
| Whose admin? | **Our own**, for content only | Payload | An adapter on a general admin panel |
| What is the admin made with? | Inertia and React, shipped ready-built. Visitors get plain HTML | Halogen | Server HTML with hand-made scripts, or a separate API |
| Core or framework first? | The core doesn't know about Laravel | Payload 4 | Payload 3, tied to Next.js |

## 2. The model: code declares, content fills

A site has two kinds of change, and mixing them is what makes most builders fragile.

| | Structure | Content |
|---|---|---|
| What | Components, their settings, collections, page files, theme options | Pages, entries, setting values, media |
| Lives in | Rust files, in Git | The database |
| Changed by | Developers and coding agents | Editors and content agents |
| Checked by | The compiler, tests, `surface:check` | The declared types, and the actor's permissions |
| Goes live by | Deploying | Publishing |
| Taken back by | Git | Undo and versions |

The **blueprint** connects the two. It is the list of everything the code declares, as plain data.

```mermaid
flowchart LR
  Code[Rust declarations] --> Blueprint
  Plugins --> Blueprint
  Blueprint --> Admin[Admin forms]
  Blueprint --> Build[Build mode]
  Blueprint --> Tools[CLI and agent tools]
  Blueprint --> Types[JSON API and TypeScript types]
  Admin --> Ops[Operations]
  Build --> Ops
  Tools --> Ops
  Ops --> Content[(Content)]
```

This is what gives people and agents the same structure to work in. Everyone reads one blueprint, and everyone
changes content through one set of operations.

## 3. What we build on: Laravel for Rust and Inertia

Laravel for Rust covers most of the *backend* of a CMS. Inertia covers how the admin's screens talk to that
backend. Neither has anything for the part that makes SurfaceKit different: components, page building and versions of
content.

### What Laravel for Rust gives us

From its bundled documentation:

| | Need | What Laravel has | What we add |
|---|---|---|---|
| **Use as it is** | Users and login | Sessions, password reset, Google, GitHub and Microsoft login | Nothing. The app owns its login page |
| | Permissions | Policies | The content abilities: view, edit, publish, manage |
| | Security basics | CSRF protection, encryption, rate limits, signed URLs | Signed links for previews |
| | Data | Typed models, JSON columns, migrations, transactions | Our tables |
| | Work after a save | Events and queued jobs that wait for the commit | Our events |
| | Page metadata | Titles, Open Graph, structured data | Filling it from content |
| | Shipping a package | Views, assets, migrations, commands and translations inside the crate | – |
| | Tests | A full test client, with fakes | – |
| **Goes halfway** | Media | Local and S3 storage, temporary links, upload checks | Image sizes, alt texts, "where is this used?" |
| | Search | Database, Meilisearch, Typesense, Turbopuffer, search by meaning | An index built from entries. Laravel indexes models |
| | Review and scheduling | Scheduler, and workflows that wait for days or for a person | The review process itself |
| | Languages | Interface texts and the visitor's language | Translated *content* |
| | Validation | Many rules, translated messages | The link from component settings to those rules |
| | Cache | Stores, locks, refresh in the background | Knowing which pages to clear |
| | Agents | An AI SDK with tools and approvals; `AGENTS.md` in new apps | An MCP server. The documentation describes none |
| **Not there** | The product | – | Blueprint, components, operations and undo, versions, build mode, page files, islands, static export |

**The rule: if Laravel has it, SurfaceKit uses it and doesn't wrap it.** A developer who knows Laravel then already knows
half of SurfaceKit.

### How it shapes the design

| Laravel for Rust says | So SurfaceKit |
|---|---|
| Providers register first, then everything boots | Collects while registering, and checks the blueprint at boot. **Proved** |
| A package can offer its own builder to other packages | Has `app.surface()` as the door for [plugins](#6-plugins). **Proved** |
| Attributes are found only in declared modules | Does the same for components, and checks for forgotten files |
| Packages are installed explicitly | Doesn't pick up plugins by itself |
| A package can't register a login guard | Uses the app's users, and never has its own user table |
| New apps come with React, TypeScript, Tailwind and Inertia | Builds the admin with the same tools |
| Minor versions break APIs | Keeps its [core free of Laravel](#why-the-core-must-not-know-laravel) |

### What Inertia gives us

Inertia connects a server route to a React page. The server sends the data for a screen, and the browser shows it.
There is no API to design and no second set of routes. It fits one of our three surfaces very well, and another one
not at all.

| Surface | Made with | Why |
|---|---|---|
| **Pages for visitors** | HTML from Rust, plus islands | With Inertia, a visitor gets an empty page until JavaScript has run. Avoiding that needs a Node server beside the Rust binary |
| **The admin** | **Inertia and React** | It's an application: lists, forms, media, rich text, dragging |
| **The app's own pages** | Whatever the app uses | Inertia by default. SurfaceKit doesn't interfere |

For the admin, there were three ways:

| Approach | Used by | Good | Bad |
|---|---|---|---|
| HTML from the server, with scripts | The prototypes | Smallest, no build step | Rich text, dragging and media each become a hand-made script |
| Browser application with its own API | EmDash | Can do anything | Every screen needs an endpoint, loading states and its own cache |
| **Inertia** | Halogen | React's editors and widgets, while routes, permissions and data stay in Rust | SurfaceKit's own developers need Node |

What we would otherwise have to build for the admin:

| Inertia feature | Used for |
|---|---|
| Props from the server | Forms generated from the blueprint. **Proved**: a plugin's new collection needs no new screen |
| Form errors, sent back to the field | Refused settings |
| Deferred props | The page appears first, version history follows |
| Infinite scroll | Media and long collections |
| **Live props** | A draft updates while an agent or a colleague works on it. Needs Laravel's WebSocket server; without it, polling |
| Asset version | Open admin tabs reload after a deploy |
| Encrypted history | Nobody can go "back" into the admin after logout |

### Where Inertia stops

- **The page in build mode is not Inertia.** It's the real public page in a frame. Only the panels around it are React.
- **Edits are operations, not page visits.** Typing sends small JSON requests. Inertia loads the screen, and
  [operations](#every-edit-is-an-operation) change the content.
- **Live validation doesn't fit directly.** Laravel's version expects one Rust type for each form, and our form endpoint
  serves every component. The dry run of an operation does the same job.
- **Links from the app's Inertia pages to content pages would break.** Inertia shows a page that isn't its own
  in an error dialog. The content route therefore tells it to load the page in full. **Proved.**

### How it ships

SurfaceKit's crate contains the finished admin files, so **a site needs neither Node nor React**. The admin has its own
Inertia setup and page shell. **Proved**: an app with its own Inertia setup runs beside it, and the app's shared
data doesn't end up in the admin. The test uses a stand-in file for the React bundle, which doesn't exist yet.

Two things to decide early:

- **Controls from plugins are custom elements**, a browser standard. A plugin then doesn't have to match our React version
  or rebuild our files. Halogen offers the same.
- **Set a size limit.** Halogen's React crate has 13 MB of JavaScript in more than 2,300 files. All of that ends up
  in the crate that a site has to download and compile.

## 4. Routing

### How others do it

| Approach | Used by | Good | Bad |
|---|---|---|---|
| Explicit list in code | Laravel, Laravel for Rust | Easy to search; any rule is possible | A content site repeats itself: file, handler, route |
| Files, found by a build step | Next.js, Astro, TanStack Router and Laravel Folio (*both reported*) | The structure is visible; no registration | Needs code generation and a naming language: `[slug]`, `(group)`, `@slot`, `(.)` |
| Modules, found by attributes | Topcoat | Like files, but plain Rust; links can be type-checked | A forgotten `mod` line hides a page |
| From content | Payload's catch-all admin page, WordPress | Editors create URLs without a deploy | Code can't check links |

Next.js gets one important thing right: a folder isn't public until it contains a `page` or `route` file, so
helpers can sit beside pages. Its cost is the naming language, which has grown with every feature. Astro shows
that explicit priority rules matter as soon as two sources can answer one URL.

### The choice: three sources, one order

1. **Application routes**, explicit in `src/routes/web.rs`: logins, dashboards, APIs.
2. **Page files** in `src/site/pages/`: pages that a developer designs, such as a blog index.
3. **Content pages**, made by editors: every URL that is left, through the app's fallback route.

```text
src/site/pages/mod.rs          /
src/site/pages/about_us.rs     /about-us
src/site/pages/blog/mod.rs     /blog
src/site/pages/blog/slug.rs    /blog/{slug}     (the file says param!(slug))
```

- **Code always wins over content.** **Proved**, together with files in `public/`, which also win. Because it's
  the fallback, no order of registration can break this.
- **Two code routes for one URL stop the boot.** Laravel for Rust already does this and names both. Tried with
  an app route and a page file.
- **A page file needs its `mod` line, and the build checks that.** Rust skips an undeclared file without a word.
  **Proved**: a build script stops with
  ``src/site/pages/pricing.rs is not part of the site. Add `mod pricing;` to src/site/pages/mod.rs.``
- **When an editor picks a URL that code already uses, saving should fail** and name the file. The blueprint has
  the list, so this is a lookup. Not built.

**Why not generate the `mod` lines?** It works, but `cargo fmt` then skips those files: in the experiment it left a
badly formatted page untouched. One checked line per file is cheaper than losing standard tools. The scaffolding
command writes it anyway.

**Why not copy `[slug].rs`?** That isn't a valid Rust module name. The marker inside the file does the same job.

**The cost:** three places a URL can come from. `surface:map` therefore has to list all of them, with their files.

## 5. From configuration to a working system

### What Payload really does

A Payload config looks like settings, but it is closer to a program's input. In 3.97, `buildConfig` does this:

1. Sorts the plugins by `order` and runs each one. Each receives the whole config and returns a new one.
2. **Sanitizes** the result: fills in defaults, rejects duplicate slugs, and adds what the features imply. Turning
   on drafts adds fields; turning on uploads adds endpoints. It also adds its own collections, such as locks,
   preferences and jobs.
3. Hands over an object in which nothing is implied any more.

Everything then *interprets* that object:

| Part | How it uses the config |
|---|---|
| REST API | One catch-all route. It finds the collection in the first path segment, then matches its endpoints |
| Admin | One catch-all page. `/collections/posts` is looked up in the config |
| Database | Fields become tables. In development it pushes changes directly, in production it uses migrations |
| Types | Config → JSON Schema → a generated TypeScript file |
| Custom admin components | Named by *text path*, because the config must load without UI code. A generated import map turns the text into imports |

Every write goes through one pipeline: access, field hooks, validation, collection hooks, save, version, then the
"after" hooks. The whole pipeline runs inside a transaction.

**That is Payload's real strength**: not the config format, but the step that makes everything explicit, and one
pipeline that nothing can go around.

### The alternatives

| Schema lives in | Used by | Good | Bad for us |
|---|---|---|---|
| Code | Payload, Keystone, Sanity, Keystatic, Tina | Reviewed, typed, versioned with the code | Changing it needs a deploy |
| Database | EmDash, Directus | Changed in the admin at once | Rust has no types for it, and environments drift apart |
| Files with data (JSON, YAML) | Strapi, WordPress `block.json`, Statamic (*last two reported*) | Tools and admins can write them | Types must be generated |

### The choice

**Rust structs, built into a blueprint in fixed phases:**

| Phase | What happens |
|---|---|
| 1. Collect | Find the declarations of the site. No central list to keep up to date |
| 2. Declare | Every plugin adds its own components and collections |
| 3. Extend | Every plugin sees all of them, and can add to them |
| 4. Check | Duplicates, missing plugins, impossible settings. A mistake stops the boot and names both files |
| 5. Freeze | Read-only from here on |

**Proved**, except that the check covers only duplicates and missing plugins so far.

Rust removes two of Payload's moving parts. The struct *is* the type, so the Rust side needs no generated types. And
a component's renderer is an ordinary function, so there is no import map. Generated types remain only for
TypeScript frontends.

### Storing it

*This part is judgement; it hasn't been tested with a large site.*

- **Entries and pages are JSON documents, in one table, with a second table for versions.** Payload and EmDash
  create real tables, which makes every new setting a database migration. With documents, a new setting is only a
  new default, and a version is just a copy.
- **Fields you filter by are declared**, and get a database index. **References get their own table**, which also
  answers "where is this image used?" before someone deletes it.
- **Renames are declared in code** (`was = "title"`) and run as content migrations. Today a rename loses data at the
  next edit; see [design](design.md#when-the-code-changes-but-the-content-doesnt).
- **App data stays in Laravel models.** Orders, stock and users need constraints and joins, so they don't belong in
  a content document. Components can read them.

### The pipeline

Authorize → fill defaults → validate → `before_save` hooks → validate again → save and add a version →
**commit** → `after_*` events.

The last two differ from Payload on purpose. There, "after" hooks run before the commit, so an email can go out for a
save that then fails. Laravel for Rust already holds events and queued jobs until the commit, so using its events
gives the safe order for free.

## 6. Plugins

### How others do it

| | A plugin is | It can | When two plugins clash |
|---|---|---|---|
| **Payload** | A function from config to config | Change anything | Duplicate slugs are refused. For the rest, the last one wins silently. Order is a number |
| **Astro** | Named hooks that receive *specific functions*, such as `injectRoute` | Only what the hook offers | Routes follow the priority rules. The rest wasn't checked |
| **Sanity** | An object with parts, and a reducer per part | Change one part at a time | The order in each part |
| **Strapi** | A module with `register`, `bootstrap`, `destroy` | Reach into a global object | Not checked |
| **EmDash** | Hooks plus declared permissions, such as `content:write` | What it declared, if sandboxed | Not checked |
| **Filament** (*reported*) | An object with `register` and `boot` for a panel | What the panel offers | Not checked |

Payload's model is the easiest to start with, and the hardest to combine. Its own plugins copy hook arrays by hand
and check whether a field already exists. A plugin can't know whether another one runs later and undoes its work.

### The choice: plugins add, they never rewrite

A plugin is an ordinary Laravel package. Its service provider adds it:

```rust
impl ServiceProvider for SeoProvider {
    fn register(&self, app: &mut Registrar) {
        app.surface().plugin(&SeoPlugin);
    }
}

impl Plugin for SeoPlugin {
    fn id(&self) -> &'static str { "seo" }

    fn extend(&self, draft: &mut Draft) {
        draft.extension::<Seo>(|_collection| true);
    }
}
```

- **The order of plugins doesn't matter.** Everyone declares before anyone extends. **Proved**: an SEO plugin
  reaches the collection of a shop plugin that it has never heard of, whichever comes first.
- **A plugin's fields stay the plugin's.** A crate can't add a field to somebody else's struct. So `Seo` is a struct
  of its own, stored in the entry under `extensions.seo`, and read as a `Seo`. Two plugins can both have a `title`.
  **Proved.** Removing the plugin leaves the entry valid.
- **A clash is an error that names both sides**, and never a silent win. **Proved** for duplicate collections.
- **Installing is explicit.** An experiment shows why: when a plugin crate is only listed in `Cargo.toml`, the
  compiler drops it, and its declarations are gone without a warning.

| Extension point | Example |
|---|---|
| Components, collections, page sections | A shop's products and its product grid |
| Fields on other collections | SEO, translations |
| Controls | A color picker, a map |
| Hooks in the pipeline | Fill in a slug, refuse a save |
| Events after the commit | Update a search index |
| Admin screens and page panels | An SEO score beside the page |
| Checks for `surface:check` | "Every page needs a description" |
| Tools for agents | "Find products" |

**What this gives up:** a plugin can't change another plugin's internals. When it needs to, the right answer is
a new extension point, which then exists for everybody.

**Be honest about safety:** a Rust plugin is native code, and it can do everything the app can. EmDash's permission
list means something because its sandboxed plugins run isolated, with limits on time and memory. Printing a permission
list for native code would suggest a protection that isn't there. If a marketplace of untrusted plugins becomes a
goal, WebAssembly is the way, and these narrow extension points are what make that possible later.

## 7. What to take from Next.js and Astro

### Next.js 16

| Idea | Take it? |
|---|---|
| Layouts nest along the folders | **Yes.** A `layout` in a pages folder wraps everything below it |
| Files beside a page aren't public | **Yes**, comes with modules |
| `loading`, `error`, `not-found` files | Only `error` and `not_found`. Pages come from the server complete, so there is nothing to load |
| React components on the server and in the browser | **No.** It needs a bundler that understands both. Plain HTML with [islands](design.md#islands) covers a content site |
| `use cache` with tags that you clear by hand | The goal, but **not by hand**. See below |
| Documentation inside the package, for agents | **Yes.** See [agents](#9-agents) |

### Astro 7

| Idea | Take it? |
|---|---|
| Pages without JavaScript, plus islands | **Yes**, already in the prototypes |
| Content collections with a schema | **Yes**, plus an admin to edit them |
| Loaders: content from any source | **Later.** `Store` is the place for it |
| Integration hooks with limited functions | **Yes.** This is the model for our [plugins](#6-plugins) |
| One serialized manifest that the server runs from | **Yes.** This is the blueprint |
| Skipping unchanged pages in a build | **Yes**, for static export, from the same records as the cache |
| `.astro` file format | **No.** A compiler and editor support for a new language is a project of its own |

### Caching without tags

In Next.js, you tag what you read and clear the tag after a change. Payload projects do that in hooks they write
themselves. A forgotten tag means an old page that nobody can explain.

Components in SurfaceKit read content through `cx`, so **the render can record what it read**. **Proved.** Publishing a post
can then clear exactly the pages that showed posts, and a static build can skip the others.

Two limits. Data that a component reads directly from a model isn't recorded, so it must be declared, or the page isn't
cached. And Laravel for Rust's cache has no tags in its documentation, so the list of what each page read needs its own
storage.

## 8. Build mode

### How others do it

| Approach | Used by | An edit changes | Good | Bad |
|---|---|---|---|---|
| Form beside a preview | Payload live preview | Content | Works with any frontend | You look for the field that belongs to what you see |
| Click and type on the page | EmDash, CloudCannon (*reported*) | Content | Direct | Says nothing about options and layout |
| Assemble registered components | Puck, Builder.io (*reported*) | A JSON tree | Everything stays within the design | Someone must describe each component a second time |
| Edit the source code visually | Onlook (*reported*) | Source files | No limits | No limits: every edit needs review and a deploy |

### The choice: the third, with the second on top

SurfaceKit doesn't have the third approach's weakness. In Puck, you describe a component's fields next to the component.
In Rust, **the settings struct is the description**, so there is nothing to keep in step.

An editor can do four things, and the component's author controls each:

| Action | What the developer declares |
|---|---|
| **Write** on the page | Which texts are open for typing |
| **Set** options in the panel | The settings. Style is a choice such as `Tone`, never free CSS |
| **Arrange** blocks | Which components a page or a slot accepts, and how many |
| **Reuse** sections | Which sections exist, and whether a copy stays linked |

```rust
#[component(label = "Hero")]                      // proposed; the prototypes use macros with the same content
pub struct Hero {
    #[setting(on_page, max = 80)]
    pub heading: String,
    #[setting(default = Tone::Accent)]
    pub tone: Tone,
    #[setting(who = Designer)]                    // others see it, but can't change it
    pub background: Option<Image>,
    #[slot(accepts = [Button], max = 2)]
    pub actions: Blocks,
}
```

### Every edit is an operation

```json
{ "op": "set", "block": "a", "settings": { "tone": "muted" } }
```

Insert, set, move, remove, publish: that is the complete list. The browser, the API and agents all send these to one
function. **Proved** (move isn't built):

- The same rules apply to everybody.
- Each change records who made it.
- Each change to a draft returns the operation that takes it back, so undo works for everything, including an agent's work.

### When a setting isn't enough

An editor will want something that no setting offers. That is where builders add "custom CSS", and where the design
starts to fall apart. Build mode should offer **"ask for a change"** instead. It writes a task with the page, the
block, its current settings, a screenshot, and the component's file and line from the blueprint. A developer or a
coding agent then changes the *component*, and everybody gets the new setting.

In development the same information gives a link that opens the component in your editor.

### Speed

Content edits don't compile anything: the server renders one block again. Component edits do. Measured on 4 cores,
in the prototype:

| Change | Rebuild |
|---|---|
| Markup of a component in the site crate | 1.3 to 1.5 s |
| CSS compiled into the binary | 1.2 s |
| SurfaceKit itself | 4.1 s |
| The very first edit after a full build | 28 s, once |

So: keep the site in a small crate of its own, and serve CSS as a file instead of compiling it into a
string. Laravel's `embed!` reads files from disk in debug builds, so that needs no rebuild at all.
Replacing code in a running program (`subsecond`) is still an alpha and can't handle changed structs, and changed
settings are exactly that. Don't build on it yet.

## 9. Agents

### How others do it

| | What it gives agents |
|---|---|
| **Next.js** | Documentation of the installed version inside the package. A managed block in `AGENTS.md` that says to read it. A development server that agents can ask for errors, routes and logs. Error messages that list the possible fixes |
| **Laravel for Rust** | `AGENTS.md`, eight skills and bundled documentation in every new app |
| **Payload 4 beta** | A skill in the package, a rewritten MCP plugin, and instructions per collection that editors can write in the admin |
| **EmDash** | About 80 MCP tools, including ones that create and delete collections |
| **Puck** | The same managed `AGENTS.md` text as Next.js |

In [Vercel's own test](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals), agents with a
documentation index in `AGENTS.md` passed every task. With skills they passed at most 79%, because they often didn't open
them. (*Reported; 19 tasks, all about Next.js.*)

### The choice: two kinds of agent, two sets of tools

| | Coding agent | Content agent |
|---|---|---|
| Changes | Structure: Rust files | Content, through operations |
| Works in | The repository | The running site, with a token |
| Gets | `AGENTS.md`, CLI, development MCP server | Content MCP server |
| Is stopped by | Compiler, tests, `surface:check`, code review | Declared types, permissions, review before publishing |
| Can't | Publish content | Change the schema |

**A content agent is an actor with fewer rights, not a separate way in.** By default it writes drafts, and a person
publishes. **Proved**, including refusals that say what to do next:

> there is no component `herro`; use one of: hero, latest_posts

**No tool for a content agent changes the schema.** That follows from keeping it in code. In EmDash, those
tools sit in the same server as the content tools.

**Few tools, not eighty.** `describe` (the blueprint), `read`, `apply` (a list of operations, with a dry run),
`preview` (HTML and a screenshot) and `request_review`. One `apply` is one step in the history, and one undo.

### The working loop, for people and agents

| Step | Command | What it does |
|---|---|---|
| Look | `surface:map` | Everything the site declares, with file and line. `--json` for tools |
| Make | `surface:make component pricing` | Creates the file and its `mod` line |
| Check | `surface:check` | Forgotten files, clashes, content that no longer fits, missing translations |
| See | `surface:render hero --settings '{…}'` | One component, as HTML or a picture, without a page |
| Hand over | – | Code goes to review, content goes to review |

`surface:map` and the check for forgotten files exist as functions in the proofs. The commands don't exist yet.

Also: ship SurfaceKit's documentation inside its crate, add a managed block to the app's `AGENTS.md`, and leave Laravel's
own instructions alone.

## 10. The admin

### How others do it

| Approach | Used by | Good | Bad for us |
|---|---|---|---|
| Derived from the content config | Payload, Sanity, Keystone | Fits content: drafts, versions, preview | Each brings a frontend stack of its own |
| General panel over database models | Filament, Halogen | Great for orders and users | Thinks in tables and forms, not in pages. Halogen's list of blocks is closed, so a site can't add its own |
| Adapter on somebody else's panel | – | Less to build | Drafts, build mode and permissions have to fit into another product's ideas |

### The choice: our own, for content and nothing else

Existing panels don't fit this philosophy. The admin is not a side product here: it is where the blueprint becomes
visible to the people who write.

| The admin owns | It doesn't do |
|---|---|
| Pages and entries, with drafts, versions, schedule and restore | Orders, invoices, support tickets |
| Media, and where it is used | Charts and reports |
| Site-wide content: menus, footer, theme options | A general table editor for any model |
| Review: what changed, who or which agent did it, publish or send back | Server settings |

For the right-hand column, a project can run Filament or Halogen next to it. They share the app's users and need no
integration.

**How it's built:**

- **Pages open in build mode, entries open in a form with a preview.** Both send the same operations.
- **Screens are Inertia pages in React,** with their data and permissions from Rust. See
  [what Inertia gives us](#what-inertia-gives-us).
- **Rich text uses an existing editor library.** EmDash uses Tiptap; writing one is years of work.
- **Users and permissions come from the app,** through Laravel's policies. SurfaceKit adds the content abilities:
  view, edit, publish, manage. The shared password in the prototypes goes away.
- **Changing the admin has three levels:** options on a declaration (label, group, help text), a custom control for a
  type, and a complete screen of your own. Payload allows replacing almost any part, and then has to keep all of them
  stable.

### Why the core must not know Laravel

Payload 3 was built into Next.js. Payload 4 (beta) puts routing, cookies and redirects behind adapters, and ships
a second adapter for TanStack Start. Laravel for Rust breaks its API in minor versions, so the same lesson applies here,
only sooner. Schema, blueprint, operations and rendering go into one crate without Laravel. Routes, storage, login
and commands go into another.

## 11. UI primitives and theme

| Approach | Used by | Good | Bad |
|---|---|---|---|
| Components from a package | Most libraries | Fixes arrive with an update | You can't change the inside |
| Components copied into your project | shadcn | You own them, and agents can read and change them | Fixes don't arrive |

**Use both, by size.** Small building blocks (`section`, `stack`, `button`, `image`) come from the crate, because
accessibility fixes must reach everybody. Whole sections (hero, pricing, FAQ) are copied in with
`surface:add pricing`, because every site changes them.

**The theme is a settings struct too.** Colors, spacing and type sizes are declared in code and come out as CSS
variables. What the developer opens up, an editor can change in the admin, with the same drafts and undo as everything else.

## 12. What a project looks like

```text
src/
  app.rs                  the Laravel application, with SurfaceKit's provider
  routes/web.rs           application routes, and the fallback to content
  models/                 application data
site/                     a crate of its own, so that edits compile fast
  src/
    pages/                a file per URL that a developer designs
    components/           what editors can place on a page
    collections/          what editors can create entries of
    theme.rs              what editors can change everywhere
    layout.rs
  assets/
```

The provider in `app.rs` names the `site` crate. Without that one mention, the compiler would drop it, as it does with
[plugins](#the-choice-plugins-add-they-never-rewrite).

One rule decides where something goes: **if an editor can see it, it belongs in `site/`.**

## 13. Order of work

1. **Core:** blueprint, component and collection macros with slots and lists, operations, declared renames.
   Without Laravel.
2. **Site structure:** page files, layouts, the content fallback, `surface:map`, `surface:make`, `surface:check`.
3. **Team:** app users and policies, versions, history, undo, review.
4. **Admin and build mode:** the Inertia application, media, rich text, references, arrange, sections.
5. **Agents:** `AGENTS.md` and bundled documentation, then the content MCP server.
6. **Plugins:** SEO and redirects first, built only on the public extension points. If they need a private door, the
   design is wrong.
7. **Speed:** the cache from recorded reads, then static export with the same records, and the
   JSON API with TypeScript types, if users ask for them.

Steps 1 and 2 decide the API that every site depends on. Build one real site on them before step 3.

## 14. Not settled

| Question | Current answer | What would decide it |
|---|---|---|
| Documents or a table per collection? | Documents | A test with 100,000 entries, filters and references |
| Is one `apply` tool enough for agents? | Yes | A comparison with separate tools, on real tasks |
| Do page files earn their place beside content pages? | Yes, for pages that show collections | The first real site |
| How are translations stored? | Open | Needs its own comparison. It touches settings, URLs and versions |
| Several people on one page at once? | The second save is refused, as now | Whether real teams run into it |
| The package name | `surfacekit` is taken on crates.io and npm | A decision before the first release |

## Sources

Read in the published packages: [payload](https://www.npmjs.com/package/payload) 3.97.0 and 4.0.0-beta.15 with its
Next.js, TanStack Start and MCP packages, [next](https://www.npmjs.com/package/next) 16.5.3,
[astro](https://www.npmjs.com/package/astro) 7.5.3, [emdash](https://www.npmjs.com/package/emdash) 1.8.0,
[sanity](https://www.npmjs.com/package/sanity) 7.1.0, [@strapi/core](https://www.npmjs.com/package/@strapi/core) 5.68.0,
[@directus/extensions-sdk](https://www.npmjs.com/package/@directus/extensions-sdk) 18.1.3,
[@inertiajs/core](https://www.npmjs.com/package/@inertiajs/core) 3.12.0,
[@puckeditor/core](https://www.npmjs.com/package/@puckeditor/core) 0.24.3,
[topcoat](https://crates.io/crates/topcoat) 0.12.1, [halogen](https://crates.io/crates/halogen) 0.6.0 and
[halogen-react](https://crates.io/crates/halogen-react) 0.6.2,
[subsecond](https://crates.io/crates/subsecond) 0.8.0-alpha.4 and
[laravel-rust](https://crates.io/crates/laravel-rust) 0.5.0 with its bundled documentation. Keystone, Keystatic and
TinaCMS were only looked at briefly.

*Reported*, from search results and not checked at the source:
[Onlook, Puck and Builder.io compared](https://www.subframe.com/tips/best-visual-editors-react-tailwind),
[CloudCannon with Astro](https://cloudcannon.com/documentation/guides/set-up-visual-editing/visually-edit-components),
[Filament's plugins](https://filamentphp.com/docs/5.x/plugins/panel-plugins.md). Payload's announcement of version 4 couldn't
be opened from here, so what is said about it comes from the beta package.
