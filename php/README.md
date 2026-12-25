# halogen/media-library

The media of [spatie/laravel-medialibrary](https://spatie.be/docs/laravel-medialibrary) in a [Halogen](https://github.com/halogenhq/halogen) panel. A field uploads, orders, renames, crops and deletes the media of one collection of a record. Thumbnails show them in a list and on the View page. A Media page lists the media of every collection. The [repository's README](../README.md) says where the languages differ.

laravel-medialibrary itself stores the files, checks them against the collection, makes the conversions and deletes a record's media with it. The plugin changes none of it.

## Installation

```shell
composer require halogen/media-library
php artisan vendor:publish --provider="Spatie\MediaLibrary\MediaLibraryServiceProvider" --tag="medialibrary-migrations"
php artisan migrate
```

Add the plugin to the panel, in its provider:

```php
use Halogen\MediaLibrary\MediaLibrary;

return Panel::make('admin')
    ->plugins([MediaLibrary::make()->navigationGroup('Content')]);
```

Then say who sees the Media page, and who changes the media there, with a policy of Spatie's model. Laravel finds none for a package's model by itself, so register yours in a service provider. Without one nobody opens the page:

```php
use Illuminate\Support\Facades\Gate;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

Gate::policy(Media::class, MediaPolicy::class);
```

The page lists the media of every record, so answer for the application's own staff. `withoutMediaPage()` leaves it out.

## The field

A collection is what your model adds in Spatie's `registerMediaCollections()`. Its types, its limit and its disk are the field's rules, so they live in one place:

```php
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\InteractsWithMedia;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

class Meetup extends Model implements HasMedia
{
    use InteractsWithMedia;

    public function registerMediaCollections(): void
    {
        $this->addMediaCollection('photos')->useDisk('public')->acceptsMimeTypes(['image/jpeg', 'image/png', 'image/webp']);
    }

    public function registerMediaConversions(?Media $media = null): void
    {
        $this->addMediaConversion('thumb')->width(320)->performOnCollections('photos');
    }
}
```

The resource names the collection for its field, its column and its entry:

```php
use Halogen\MediaLibrary\MediaCollection;

private static function photos(): MediaCollection
{
    return MediaCollection::make('photos')->preview('thumb')->maxFiles(12)->reorderable()->imageEditor();
}

public function form(Columns $meetup): Form
{
    return Form::make([
        TextInput::make($meetup->title),
        self::photos()->input($meetup->input('photos'))->label('Photos'),
    ]);
}

public function table(Columns $meetup): Table
{
    return Table::make([TextColumn::make($meetup->title), self::photos()->column('photo_wall', limit: 3)]);
}

public function infolist(Columns $meetup): Infolist
{
    return Infolist::make([self::photos()->entry('photo_wall')]);
}
```

`input()` returns a field with every setter of a field, and the record's policy decides who changes it. A column and an entry check nothing of their own, so give them the field's `visibleFor()`.

| `MediaCollection` | What it does |
|---|---|
| `preview('thumb')` | Previews each media with the conversion once it exists, and before then with the original of an image |
| `maxFiles(12)` | Holds at most this many media, kept and new together, below the model's own `onlyKeepLatest()` |
| `maxSize(2048)` | Takes files of at most this many kilobytes, which the upload checks before Spatie's `max_file_size` |
| `visibility(FileVisibility::Private)` | Serves the media at links that expire, or at permanent URLs |
| `reorderable()` | Lets the user reorder the media |
| `imageEditor()` | Lets the user crop an image |

- A save keeps the media that the value names, in its order, renames and crops them, adds the new files and deletes the collection's other media.
- A media of another record or another collection is refused at its place, as `photos.1`.
- A save that fails leaves none of its new files behind, and the files that it would delete go once it commits.
- A crop is Spatie's `manualCrop` manipulation of the media's every conversion. The original stays whole.
- A `ReplicateAction` copies the media, whose conversions are made again.
- A program that writes the record through the panel's API or its MCP server orders, renames, crops and deletes the media. It uploads none.

## Private files

The media of the disk named `public` are public, and those of any other disk are private, unless `visibility()` says otherwise. A private media never shows at a permanent URL. Where its disk signs URLs, as S3 and a local disk with `serve` do, a page gets the disk's temporary URL. Elsewhere the plugin's signed route `/media-library/files/{media}` streams it. Both last thirty minutes, and only a page of a user who may see the media has one.

Spatie's `Media` model adds the permanent `original_url` to its JSON. The panel never sends the model. Mind it in code of your own.

Media on another host, such as S3, needs that host among the panel's image sources.

## The Media page

It lists the media of every collection at `/admin/media-library`, newest first, with their owner, collection, type, size and conversions, and filters by the first three. The search finds a media by its name or its file's.

| Action | The policy's method |
|---|---|
| **Download** | `view` |
| **Rename**, which keeps the file's name | `update` |
| **Regenerate conversions**, on the queue, three times an hour for a user and a media | `update` |
| **Delete**, with the files | `delete` |

| `MediaLibrary` | What it does |
|---|---|
| `navigationGroup('Content')` | Files the page in your sidebar group |
| `navigationLabel('Files')` | Names its item |
| `cluster(ContentCluster::class)` | Files it in your cluster instead |
| `preview('thumb')` | Previews each media with this conversion |
| `withoutMediaPage()` | Leaves the page out |
| `acrossTenants()` | Lets the page of a panel with tenants list every tenant's media |

Spatie's table says of no media which tenant it belongs to, so a panel with tenants refuses to boot with the page unless you call `acrossTenants()` or `withoutMediaPage()`. A record's field keeps to its record, in a panel with tenants or without.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and your translation in your application's `lang/<locale>.json`, which comes before the plugin's:

```json
{
    "No media": "Sin archivos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. One without a translation shows in English.

## Compatibility

| halogen/halogen | halogen/media-library |
|---|---|
| dev-main | dev-main |

## Development

The repository's root holds `composer.json`, which installs into `php/vendor`. No release of Halogen has what the package needs yet, so it reads a checkout of [Halogen's repository](https://github.com/halogenhq/halogen) in `.halogen`, at the commit that the `php` workflow names. `dist`, `lang` and `resources/js` are what `ui/` builds, so change them there.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=media vendor/bin/phpunit
```

The tests make small images with PHP's `gd` extension. They run on SQLite in memory, or on the engine that `DB_CONNECTION` names, and CI runs them on SQLite, PostgreSQL, MySQL and MariaDB.

## License

Licensed under the [MIT license](../LICENSE).
