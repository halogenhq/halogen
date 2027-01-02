# File Entry

List a record's files with their name, type and size, and open them without leaving the page.

## Introduction

A file entry lists the files of a record, such as a product's manual. Pass the field that holds the path to `FileEntry::make` and name the file's disk using `disk`:

```php title="app/Admin/ProductResource.php" preview="A Manual entry that lists 9f2c61d4.pdf, a PDF of 1.2 MB, with a button to download it."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            FileEntry::make($product->manual)->disk('public'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

Your team sees the name, type and size of the file. If they click the name, [the file opens over the page](#opening-a-file).

If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value). If the file is gone from the disk, the entry shows its name and says that it's missing.

## Listing several files

To list several files, pass a field that holds a list. A [file upload](../forms/file-upload.md#multiple) saves this kind of field:

```php title="app/Admin/ProductResource.php" preview="An Images entry that lists aria-front.png, aria-side.png and aria-case.png with their sizes."
use Halogen\Entries\FileEntry;

FileEntry::make($product->images)->disk('public'),
```

If you'd rather show the pictures themselves, use an [image entry](image-entry.md).

## Showing the original names

A file upload gives each file a random name. If yours [keeps the original names](../forms/file-upload.md#keeping-file-names) in another column, you may show them using `fileNames`:

```php title="app/Admin/ProductResource.php" preview="A Manual entry that lists Aria Headphones Manual.pdf, a PDF of 1.2 MB, with a button to download it."
use Halogen\Entries\FileEntry;

FileEntry::make($product->manual)->disk('public')->fileNames($product->manual_name),
```

The file also has this name when someone downloads it.

## Loading files from elsewhere

A product's certificates may be in a directory or a table of their own, and not in one of the product's fields. You may list them using `FileEntry::loaded`. Give the entry a name and a function that loads the files:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\FileEntry;

FileEntry::loaded('certificates', Certificates::of(...))->disk('local'),
```

```php title="app/Admin/Certificates.php"
use App\Models\Product;
use Halogen\Files\EntryFile;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Storage;

final class Certificates
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<EntryFile>>
     */
    public static function of(Collection $products): array
    {
        $files = [];
        foreach ($products as $product) {
            foreach (Storage::disk('local')->files("certificates/{$product->id}") as $place => $path) {
                $files[$product->id][] = new EntryFile($path, 'Certificate '.($place + 1).'.pdf');
            }
        }

        return $files;
    }
}
```

An `EntryFile` holds the path on the entry's disk and the name that your team sees. Without a name, the entry shows the last part of the path. The files appear in the order that you return them.

If the answer leaves the record out, the entry shows its placeholder.

## Opening a file

Images, PDFs, audio and video open in a viewer over the page. In the viewer, your team may zoom an image, walk through the files with the arrow keys, download the file or open it in another tab. When they close it, they're back where they were.

Every other type of file, such as a spreadsheet, only downloads.

The [image entry](image-entry.md#opening-the-photos), the [image column](../tables/image-column.md#opening-the-photos) and the [file upload](../forms/file-upload.md#opening-and-downloading-files) open their files in the same viewer.

### Which files open

The server reads the first bytes of each file to learn its type. It doesn't trust the name, because any file can be called `invoice.pdf`. These types open:

| Kind | Types |
|---|---|
| Images | PNG, JPEG, GIF, WebP, AVIF |
| Documents | PDF |
| Audio | MP3, M4A, WAV, Ogg, FLAC |
| Video | MP4, WebM, QuickTime |

HTML, SVG and XML files never open, since they can run scripts. Your team may still download them.

Some browsers can't play every type of video, and most phones can't show a PDF inside a page. The viewer then says so and offers the download.

Halogen reads each file from its disk every time the page opens. This takes longer on a remote disk, so keep long lists of files off the View page.

### Files on another address

The panel serves PDFs itself, but the browser loads images, audio and video straight from the disk. If the disk has an address of its own, such as an S3 bucket, allow the disk in your [content security policy](../production/security.md#allowing-the-files-of-a-disk).

## Choosing the kind of URL

By default, files on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs. On other disks, Halogen signs URLs that last 30 minutes. If someone leaves the page open for longer, the panel asks for fresh URLs before it opens or downloads a file.

If you keep public files on another disk, you may say so using `visibility`:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\FileEntry;
use Halogen\Files\FileVisibility;

FileEntry::make($product->manual)->disk('s3')->visibility(FileVisibility::Public),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

## Where you may use a file entry

A file entry works in the infolist of a [View page](../resources/viewing-records.md). The policy's `view` ability decides who sees the record and its files.

If your team should change the files, use a [file upload](../forms/file-upload.md) in the form.

## Available methods

A file entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Files | `FileEntry::make` | List one file or several. |
| Files from elsewhere | `FileEntry::loaded`, `new EntryFile` | List the files that your function returns. |
| Storage | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Names | `fileNames` | Show the names that the files had when they were uploaded. |
