# Halogen Media Library for Laravel Rust

Upload images and files to the records of your [Halogen](https://halogenhq.dev) panel, with Spatie's [laravel-medialibrary](https://github.com/spatie/laravel-medialibrary-rust).

## Install

You need Halogen at the same version.

```shell
cargo add halogen-media-library
```

If your files are on S3, add `--features s3`.

Say who may open the Media page, and who may edit and delete files there:

```rust
impl halogen_media_library::MediaUser for User {
    fn can_view_media(&self) -> bool {
        self.is_staff()
    }

    fn can_manage_media(&self) -> bool {
        self.is_editor()
    }
}
```

The page lists the files of every record and every tenant, so allow only your own staff.

Add the plugin to the panel, in `src/admin/mod.rs`:

```rust
use halogen_media_library::MediaLibraryPlugin;

Panel::new(AdminPolicy::view_panel)
    .plugin_with(MediaLibraryPlugin::default().navigation_group("Events"))
```

Run `migrate`, which creates the `media` table. Then run a worker for the `media` queue. It makes the thumbnails and removes the files of deleted media:

```shell
laravel queue:work --queue=media
```

The plugin registers Spatie's service provider, so don't add `spatie_medialibrary::service_provider()` yourself.

Thumbnails of WebP, AVIF, SVG, PDF and video files need other programs on the worker's machine. Spatie lists them in the [requirements](https://github.com/spatie/laravel-medialibrary-rust/blob/main/docs/requirements.md).

## Define a collection

A collection says which files a record takes and which smaller versions, called conversions, to make of them:

```rust
use halogen_media_library::spatie_medialibrary::{Collection, Conversion};

pub fn photos() -> Collection {
    Collection::new("photos")
        .accepts_mime_types(["image/jpeg", "image/png", "image/webp"])
        .conversion(Conversion::new("thumb").width(320))
}
```

Always name the types that you accept. A collection without them takes any file.

Register the collection too, for the work done outside the form, such as **Regenerate conversions**:

```rust
use halogen_media_library::spatie_medialibrary::MediaLibrary;
use laravel::model::Model;

.with_services(|app| {
    let mut library = MediaLibrary::from_config(app.config());
    library.register_collection(Meetup::META.morph, photos());
    app.instance(library);
})
```

## Add the field

Give the field a name that isn't a column of the model, and the collection:

```rust
use halogen_media_library::{MediaCollection, MediaUpload};

form.components((
    TextInput::new(Meetup::title),
    MediaUpload::related(
        "photos",
        MediaCollection::new(photos()).preview("thumb").max_files(12).reorderable().image_editor(),
    )
    .label("Photos"),
))
```

The field takes every setter of a field. Whoever may edit the record may change its files.

| `MediaCollection` | What it does |
|---|---|
| `preview(conversion)` | Shows this conversion of each file. Until it's made, an image shows its original |
| `max_files(count)` | Allows at most `count` files |
| `max_size(kilobytes)` | Allows files of at most `kilobytes`. `MEDIA_MAX_FILE_SIZE` applies too |
| `reorderable()` | Lets the user change the order |
| `image_editor()` | Lets the user crop an image |
| `properties([..])` | Gives each file [texts](#describe-the-files), such as an alternative text |
| `existing_media()` | Lets the user [choose an existing file](#choose-an-existing-file) |
| `visibility(FileVisibility)` | Serves the files at permanent URLs, or at links that expire |

The collection's own `single_file` and `only_keep_latest` also limit the field.

A save applies all the changes at once: uploads, names, texts, order, crops and deletions. If the save fails, the uploaded files are removed. A crop changes the conversions and keeps the original, so you can crop again later.

## Describe the files

Give each file texts of its own, such as an alternative text for readers who don't see the image:

```rust
use halogen_media_library::MediaProperty;

MediaCollection::new(photos()).preview("thumb").properties([
    MediaProperty::alternative_text(),
    MediaProperty::caption(),
    MediaProperty::credit(),
    MediaProperty::new("licence").label("Licence").max_length(50),
])
```

Each file then has a button that opens a window with its name and these texts. An image that nobody has described says so in its row.

| Text | Kept as | What it is |
|---|---|---|
| `MediaProperty::alternative_text()` | `alt` | What an image shows, in one line of up to 255 characters. A switch marks an image as decorative instead. Other files don't have it |
| `MediaProperty::caption()` | `caption` | Several lines, up to 1,000 characters |
| `MediaProperty::credit()` | `credit` | Who made the file, up to 255 characters |
| `MediaProperty::new("licence")` | `licence` | A text of your own, up to 255 characters |

Spatie keeps each one as a custom property of the file, so your site reads the same text. Change a text with these methods:

| `MediaProperty` | What it does |
|---|---|
| `label(label)` | Names the text |
| `helper_text(text)` | Explains it under its input |
| `multiline()` | Takes several lines |
| `max_length(characters)` | Takes at most this many characters |
| `required()` | Refuses a save while a file lacks the text |
| `translatable()` | Takes a text in each language of the panel's content |
| `key(key)` | Keeps the text under this custom property |

- **A required text holds for the files that a record already has.** Such a record can't be saved until each of them has the text. Before you require the alternative text, [find the images without one](#the-media-page) on the Media page and describe them. A decorative image needs none.
- **A translatable text** is kept by its language, as `alt.en` and `alt.vi`. The languages are those of `Panel::content_locale`, and a required text needs the first one. In a panel without them, it's a single text. One that you kept before it was translatable counts as the first language's, and the search of the Media page finds it after the next save.
- **If your application already keeps a property in another form than a text,** such as a list, the field leaves it alone and shows it as not editable.
- **A credit is often a person's name.** The activity log of the record keeps an earlier one until `halogen:prune` deletes the entry.

On your site, write the image with the text that the file has:

```rust
let alternative_text = photo.get_custom_property("alt").and_then(|text| text.as_str()).unwrap_or_default();
```

For a translatable text, read `alt.en`. A decorative image has an empty text. An image that nobody has described has none, so leave the `alt` empty there too. Don't put the name of the file in its place, since a screen reader reads it aloud.

## Choose an existing file

A field with `existing_media()` has a **Choose existing files** button. It opens a window with the newest files of every record, which the user can search by name. The window shows the files that the collection takes, by their type and size.

```rust
MediaCollection::new(photos()).preview("thumb").max_files(12).existing_media()
```

A save copies the file, so a later change of one record leaves the other alone. The copy keeps the file's custom properties and its crop, and its texts can be changed before the save.

Only users with `can_view_media` see the button. Others find no file, and a save refuses one that they name.

The window follows the Media page, which lists every file. A hook in `Panel::authorize_with` that refuses `MediaPolicy::view` hides no file in either.

- A chosen file can be cropped after the save.
- The copy lies on the collection's own disk. A file from a private disk is public in a public collection.

In a panel with tenants, the window shows the files of every tenant, as the Media page does. `across_tenants()` accepts both.

## Show the images

Use Halogen's image column and entry. Each image has its alternative text, or its name if nobody has described it. The record page also shows its caption and its credit under it. A file that a browser doesn't draw shows as an icon.

On the record page, use the field's name:

```rust
infolist.components((
    TextEntry::new(Meetup::title),
    ImageEntry::related::<MediaCollection<Meetup>>("photos").square().wrap(),
))
```

In a list, name the collection. This one shows up to three images for each record:

```rust
table.columns((
    TextColumn::new(Meetup::title),
    ImageColumn::related("photos", MediaCollection::new(photos()).preview("thumb")).square().limit(3),
))
```

If the field has a `visible_for`, give the column the same one.

## Public and private files

Files on the disk named `public` are public. Files on any other disk are private. `visibility(..)` changes this for one collection.

- A public file shows at its disk's URL.
- A private file shows at a link that expires after thirty minutes, and only people who can see the record get the link. This works on every disk, also on one that can't sign URLs.

The browser loads files from another host, such as S3, only if the panel allows the host. The plugin allows the disks of `MEDIA_DISK` and `MEDIA_CONVERSIONS_DISK`. If a collection keeps its files on any other disk, allow that disk too:

```rust
Panel::new(AdminPolicy::view_panel)
    .content_security_policy_disk("scans")
```

## The Media page

The Media page, at `/admin/media-library`, lists the files of every collection, newest first. Each one shows the title of its record, with a link, to a user who may open that record. You can search by name, and filter by the kind of record, collection and type. Each file has these actions:

- **Download** the original.
- **Edit** its name and its texts. The name of the file on the disk stays the same.
- **Regenerate conversions**, at most three times an hour for each user and file.
- **Delete** the file.

| `MediaLibraryPlugin` | What it does |
|---|---|
| `navigation_group(group)` | Puts the page in this sidebar group |
| `navigation_label(label)` | Names the page in the sidebar, "Media" by default |
| `cluster::<C>()` | Puts the page in a cluster instead of a group |
| `preview(conversion)` | Chooses the conversion that the page shows |
| `properties([..])` | Gives the page the [texts](#describe-the-files) to edit and search |
| `without_media_page()` | Leaves the page out. A field with `existing_media` then offers no files |
| `across_tenants()` | Allows the page in a panel with tenants |

Give the page the texts of your fields, and its search finds them too:

```rust
MediaLibraryPlugin::default().properties([MediaProperty::alternative_text(), MediaProperty::credit()])
```

With an alternative text, the page has the filter **Alternative text**. Choose **Without alternative text** to see the images that nobody has described in every language. Decorative images aren't among them.

Spatie's own settings, such as `MEDIA_DISK`, `MEDIA_MAX_FILE_SIZE` and `MEDIA_QUEUE`, are in [its documentation](https://github.com/spatie/laravel-medialibrary-rust/tree/main/docs).

## Tenants

A record's files follow the record, so the field, the column and the entry are safe in a panel with tenants.

The Media page isn't split by tenant. A panel with tenants doesn't start until you accept this with `across_tenants()`, or leave the page out with `without_media_page()`. Accept it only where everyone who can open the page may see the files of every tenant:

```rust
Panel::new(PlatformPolicy::view_panel)
    .tenant::<Team>()
    .plugin_with(MediaLibraryPlugin::default().across_tenants())
```

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel::authorize_with`, these are the Media page's:

| Ability | Allows | Without roles |
|---|---|---|
| `MediaPolicy::view_any` | Opening the page, and choosing an existing file | `can_view_media` |
| `MediaPolicy::delete` | **Delete** | `can_manage_media` |
| `DownloadMedia::authorize` | **Download** | `can_view_media` |
| `EditMedia::authorize` | **Edit** | `can_manage_media` |
| `RegenerateConversions::authorize` | **Regenerate conversions** | `can_manage_media` |

`MediaPolicy::view`, `MediaPolicy::create` and `MediaPolicy::update` are in the list too, but the page doesn't use them.

Don't name a policy of your own `MediaPolicy`. The panel doesn't start with two.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "No media": "Sin archivos"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- An import can't fill the field.
- A deleted file can't be restored.
- Files kept in a media model of your own, or in the table of Spatie's PHP package, don't show on the Media page.
- A key means one kind of text in all your collections. Don't keep a credit under the key that another collection has for a text of its own.
- The components of Media Library Pro aren't included.

## Compatibility

The plugin has the version of the Halogen that it needs. Its first releases have their own:

| halogen | halogen-media-library |
|---|---|
| 0.7 | 0.3 |
| 0.6 | 0.2 |
| 0.5 | 0.1 |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](LICENSE). The upload field is built with [Lit](https://lit.dev) and draws [Lucide](https://lucide.dev)'s icons, whose licenses are in [`dist/licenses.md`](dist/licenses.md).
