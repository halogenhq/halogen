# Publishing a Plugin

Turn a plugin into a package that works in other applications, test it, release it and add it to the plugin directory.

## Introduction

A plugin inside your application only works there. To share it, put it in a Composer package of its own. Such a plugin doesn't know the application that installs it, so it can't use your `User` model or your tables.

This page assumes that you know how to [build a plugin](build-a-plugin.md). It uses two examples: Maintenance banner, which shows a message above every page, and Announcements, which has a table.

## Creating the package

This command writes a complete repository under `packages/`:

```shell
php artisan make:halogen-plugin MaintenanceBanner --package --element --vendor acme --repository https://github.com/acme/acme-halogen-maintenance-banner
```

Replace the address with your own repository. The PHP code is in `php/`, with `composer.json` at the root of the repository, and the source of the JavaScript is in `ui/`. The repository also has tests and workflows for GitHub.

You may change what the command writes:

| Option | Does |
|---|---|
| `--element` | Write a [custom element](../customization/custom-elements.md), which works with every renderer. Without it, the component is for the renderer of your panel alone. |
| `--vendor acme` | Put your name in front of the package's name. |
| `--migration` | Add a migration, for a plugin with a table. The workflow then runs the tests on SQLite, PostgreSQL, MySQL and MariaDB. |

To try the plugin in your application while you write it, [install it from this directory](index.md#install).

## Working with any application

The plugin must accept any user model. Type a user as `Authenticatable`, or as an interface of your own, and never as `App\Models\User`.

A plugin also says which version of Halogen's schema it was built for. Write the number in `schema` yourself, and don't read it from Halogen. The number is about your JavaScript, which stays the same when an application updates Halogen. Only a plugin without JavaScript may use `Panel::SCHEMA`.

### Showing a message above every page

Maintenance banner reads its message from the environment, and shows it with a component of its own:

```php title="php/config/acme-halogen-maintenance-banner.php"
return [
    'message' => env('MAINTENANCE_BANNER_MESSAGE', ''),
];
```

```php title="php/src/MaintenanceBanner.php"
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;

final class MaintenanceBanner implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'acme-halogen-maintenance-banner';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $message = config()->string('acme-halogen-maintenance-banner.message');
        if ($message === '') {
            return;
        }

        $panel
            ->renderHooks([
                HookComponent::make(RenderHook::ContentBefore, 'MaintenanceBannerNotice')->props(['message' => $message]),
            ])
            ->assetModules([
                AssetModule::embedded('acme-halogen-maintenance-banner', __DIR__.'/../dist', 'maintenance-banner.js')
                    ->components(['MaintenanceBannerNotice'])
                    ->stylesheets(['maintenance-banner.css'])
                    ->schema(1),
            ]);
    }
}
```

```php title="php/src/MaintenanceBannerServiceProvider.php"
use Illuminate\Support\ServiceProvider;

final class MaintenanceBannerServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/acme-halogen-maintenance-banner.php', 'acme-halogen-maintenance-banner');
    }
}
```

The application sets the message in `MAINTENANCE_BANNER_MESSAGE`. If it is missing, there is no banner.

The command also writes a service provider, which adds the settings to those of the application. Laravel finds it by itself, because `composer.json` names it.

The command writes an element that shows a fixed text. Change it to show the message:

```js {title="ui/src/maintenance-banner-notice.js"}
#render() {
    if (!this.isConnected || !this.#props) return;
    const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
    text.className = 'maintenance-banner-notice';
    text.textContent = this.#props.message;
}
```

Then describe the message in a JSON Schema:

```json {title="ui/resources/js/halogen/maintenance-banner-notice.schema.json"}
{
  "title": "MaintenanceBannerNoticeProps",
  "type": "object",
  "properties": { "message": { "type": "string" } },
  "required": ["message"],
  "additionalProperties": false
}
```

The plugin lists a stylesheet, so create it too. If it is missing, the panel shows an error while `APP_DEBUG` is on:

```css {title="ui/src/maintenance-banner.css"}
.maintenance-banner-notice {
    padding: calc(var(--spacing) * 4);
    background-color: var(--muted);
}
```

### Asking the user model something

Sometimes you need to know more about the user. Announcements must know who may publish, and only the application can answer that. Describe the question in an interface, and use it in your policies:

```php title="php/src/AnnouncementsUser.php"
use Illuminate\Contracts\Auth\Authenticatable;

/** What the announcements need from the application's user. */
interface AnnouncementsUser extends Authenticatable
{
    /** Whether the user may publish announcements to the staff. */
    public function canPublishAnnouncements(): bool;
}
```

```php title="php/src/AnnouncementPolicy.php"
final class AnnouncementPolicy
{
    public function viewAny(AnnouncementsUser $user): bool
    {
        return true;
    }

    public function create(AnnouncementsUser $user): bool
    {
        return $user->canPublishAnnouncements();
    }

    public function update(AnnouncementsUser $user, Announcement $announcement): bool
    {
        return $user->canPublishAnnouncements();
    }

    public function delete(AnnouncementsUser $user, Announcement $announcement): bool
    {
        return $user->canPublishAnnouncements();
    }
}
```

```php title="php/src/Announcements.php"
use Halogen\Panel;
use Halogen\Plugin;

final class Announcements implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'announcements';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([AnnouncementResource::class]);
    }
}
```

Laravel only looks for a policy in a `Policies` namespace. Name yours on the model with the `#[UsePolicy(AnnouncementPolicy::class)]` attribute.

The application then implements the interface on its own `User` model. Explain in your README what the method must return.

### Using a model of the application

A plugin may also manage a table that the application already has, such as its tags.

Describe the columns that you need in an interface, and take the class of the model as an argument. Your resource gets the plugin in its constructor, and reads the class from it:

```php title="php/src/TagModel.php"
use Illuminate\Database\Eloquent\Model;

/**
 * What the tag manager needs from the application's tags.
 *
 * @property string $name
 *
 * @phpstan-require-extends Model
 */
interface TagModel {}
```

```php title="php/src/TagManager.php"
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Database\Eloquent\Model;

final readonly class TagManager implements Plugin
{
    /** @param class-string<Model&TagModel> $model */
    private function __construct(public string $model) {}

    /** @param class-string<Model&TagModel> $model */
    public static function make(string $model): self
    {
        return new self($model);
    }

    public function id(): string
    {
        return 'tag-manager';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([TagResource::class]);
    }
}
```

```php title="php/src/TagResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Model&TagModel> */
final class TagResource extends Resource
{
    public function __construct(TagManager $plugin)
    {
        $this->model = $plugin->model;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([TextInput::make($tag->name)->required()->maxLength(255)->unique()]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)->searchable()]);
    }
}
```

The application implements the interface on its own model and passes it to the plugin. The model's policy still decides who may do what:

```php title="app/Models/Tag.php"
use Acme\TagManager\TagModel;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

#[UsePolicy(TagPolicy::class)]
final class Tag extends Model implements TagModel {}
```

```php title="app/Providers/AdminPanelProvider.php"
use Acme\TagManager\TagManager;
use App\Models\Tag;

->plugins([TagManager::make(Tag::class)]);
```

The panel checks the columns against the application's table, so a missing `name` column is an error in development and in a test.

## Adding tables

Put your migrations in `php/database/migrations`, and load them in the package's service provider. With `--migration`, the command has already written both:

```php title="php/src/AnnouncementsServiceProvider.php"
use Illuminate\Support\ServiceProvider;

final class AnnouncementsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
    }
}
```

```php title="php/database/migrations/2026_12_01_090000_create_announcements_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('announcements', function (Blueprint $table): void {
            $table->id();
            $table->string('title');
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('announcements');
    }
};
```

Don't add a foreign key to a table of the application, because you don't know its name or when it is created. The application may add the key in a migration of its own, after both tables exist:

```php title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('redirects', function (Blueprint $table): void {
            $table->foreign('post_id')->references('id')->on('posts')->cascadeOnDelete();
        });
    }

    public function down(): void
    {
        Schema::table('redirects', function (Blueprint $table): void {
            $table->dropForeign(['post_id']);
        });
    }
};
```

The application also chooses its database, so your tables must work on SQLite, PostgreSQL, MySQL and MariaDB.

## Building the JavaScript

The packages that you need in `ui/` depend on the kind of component. For a custom element in plain JavaScript, you only need them to run its tests. If it imports a library, [set up its build](build-a-plugin.md#bundling-a-library) too:

```shell
cd ui
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
npm test
```

For a component of the panel's renderer, you need these to build it:

```sh tab="React" tab-group="renderer"
npm install --save-dev @halogenhq/react @vitejs/plugin-react vite
```

```sh tab="Svelte" tab-group="renderer"
npm install --save-dev @halogenhq/svelte @sveltejs/vite-plugin-svelte vite
```

```sh tab="Vue" tab-group="renderer"
npm install --save-dev @halogenhq/vue @vitejs/plugin-vue typescript@6 vite
```

Then copy the result into the PHP package. If the plugin has a component to build, this command builds it first:

```shell
npm run build
```

Commit the copied files, so that an application can install the plugin without Node.

The build copies the JavaScript to `php/dist` and the JSON Schemas to `php/resources/js/halogen`. The conformance test reads the schemas, and fails if one is missing. Anyone may read the scripts, stylesheets, fonts and images in `php/dist`, so keep other files out of it.

## Testing the package

The repository has a test that runs `assertPluginConforms` on a small application. Add tests for your own pages and routes, as [Testing Plugins & APIs](../testing/plugins-and-apis.md) shows.

Install the package on its own at the root of the repository, then run its checks in `php/`:

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
```

The `php` workflow runs the same checks on GitHub, on each pull request and every week.

You may develop against a version of Halogen that isn't released yet, using a `path` repository in `composer.json`. Remove it before you release, and test again with a version that everyone can install.

### Checking new releases of Halogen

The `compatibility` workflow tests your plugin with each release of Halogen that it supports, on each pull request and every week. If your component is written for one renderer, the `renderers` input names it: `react`, `vue` or `svelte`. The command fills it in for you. A custom element doesn't need it.

The workflow installs Halogen with Composer. It skips your package while `composer.json` has `repositories` or requires a branch such as `dev-main`, so a green result says nothing then.

The workflow creates your plugin by itself. If the plugin asks the user model something, give it a user to work with:

```php title="php/src/CheckUser.php"
use Illuminate\Foundation\Auth\User;

/** The user that the plugin directory's check logs in. */
final class CheckUser extends User implements AnnouncementsUser
{
    protected $attributes = ['id' => 1];

    public function canPublishAnnouncements(): bool
    {
        return true;
    }
}
```

Then name that user in `.github/workflows/compatibility.yml`:

```yaml
plugin: Acme\Announcements\Announcements::make[Acme\Announcements\CheckUser]
```

The workflow calls this method without arguments. If yours needs one, add a second method that doesn't.

## Releasing the plugin

Submit the address of your repository [to Packagist](https://packagist.org/packages/submit) once, before the first tag. Packagist then reads each version from its tag, so leave the version out of `composer.json`.

For every release:

1. Add a section for the version to `CHANGELOG.md`, such as `## [0.1.0]`. The workflow stops without it.
2. Check that `composer.json` requires a released version of Halogen, and has no `repositories`. The workflow stops otherwise.
3. Push a tag with the version, such as `v0.1.0`. The `release` workflow succeeds once Packagist lists it.

Then install the release in another application, to see that it works for someone else.

## Listing the plugin in the directory

The [plugin directory](https://halogenhq.dev/plugins) helps people find your plugin. To add yours, open a pull request in its [repository](https://github.com/halogenhq/plugins), with a `listing.toml` and a screenshot at least 1440 pixels wide.

Your README should say:

- how to install the plugin, and what the user model needs,
- which releases of Halogen and which renderers it supports,
- which licence it has,
- which data it sends to other services, if any.

Add a few screenshots, because most people look at those first.

If you fix a security problem later, add it to `advisories.toml` in the same repository, with the versions that have the problem and the one that fixes it. Also publish an advisory on GitHub, so that other tools find it.
