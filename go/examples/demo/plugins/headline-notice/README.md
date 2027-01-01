# headline-notice

A [Halogen](https://github.com/halogenhq/halogen) plugin for a magazine whose posts keep their old links. A writer who edits a post reads under its heading that a better headline breaks no link, with the old links that still lead to the post. The editors get a link to the website's Search Console property in the sidebar.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin that builds on another, [Redirects](../../../../../plugins/redirects/go/README.md). To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

The banner is a custom element, a plain ES module in `dist` that the package embeds. Every renderer hosts it, and your application builds nothing.

## Installation

Add it beside the Redirects plugin, over the resource of your posts as the panel registers it. Their model implements `redirects.HasLink`:

```go
posts := Posts()
halogen.NewPanel("admin", policies.ViewPanel).
	Resources(posts).
	Plugins(
		redirects.New[models.User]().Owner[models.Post](),
		headlinenotice.New(posts).NavigationGroup(deskAdministration),
	)
```

`NavigationGroup` puts the link to Search Console in a group of your sidebar. Whoever manages the redirects sees it.

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `HEADLINE_NOTICE_POST_PATH` | `/read/` | The path that the banner names, where your website serves a post |
| `HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

## License

[MIT](LICENSE)
