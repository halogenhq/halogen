# halogen-headline-notice

A [Halogen](https://github.com/halogenhq/halogen) plugin for a magazine whose posts keep their old links. A writer who edits a post reads under its heading that a better headline breaks no link, with the old links that still lead to the post. The editors get a link to the website's Search Console property in the sidebar.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin crate that builds on another, [Redirects](../../../../../plugins/redirects/rust/README.md). It isn't on crates.io. To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

The banner is a custom element, a plain ES module in `dist` that the crate embeds. Every renderer hosts it, and your application builds nothing.

## Installation

The Forge takes the crate from its path:

```toml
[dependencies]
halogen-headline-notice = { path = "plugins/headline-notice" }
```

Add it beside the Redirects plugin, and name the resource of your posts. Their model implements `HasLink`:

```rust
Panel::new(AdminPolicy::view_panel)
    .resource::<PostResource>()
    .plugin_with(Redirects::default().owner::<Post>())
    .plugin_with(HeadlineNotice::<PostResource>::default().navigation_group(Desk::Administration))
```

`navigation_group` puts the link to Search Console in a group of your sidebar. Whoever may add a redirect sees it.

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `HEADLINE_NOTICE_POST_PATH` | `/read/` | The path that the banner names, where your website serves a post |
| `HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

## License

[MIT](LICENSE)
