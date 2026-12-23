# Design

This describes what the prototypes in [`example/`](../example/README.md) do. Names may change.

## One struct is the form, the validation and the content

```rust
settings! {
    pub struct Hero {
        "Heading" heading: String = "Hello".into(),
        "Tone" tone: Tone = Tone::Accent,
        "Show button" show_button: bool = true,
    }
}

impl Component for Hero {
    const KIND: &'static str = "hero";
    const LABEL: &'static str = "Hero";

    async fn render(&self, cx: &Cx<'_>) -> laravel::Result<Markup> {
        Ok(ui::section(self.tone, &html! { h1 { (cx.text("heading", &self.heading)) } }))
    }
}
```

The Rust type picks the control an editor sees:

| Type | Control |
|---|---|
| `String` | Text input |
| `Prose` | Multi-line text |
| `bool` | Checkbox |
| `u32` | Number |
| `Link` | Text; refuses `javascript:` and other unsafe targets |
| An enum made with `choice!` | List of its variants |

**Editors can change only what the struct declares.** An edit is parsed into the Rust type before it is saved,
so a value the type refuses gets an error and is never stored. There is no free-form styling: a designer
offers `Tone`, and editors choose from it.

`cx.text("heading", …)` marks a text that people may type into on the page. Visitors get the plain text.

### When the code changes but the content doesn't

| Change | What happens to stored content |
|---|---|
| Add a setting | Old blocks use its default |
| Remove a setting | Ignored, and dropped at the block's next edit |
| Rename a setting | Treated as remove and add: **the old value is lost at the next edit** |
| Change a type so that old values don't fit | Editors see the reason in the block; the public page and the build fail |
| Remove or rename a component | Its blocks are kept, shown as an error to editors, and **left out of the public page** |

A real release needs content migrations for renames. See the [roadmap](roadmap.md).

## Collections and pages

A collection is a settings struct with a slug (`impl Collection for Post`). Its entries have a form in the
admin, and a page of their own if it implements `render`. Components read entries with their types:

```rust
let posts = cx.entries::<Post>().await?;
```

`pages` is built in. A page is a title and a list of blocks, and a block is `{ id, kind, settings }`.

Components are registered by name in a `Registry`, not listed in one enum. Another crate can therefore ship
components for the same site.

## Drafts and publishing

Every save changes the draft. Publishing copies the draft to the public version. Each save carries the revision
it started from. If someone else saved in between, it fails with a conflict and overwrites nothing.

`Store` has four methods: `list`, `find`, `save` and `publish`. Everything else is the same whether content is
in a database or in files.

## The editor

The admin shows the real page in an iframe, which keeps the site's CSS and the admin's CSS apart. The two sides
talk with `postMessage`, and each checks the other's origin.

| Message | Direction | Meaning |
|---|---|---|
| `ready` | page → editor | The page has loaded |
| `select` | both | This block is selected |
| `edit` | page → editor | Someone typed into a text on the page |
| `replace` | editor → page | New HTML for one block |
| `reload` | editor → page | Blocks were added, moved or removed |

A page takes part by loading `bridge.js` and marking its HTML:

```html
<div data-sk-block="BLOCK_ID"><h1><span data-sk-field="heading">Hello</span></h1></div>
```

The marks and the script are added only for a logged-in editor (`?edit=true`), or in C for a valid preview token.
Because the contract is only HTML attributes and messages, the Astro frontend in C uses the same editor unchanged.

After a change, the server renders the one block again and the editor swaps it in. With Astro the frame reloads.

## Islands

Pages are plain HTML. A component that needs browser code names a script in `ISLAND`, which defines a custom
element. The script is added once, and only to pages that use the component. The demo home page is 2.7 KB of HTML
including its CSS and one island.

## Security in the prototypes

| Point | State |
|---|---|
| Admin login | One shared password from `SURFACE_PASSWORD`, limited to 5 tries a minute. Login is off when it's empty. |
| Text from editors | Escaped by the templates |
| Links | Only paths, fragments, `http(s)` and `mailto` |
| Slugs | Lowercase letters, digits and dashes, so they can't leave the content directory |
| Preview tokens (C) | Encrypted, valid for one hour. They sit in the frame's URL, so they can appear in access logs. |
| Content Security Policy | Islands and CSS are inline, so a strict policy needs nonces. Not built. |
