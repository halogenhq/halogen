# Halogen Redirects for Laravel PHP

Keep every old address of your website working, from your [Halogen](https://halogenhq.dev) panel. A renamed record keeps its old address, and you add redirects by hand.

## Install

You need Halogen at the same version.

```shell
composer require halogen/redirects
```

Say who manages the redirects, in a service provider:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('manageRedirects', fn (User $user): bool => $user->is_editor);
}
```

Nobody sees the pages until you define it. Define `viewRedirects` too to let more people see the list without changing it. Without it, whoever manages the list sees it.

Say where your website serves a record, for each model whose address follows a column:

```php
use Halogen\Redirects\HasLink;

final class Post extends Model implements HasLink
{
    public function linkColumn(): string
    {
        return 'slug';
    }

    public function link(string $value): string
    {
        return "/blog/{$value}";
    }
}
```

Return `null` for a record that has no page, such as a draft. A whole URL works too, such as `route('posts.show', $value)`, and counts from its path on.

Add the plugin to the panel, in its provider:

```php
use Halogen\Redirects\Redirects;

return Panel::make('admin')
    ->plugins([Redirects::make()->owner(Post::class)->missingPages()]);
```

Append the middleware that answers the old addresses, in `bootstrap/app.php`:

```php
use Halogen\Redirects\AnswerOldLinks;

->withMiddleware(function (Middleware $middleware): void {
    $middleware->append(AnswerOldLinks::class);
})
```

The list says so until it's there. Then run `php artisan migrate`, which creates the `halogen_redirects` and `halogen_missing_pages` tables.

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
- A deleted record's old addresses go with it. A record in the trash keeps them until it's deleted for good.
- The plugin hears each save of a model, in the panel or in your own code. An update of a whole query fires no model events, so it keeps nothing.

`Redirect::of($post)` gives the redirects that a record keeps, to show them on a page of your own.

## Missing pages

With `missingPages()`, the panel lists the addresses that visitors asked for and that have no page, the most wanted first, and the page that links to each. Add a redirect from a row, lead several rows to one address, or ignore a row that needs none.

- It is off by default, since every visit to a missing page then writes to your database.
- A minute counts at most 300 visits and adds at most 10 addresses. The table holds 10,000. When it is full, the address that was asked for least goes first, and one that your own website links to goes last. If you ignored them all, it takes no more.
- `halogen:prune` deletes what nobody asked for in 30 days. Ignored rows stay.
- Addresses that scanners try are left out: `/wp-*`, `*.php`, `*/.*` and `/api/*`. `ignoredPaths([..])` replaces the list.
- The plugin keeps the path and the page that linked to it, both without their query strings. It keeps no IP address and no user.

## Settings

| Setter | What it does |
|---|---|
| `owner(Post::class)` | Keeps the old addresses of a model's records |
| `externalOrigins(['https://shop.example'])` | Lets a redirect lead to another website, named by its scheme and host |
| `missingPages()` | Lists the addresses that visitors missed |
| `ignoredPaths(['/feed/*'])` | Leaves addresses out of the missing pages |
| `cluster(WebsiteCluster::class)` | Files the pages in one of your clusters |
| `navigationGroup('Website')` | Files the pages in a group of your sidebar |
| `acrossTenants()` | Takes one list for every tenant |

## Several panels

Your website has one list of redirects, and every panel that has the plugin shows it. Give each of them the same `owner()`, `externalOrigins()`, `missingPages()` and `ignoredPaths()`, or the application doesn't start. The cluster and the group may differ.

## Tenants

The redirects are one list for your whole website. On a panel that has tenants, add `acrossTenants()`, and let only your own staff see the page. Without it, the panel doesn't start.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

```json
{
    "Check a link": "Comprobar un enlace"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- There are no regular expressions. A `*` stands at the end of an address, after a slash.
- The list has no import or export.
- A redirect to another website needs its address in `externalOrigins()`.

## Compatibility

The plugin has the version of the Halogen that it needs.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE)
