# Halogen Media Library for Laravel PHP

Upload images and files to the records of your [Halogen](https://halogenhq.dev) panel, with Spatie's [laravel-medialibrary](https://spatie.be/docs/laravel-medialibrary).

## Install

You need Halogen at the same version.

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

Say who may open the Media page and change the files there with a policy of Spatie's model. Register it in a service provider:

```php
use Illuminate\Support\Facades\Gate;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

Gate::policy(Media::class, MediaPolicy::class);
```

The page lists the files of every record, so allow only your own staff. Without the policy, nobody can open the page.

## Define a collection

Define the collection in your model, as [Spatie's documentation](https://spatie.be/docs/laravel-medialibrary) shows. The field follows its types, its limit and its disk:

```php
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\InteractsWithMedia;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

class Meetup extends Model implements HasMedia
{
    use InteractsWithMedia;

    public function registerMediaCollections(): void
    {
        $this->addMediaCollection('photos')
            ->useDisk('public')
            ->acceptsMimeTypes(['image/jpeg', 'image/png', 'image/webp']);
    }

    public function registerMediaConversions(?Media $media = null): void
    {
        $this->addMediaConversion('thumb')->performOnCollections('photos')->width(320);
    }
}
```

Always name the types that you accept. A collection without them takes any file.

## Add the field

Name the collection once in the resource, and use it in the form:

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
```

The field takes every setter of a field. Whoever may edit the record may change its files.

| `MediaCollection` | What it does |
|---|---|
| `preview('thumb')` | Shows this conversion of each file. Until it's made, an image shows its original |
| `maxFiles(12)` | Allows at most this many files |
| `maxSize(2048)` | Allows files of at most this many kilobytes. Spatie's `max_file_size` applies too |
| `reorderable()` | Lets the user change the order |
| `imageEditor()` | Lets the user crop an image |
| `properties([..])` | Gives each file [texts](#describe-the-files), such as an alternative text |
| `existingMedia()` | Lets the user [choose an existing file](#choose-an-existing-file) |
| `visibility(FileVisibility::Private)` | Serves the files at links that expire, or at permanent URLs |

The model's own `singleFile()` and `onlyKeepLatest()` also limit the field.

A save applies all the changes at once: uploads, names, texts, order, crops and deletions. If the save fails, the uploaded files are removed. A crop changes the conversions and keeps the original, so you can crop again later.

## Describe the files

Give each file texts of its own, such as an alternative text for readers who don't see the image:

```php
use Halogen\MediaLibrary\MediaProperty;

return MediaCollection::make('photos')->preview('thumb')->properties([
    MediaProperty::alternativeText(),
    MediaProperty::caption(),
    MediaProperty::credit(),
    MediaProperty::make('licence')->label('Licence')->maxLength(50),
]);
```

Each file then has a button that opens a window with its name and these texts. An image that nobody has described says so in its row.

| Text | Kept as | What it is |
|---|---|---|
| `MediaProperty::alternativeText()` | `alt` | What an image shows, in one line of up to 255 characters. A switch marks an image as decorative instead. Other files don't have it |
| `MediaProperty::caption()` | `caption` | Several lines, up to 1,000 characters |
| `MediaProperty::credit()` | `credit` | Who made the file, up to 255 characters |
| `MediaProperty::make('licence')` | `licence` | A text of your own, up to 255 characters |

Spatie keeps each one as a custom property of the file, so your site reads the same text. Change a text with these methods:

| `MediaProperty` | What it does |
|---|---|
| `label('Licence')` | Names the text |
| `helperText('..')` | Explains it under its input |
| `multiline()` | Takes several lines |
| `maxLength(50)` | Takes at most this many characters |
| `required()` | Refuses a save while a file lacks the text |
| `translatable()` | Takes a text in each language of the panel's content |
| `key('alt_text')` | Keeps the text under this custom property |

- **A required text holds for the files that a record already has.** Such a record can't be saved until each of them has the text. Before you require the alternative text, [find the images without one](#the-media-page) on the Media page and describe them. A decorative image needs none.
- **A translatable text** is kept by its language, as `alt.en` and `alt.vi`. The languages are those of `Panel::contentLocale()`, and a required text needs the first one. In a panel without them, it's a single text. One that you kept before it was translatable counts as the first language's, and the search of the Media page finds it after the next save.
- **If your application already keeps a property in another form than a text,** such as a list, the field leaves it alone and shows it as not editable.
- **A credit is often a person's name.** The activity log of the record keeps an earlier one until `halogen:prune` deletes the entry.

On your site, write the image with the text that the file has:

```blade
<img src="{{ $photo->getUrl('thumb') }}" alt="{{ $photo->getCustomProperty('alt') }}">
```

For a translatable text, read `alt.en`. A decorative image has an empty text. An image that nobody has described has none, so leave the `alt` empty there too. Don't put the name of the file in its place, since a screen reader reads it aloud.

## Choose an existing file

A field with `existingMedia()` has a **Choose existing files** button. It opens a window with the newest files of every record, which the user can search by name. The window shows the files that the collection takes, by their type and size.

```php
MediaCollection::make('photos')->preview('thumb')->maxFiles(12)->existingMedia();
```

A save copies the file, so a later change of one record leaves the other alone. The copy keeps the file's custom properties and its crop, and its texts can be changed before the save.

Your policy's `viewAny` decides who sees the button, and its `view` which files the window shows. Others find no file, and a save refuses one that they name.

- A chosen file can be cropped after the save.
- The copy lies on the collection's own disk. A file from a private disk is public in a public collection.

In a panel with tenants, the window shows the files of every tenant, as the Media page does. The panel doesn't start until you accept this with `acrossTenants()`.

## Show the images

```php
public function table(Columns $meetup): Table
{
    return Table::make([TextColumn::make($meetup->title), self::photos()->column('photo_wall')->square()->limit(3)]);
}

public function infolist(Columns $meetup): Infolist
{
    return Infolist::make([self::photos()->entry('photo_wall')->square()->wrap()]);
}
```

They are Halogen's image column and entry, with all of their methods. Each image has its alternative text, or its name if nobody has described it. The record page also shows its caption and its credit under it. A file that a browser doesn't draw shows as an icon.

If the field has a `visibleFor`, give the column and the entry the same one.

## Public and private files

Files on the disk named `public` are public. Files on any other disk are private. `visibility()` changes this for one collection.

- A public file shows at its disk's URL.
- A private file shows at a link that expires after thirty minutes, and only people who can see the record get the link. This works on every disk, also on one that can't sign URLs.

The browser loads files from another host, such as S3, only if the panel allows the host. The plugin allows the disks of `MEDIA_DISK` and `MEDIA_CONVERSIONS_DISK`. If a collection keeps its files on any other disk, allow that disk too:

```php
Panel::make('admin')
    ->contentSecurityPolicyDisk('scans')
```

Spatie's `Media` model puts the permanent `original_url` in its JSON. The panel never sends the model. Watch for it in your own code.

## The Media page

The Media page, at `/admin/media-library`, lists the files of every collection, newest first. Each one shows the title of its record, with a link, to a user who may open that record. You can search by name, and filter by the kind of record, collection and type.

| Action | Your policy's method |
|---|---|
| **Download** the original | `view` |
| **Edit** its name and its texts. The name of the file on the disk stays the same | `update` |
| **Regenerate conversions**, at most three times an hour for each user and file | `update` |
| **Delete** the file | `delete` |

| `MediaLibrary` | What it does |
|---|---|
| `navigationGroup('Content')` | Puts the page in this sidebar group |
| `navigationLabel('Files')` | Names the page in the sidebar, "Media" by default. Your `lang` files translate it |
| `cluster(ContentCluster::class)` | Puts the page in a cluster instead of a group |
| `preview('thumb')` | Chooses the conversion that the page shows |
| `properties([..])` | Gives the page the [texts](#describe-the-files) to edit and search |
| `withoutMediaPage()` | Leaves the page out |
| `acrossTenants()` | Allows the page in a panel with tenants |

Give the page the texts of your fields, and its search finds them too:

```php
MediaLibrary::make()->properties([MediaProperty::alternativeText(), MediaProperty::credit()]);
```

With an alternative text, the page has the filter **Alternative text**. Choose **Without alternative text** to see the images that nobody has described in every language. Decorative images aren't among them.

## Tenants

A record's files follow the record, so the field, the column and the entry are safe in a panel with tenants.

The Media page isn't split by tenant. A panel with tenants doesn't start until you accept this with `acrossTenants()`, or leave the page out with `withoutMediaPage()`. Accept it only where everyone who can open the page may see the files of every tenant.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

```json
{
    "No media": "Sin archivos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- The panel's API and its MCP server can order, rename, describe, crop and delete a record's files. They can't upload one.
- A deleted file can't be restored.
- The components of Media Library Pro aren't included.

## Compatibility

The plugin has the version of the Halogen that it needs. Its first releases have their own:

| halogen/halogen | halogen/media-library |
|---|---|
| 0.7 | 0.3 |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](../LICENSE). The upload field is built with [Lit](https://lit.dev) and draws [Lucide](https://lucide.dev)'s icons, whose licenses are in [`dist/licenses.md`](dist/licenses.md).
