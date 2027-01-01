# Halogen Redirects for Laravel Go

Keep every old address of your website working, from your [Halogen](https://halogenhq.dev) panel. A renamed record keeps its old address, and you add redirects by hand.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-redirects/go
```

Say who manages the redirects:

```go
func (u User) CanManageRedirects() bool { return u.IsEditor }
```

Add `CanViewRedirects() bool` to let more people see the list without changing it. Without it, whoever manages the list sees it.

Say where your website serves a record, for each model whose address follows a column:

```go
func (Post) LinkColumn() string { return "slug" }

func (Post) Link(_ context.Context, slug string) (string, error) {
	return "/blog/" + slug, nil
}
```

Return an empty string for a record that has no page, such as a draft. A whole URL works too, and counts from its path on.

Add the plugin to the panel, in `admin/panel.go`:

```go
import redirects "github.com/halogenhq/halogen-redirects/go"

halogen.NewPanel("admin", policies.ViewPanel).
	Plugins(redirects.New[models.User]().Owner[models.Post]().MissingPages())
```

Then run `migrate`, which creates the `halogen_redirects` and `halogen_missing_pages` tables. The plugin adds its middleware to your application.

## How an old address is answered

- The plugin looks only at what your website answers with a 404, so a page always wins over a redirect of its address. If your website has a route that answers every address with a 200, no redirect is ever used.
- It finds an address with or without a trailing slash, and however its letters are encoded. Upper and lower case differ.
- The visitor's query string goes along. An address that you redirect to may have one of its own, and the visitor's comes after it.
- The answer is a 301, or a 302 for a temporary redirect. It carries `Cache-Control: no-cache`, so a page that comes back is seen at once.
- An address that leads to itself or in a circle gets your website's 404. The form refuses to save one.
- The panel's own addresses are never redirected.

## A whole section

End an address in `/*` to redirect everything under it. With `/blog/*` leading to `/news/*`, `/blog/2026/rust` leads to `/news/2026/rust`, and `/blog` to `/news`. Leave the `*` out of the second address to lead the whole section to one page. That page may be in the section itself, as when `/blog/*` leads to `/blog`, as long as your website answers it.

A redirect of the address itself wins, then the nearest section.

## Renamed records

- Each old address leads straight to the latest one, so a visitor takes one redirect however often the record was renamed.
- When a record takes an old address, its page answers there again and the redirect goes.
- A redirect of an old address that somebody added by hand stays as they set it. One that leads to a renamed record follows it to the latest address.
- A deleted record's old addresses go with it.
- The plugin hears each `model.Update`, `model.Save` and `model.Delete`, in the panel or in your own code. An update of a whole query fires no model events, so it keeps nothing.

`redirects.Of(ctx, &post)` gives the redirects that a record keeps, to show them on a page of your own.

## Missing pages

With `MissingPages()`, the panel lists the addresses that visitors asked for and that have no page, the most wanted first, and the page that links to each. Add a redirect from a row, lead several rows to one address, or ignore a row that needs none.

- It is off by default, since every visit to a missing page then writes to your database.
- A minute counts at most 300 visits and adds at most 10 addresses. The table holds 10,000. When it is full, the address that was asked for least goes first, and one that your own website links to goes last. If you ignored them all, it takes no more.
- `halogen:prune` deletes what nobody asked for in 30 days. Ignored rows stay.
- Addresses that scanners try are left out: `/wp-*`, `*.php`, `*/.*` and `/api/*`. `IgnoredPaths(..)` replaces the list.
- The plugin keeps the path and the page that linked to it, both without their query strings. It keeps no IP address and no user.

## Settings

| Setter | What it does |
|---|---|
| `Owner[models.Post]()` | Keeps the old addresses of a model's records |
| `ExternalOrigins("https://shop.example")` | Lets a redirect lead to another website, named by its scheme and host |
| `MissingPages()` | Lists the addresses that visitors missed |
| `IgnoredPaths("/feed/*")` | Leaves addresses out of the missing pages |
| `Cluster(..)` | Files the pages in one of your clusters |
| `NavigationGroup(..)` | Files the pages in a group of your sidebar |
| `AcrossTenants()` | Takes one list for every tenant |

## Several panels

Your website has one list of redirects, and every panel that has the plugin shows it. Give each of them the same `Owner`, `ExternalOrigins`, `MissingPages` and `IgnoredPaths`, or the application doesn't start. The cluster and the group may differ.

## Tenants

The redirects are one list for your whole website. On a panel that has tenants, add `AcrossTenants()`, and let only your own staff see the page. Without it, the panel doesn't start.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

```json
{
    "Check a link": "Comprobar un enlace"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- There are no regular expressions. A `*` stands at the end of an address, after a slash.
- The list has no import or export.
- A redirect to another website needs its address in `ExternalOrigins`.

## Compatibility

The plugin has the version of the Halogen that it needs.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
