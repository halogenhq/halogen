# halogen/redirects

A [Halogen](https://github.com/halogenhq/halogen) plugin that keeps a renamed post's old link. When the end of a post's link changes, the plugin saves the old link as a redirect to the new one. Your website calls `Redirect::answer()` where it has no page, and the plugin gives it the redirect to answer with.

This is [The Forge](../../README.md)'s own plugin, and an example of a plugin package with a model. It isn't on Packagist. It has the ID, schema version, settings and components of [the Rust crate](../../../../../rust/examples/demo/plugins/redirects/README.md) and [the Go module](../../../../../go/examples/demo/plugins/redirects/README.md). To write yours, see [Building a plugin](../../../../../docs/plugins/build-a-plugin.md).

## What it adds

- A **Redirects** resource with its model, migration and policy. Each kept link holds the key of its post.
- **Check a link**, a page that tells you where a link leads. Paste the whole link or its path.
- A link to the website's Search Console property, for the editors.
- A banner on a post's edit page. It tells the writer that a rename breaks no link, and lists the old links that still lead to the post.
- A notice at the end of the sidebar, for the editors, with the number of redirects that lead nowhere. It downloads their list as a CSV file from `GET {panel}/redirects/broken-links`.
- An observer of your post model. It keeps a renamed post's old link, and answers 409 to a post whose link already leads elsewhere.

The custom elements are plain ES modules in `dist`, which the panel serves from the package. Every renderer hosts them, and your application builds nothing.

## Installation

The Forge takes the package from its path, in `composer.json`:

```json
{
    "repositories": [
        {
            "type": "path",
            "url": "plugins/redirects",
            "options": { "reference": "none", "versions": { "halogen/redirects": "dev-main" } }
        }
    ],
    "require": {
        "halogen/redirects": "dev-main"
    }
}
```

Laravel discovers its service provider. Name your post model in `config/redirects.php`:

```php
use App\Models\Post;

return [
    'post_model' => Post::class,
];
```

Say how the link of a post ends, on that model:

```php
use Halogen\Redirects\HasLink;

final class Post extends Model implements HasLink
{
    public function linkEnding(string $slug): string
    {
        return Publication::query()->whereKey($this->publication_id)->sole(['slug'])->slug."/{$slug}";
    }

    public static function linkEndings(): array
    {
        $links = [];
        foreach (Publication::query()->get(['id', 'slug']) as $publication) {
            foreach (self::query()->whereBelongsTo($publication)->get(['slug']) as $post) {
                $links[] = "{$publication->slug}/{$post->slug}";
            }
        }

        return $links;
    }
}
```

`linkEnding()` says what follows the post path in a post's link. The Forge serves a post at `/read/forge/a-headline`, so the ending holds the publication's slug too. `linkEndings()` lists the endings of all posts, which tells the plugin which redirects lead nowhere.

Say who keeps the links, on your user:

```php
use Halogen\Redirects\KeepsLinks;

class User extends Authenticatable implements KeepsLinks
{
    public function canKeepLinks(): bool
    {
        return $this->role->canEdit();
    }

    public function canReadLinks(): bool
    {
        return $this->role->canEdit() || $this->role === Role::Viewer;
    }
}
```

Then add the plugin to the panel, with the resource of the posts:

```php
use Halogen\Redirects\Redirects;

$panel->plugins([
    Redirects::make(PostResource::class)->cluster(WebsiteCluster::class),
]);
```

`cluster()` puts the redirects and **Check a link** in one of your clusters, and the Search Console link in that cluster's sidebar group. `navigationGroup('Administration')` puts all three in a sidebar group.

The plugin doesn't read your posts' titles. To show them in the list, add a column with `resourcesUsing()`, as The Forge does in `app/Providers/AdminPanelProvider.php`.

## Answer the old links

Laravel throws a `NotFoundHttpException` for an address without a route and for a post that isn't there. Call `answer()` from a render callback in `bootstrap/app.php`, which leaves out the paths of your panels:

```php
use Halogen\Redirects\Redirect;

->withExceptions(function (Exceptions $exceptions): void {
    $exceptions->render(fn (NotFoundHttpException $exception, Request $request): ?RedirectResponse => $request->isMethodCacheable() && ! $request->is('admin', 'admin/*', 'write', 'write/*')
        ? Redirect::answer($request)
        : null);
})
```

Without a redirect, `answer()` returns `null` and Laravel shows its 404 page.

- The redirect answers with its own status: 301, 302 or 308.
- The reader's query string goes along. If the redirect's address has a query string, the reader's comes after it.
- The plugin finds an old link with or without its trailing slash, and however its letters are encoded.
- A page of your website wins, since you ask the plugin only where you have none.
- A redirect that leads to itself, in a circle or to another website isn't followed.

## Constrain the posts' keys

The plugin doesn't know your posts table, so its migration leaves `post_id` without a foreign key. Add the key in a migration of your own that sorts after the plugin's. The database then removes a deleted post's kept links and leaves the redirects that the editors wrote:

```php
Schema::table('redirects', function (Blueprint $table): void {
    $table->foreign('post_id')->references('id')->on('posts')->cascadeOnDelete();
});
```

Then run the migrations:

```shell
php artisan migrate
```

## Configuration

`php artisan vendor:publish --tag=redirects-config` writes the whole file to `config/redirects.php`.

| Key | Variable | Default | What it sets |
|---|---|---|---|
| `post_model` | | `null` | The model of your website's posts. The plugin needs it, and it implements `HasLink` |
| `slug` | | `slug` | The column that a post's link follows |
| `post_path` | `REDIRECTS_POST_PATH` | `/read/` | Where your website serves a post, before its ending. The application doesn't boot with a path that doesn't start and end with a slash |
| `search_console_property` | `REDIRECTS_SEARCH_CONSOLE_PROPERTY` | `https://theforge.example/` | The Search Console property that the editors' link opens |

## Development

The plugin's tests are The Forge's. Run them in `php/examples/demo`:

```shell
vendor/bin/pest tests/RedirectsTest.php
```

- `TestCase::assertPluginConforms('redirects')` checks what the panel boots with.
- On MySQL and MariaDB the migration gives the paths the `utf8mb4_bin` collation, so `/Rust` and `/rust` are two links on every engine.

`dist` is a copy of [`examples/forge/plugins/redirects/dist`](../../../../../examples/forge/plugins/redirects/dist). Change it there, then run `npm run build --workspace halogen-redirects` and `node scripts/copies.mjs copy examples/forge/plugins/redirects` at the repository's root. `lang/vi.json` is the package's own, since Laravel writes a plural in another form. When you change a word, change it in both.

## License

MIT.
