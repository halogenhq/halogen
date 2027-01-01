# halogen/headline-notice

A [Halogen](https://github.com/halogenhq/halogen) plugin for a magazine whose posts keep their old links. A writer who edits a post reads under its heading that a better headline breaks no link, with the old links that still lead to the post. The editors get a link to the website's Search Console property in the sidebar.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin package that builds on another, [Redirects](../../../../../plugins/redirects/php/README.md). It isn't on Packagist. To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

The banner is a custom element, a plain ES module in `dist` that the package embeds. Every renderer hosts it, and your application builds nothing.

## Installation

The Forge takes the package from its path, in `composer.json`:

```json
{
    "repositories": [
        {
            "type": "path",
            "url": "plugins/headline-notice",
            "options": { "reference": "none", "versions": { "halogen/headline-notice": "dev-main" } }
        }
    ],
    "require": {
        "halogen/headline-notice": "dev-main"
    }
}
```

Add it beside the Redirects plugin, and name the resource of your posts:

```php
use Halogen\HeadlineNotice\HeadlineNotice;
use Halogen\Redirects\Redirects;

$panel->plugins([
    Redirects::make()->owner(Post::class),
    HeadlineNotice::make(PostResource::class)->navigationGroup('Administration'),
]);
```

`navigationGroup()` puts the link to Search Console in a group of your sidebar. Whoever may add a redirect sees it.

## Configuration

| Variable | Default | What it sets |
|---|---|---|
| `HEADLINE_NOTICE_POST_PATH` | `/read/` | The path that the banner names, where your website serves a post |
| `HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

`php artisan vendor:publish --tag=headline-notice-config` writes them to `config/headline-notice.php`.

## License

MIT.
