# File Upload

Let your team upload files and images, and choose where to keep them.

## Introduction

A file upload lets your team drop a file on the form or browse for one. You may add it for a text column:

```php title="app/Admin/ProductResource.php" preview="A Manual field holding aria-manual.pdf, with a button to replace it."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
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
            FileUpload::make($product->manual),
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

The column holds the file's path. The file itself goes to one of your application's [disks](#choosing-where-files-go).

A file uploads as soon as someone chooses it, but it isn't part of the record yet. When they save the form, Halogen moves the file to its place and writes the path. The server checks each file twice, on upload and on save.

The form only accepts two kinds of files: those already on the record, and those uploaded in this field during the same session in the last day.

Like every field, a file upload has methods for its [label, help and required mark](fields.md).

The file belongs to its record. To use one file in many records, build a [file library](../resources/file-library.md).

To attach files through Spatie's media library, use the [Media Library plugin](https://halogenhq.dev/plugins/media-library).

## Uploading several files

To accept several files, use a column that holds a list. Cast it to `array` in your model:

```php title="app/Admin/ProductResource.php" preview="An Images field holding three files, with room to drop more."
use Halogen\Form\FileUpload;

FileUpload::make($product->images),
```

You don't need to call a method for this.

### Limiting the number of files

You may set the lowest and highest number of files using `minFiles` and `maxFiles`:

```php title="app/Admin/ProductResource.php" preview="An empty Images field that says how many files it takes."
FileUpload::make($product->images)->minFiles(1)->maxFiles(8),
```

The field tells your team both numbers before they upload anything.

### Reordering files

The files are saved in the order they appear, so your store may use the first photo as the cover. You may let your team move the files using the `reorderable` method:

```php title="app/Admin/ProductResource.php" preview="Three images, each with a handle and buttons to move it up or down."
FileUpload::make($product->images)->reorderable(),
```

Each file gets a handle to drag it by, and buttons that move it up or down. In a [grid](#panel_layout), the buttons move a picture back or forward. The handles also work from the keyboard. Press Space to pick up a file, move it with the arrow keys and press Space again.

You may leave out the buttons using `withoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters:

```php title="app/Admin/ProductResource.php" preview="Three images, each with a handle and no buttons to move it."
FileUpload::make($product->images)->reorderable()->withoutReorderingButtons(),
```

### Adding files to the end

By default, the latest files go to the start of the list. If the first one is your cover, you may add them to the end using `appendFiles`:

```php title="app/Admin/ProductResource.php"
FileUpload::make($product->images)->appendFiles(),
```

### Uploading a few at a time

By default, the browser uploads all the chosen files at once. For a slow connection, you may limit how many files upload together using `maxParallelUploads`:

```php title="app/Admin/ProductResource.php"
FileUpload::make($product->images)->maxParallelUploads(2),
```

You may use `maxParallelUploads` on any upload. The other methods of this section need a list, and the panel doesn't start if a single file has one.

## Choosing where files go

By default, files go to the root of your application's default disk. You may choose another disk using `disk` and a folder using `directory`:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;

FileUpload::make($product->images)->disk('public')->directory('products'),
```

Each file gets a random name, so two uploads never replace each other. To keep the original name, see [file names](#keeping-file-names).

### Public and private files

Files on the disk named `public` have public URLs. On any other disk, the form shows them with signed URLs that work for at least 30 minutes. If another disk is public, such as an S3 bucket, you may say so using `visibility`:

```php title="app/Admin/ProductResource.php"
use Halogen\Files\FileVisibility;

FileUpload::make($product->images)
    ->disk('s3')
    ->directory('products')
    ->visibility(FileVisibility::Public),
```

This only chooses the kind of URL. It doesn't change the permissions of the bucket. To show the bucket's images in the form, allow the disk in your [content security policy](../production/security.md#allowing-the-files-of-a-disk).

The form shows a private file only to a user who may view the record that holds it. For [related records](repeater.md#editing-related-records) that the form edits, the policy of each one decides.

Until someone saves the form, an upload waits on your application's default disk. This disk must be private, or uploads fail. You may choose another one using the panel's `filesDisk` method.

## Limiting what your team may upload

### File types

You may limit the types using `acceptedFileTypes`. Pass MIME types such as `application/pdf`, groups such as `image/*` or extensions such as `pdf`:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;

FileUpload::make($product->manual)->acceptedFileTypes('application/pdf'),
```

The server looks at the content of the file, not only at its name.

The content also decides the extension of the stored file. A type that could run in a browser, such as HTML or SVG, is stored as `.bin`.

### File sizes

The `minSize` and `maxSize` methods take a number of kilobytes, each of 1,024 bytes. This manual may be as large as 20 MB:

```php title="app/Admin/ProductResource.php" preview="An empty Manual field that says it takes a file of up to 20 MB."
FileUpload::make($product->manual)->minSize(10)->maxSize(20_480),
```

The upload also has to fit PHP's own limits, `upload_max_filesize` and `post_max_size`.

### Uploads waiting to be saved

Each user may send 60 uploads per minute. By default, there is no limit on the total size of the files they have waiting to be saved. You may set one in bytes, for all forms together, using the panel's `maxPendingUploadBytes` method:

```php title="app/Providers/AdminPanelProvider.php"
->maxPendingUploadBytes(200 * 1024 * 1024);
```

An upload that goes over it gets a `422` response, and the form shows the error on the file.

## Uploading images

The `image` method only accepts images, and shows a preview of each one:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;

FileUpload::make($product->images)->image(),
```

### Checking the shape and size

If a photo has to fit a place on your site, you may check its proportions using `imageAspectRatio`. The `imageDimensions` method checks its width and height in pixels:

```php title="app/Admin/CategoryResource.php" preview="An empty Image field that asks for an aspect ratio of 16:9 and at least 1200 pixels of width."
FileUpload::make($category->image)->image()->imageAspectRatio('16:9')->imageDimensions(minWidth: 1200),
```

The width and the height each take a minimum and a maximum, and you may set any of the four. This photo must have between 800 and 4,000 pixels on each side:

```php title="app/Admin/CategoryResource.php" preview="An empty Image field that asks for 800 to 4000 pixels of width and of height."
FileUpload::make($category->image)
    ->image()
    ->imageDimensions(minWidth: 800, maxWidth: 4000, minHeight: 800, maxHeight: 4000),
```

The server checks the image after any cropping. The proportions may be off by one pixel, since cropping rounds the size.

### Cropping before the upload

You may let your team crop a photo of the wrong shape instead of refusing it. The `imageEditor` method opens each photo in an editor, where they may also turn and flip it:

```php title="app/Admin/CategoryResource.php"
FileUpload::make($category->image)->imageEditor(),
```

If you set an aspect ratio, the crop keeps it. Otherwise, your team crops as they like. If they close the editor, the photo isn't added.

To offer a few shapes to choose from, use `imageEditorAspectRatios`. The editor opens with the first one, even if the field has an aspect ratio of its own:

```php title="app/Admin/CategoryResource.php"
FileUpload::make($category->image)->imageEditorAspectRatios('16:9', '1:1'),
```

For a round logo or portrait, use `circleCropper`. The corners of the saved image are transparent:

```php title="app/Admin/CategoryResource.php"
FileUpload::make($category->image)->circleCropper(),
```

Both methods also turn on the editor. The server still checks the aspect ratio that you require, so only offer shapes that pass.

### Cropping and resizing automatically

You may also prepare photos without asking. The `automaticallyCropTo` method crops each one around its center. The `automaticallyResizeToWidth` method makes wide photos smaller:

```php title="app/Admin/CategoryResource.php"
FileUpload::make($category->image)->image()->automaticallyCropTo('16:9')->automaticallyResizeToWidth(2400),
```

A photo that is already narrower keeps its size.

The browser does this for JPEG, PNG and WebP images. Other images, such as GIFs, upload as they are. If your site depends on the result, also [check the shape and size](#checking-the-shape-and-size).

### Uploading an avatar

For a profile picture, you may use the `avatar` method. It crops the image to a square of at most 500 pixels and shows it in a circle. The column must hold one file:

```php title="app/Admin/CategoryResource.php" preview="An empty Image field with a round placeholder beside the place to drop an image."
FileUpload::make($category->image)->avatar(),
```

## Changing how files appear

### Showing images in a grid

By default, each file has a row. You may show photos side by side using `panelLayout`:

```php title="app/Admin/ProductResource.php" preview="Three pictures side by side in a grid, each with its name and a delete button."
use Halogen\Form\FileUpload;
use Halogen\Schema\PanelLayout;

FileUpload::make($product->images)->image()->panelLayout(PanelLayout::Grid),
```

To go back to rows, pass `PanelLayout::List`.

### Hiding the previews

If the names are enough, you may leave out the previews using `withoutPreviews`:

```php title="app/Admin/ProductResource.php"
FileUpload::make($product->images)->image()->withoutPreviews(),
```

### Opening and downloading files

You may let your team look at a stored file over the form using `openable`. The `downloadable` method adds a button that downloads it:

```php title="app/Admin/ProductResource.php" preview="A Manual field holding aria-manual.pdf, with buttons to open, download and remove it."
FileUpload::make($product->manual)->openable()->downloadable(),
```

Images, PDFs, audio and video open in the same [viewer as on a View page](../infolists/file-entry.md#opening-a-file), so nobody loses what they have typed. The server finds out the type from the content of the file. For any other type, a download button takes the place of the one that opens it.

For a private file, the buttons only appear if the user may view the record that holds it.

## Limiting what the form offers

If your team should replace a file rather than remove it, you may hide the delete button using `withoutDeleting`:

```php title="app/Admin/ProductResource.php" preview="A Manual field holding a file without a button to remove it."
use Halogen\Form\FileUpload;

FileUpload::make($product->manual)->withoutDeleting(),
```

They may still replace the file, or add others to a list. The field may also stay empty. If a product must have a manual, use `required` as on [any field](fields.md#requiring-a-value).

By default, your team may also paste a file from the clipboard. You may turn this off using `withoutPasting`:

```php title="app/Admin/ProductResource.php"
FileUpload::make($product->manual)->withoutPasting(),
```

## Keeping file names

Since each file gets a random name, you may want to keep the name it had. The `storeFileNamesIn` method saves it in a second column. That column needs a field of its own in the form, such as a [hidden field](hidden.md):

```php title="app/Admin/ProductResource.php" preview="A Manual field showing the original name, Aria Headphones Manual.pdf."
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;

FileUpload::make($product->manual)->storeFileNamesIn($product->manual_name),
Hidden::make($product->manual_name),
```

The form shows the file under this name and uses it for downloads. The second column holds text. For a list of files, cast it to `array`, and it holds each name by its path.

### Choosing the stored name

If the name on the disk matters, pass a function to `fileNameUsing`. It receives the original name and returns the one to store:

```php title="app/Admin/ProductResource.php"
// "Aria Headphones Manual.PDF" becomes "aria-headphones-manual.pdf".
FileUpload::make($product->manual)
    ->fileNameUsing(fn (string $name): string => str_replace(' ', '-', strtolower($name))),
```

Halogen puts each of these files in a random folder of its own, so two files may have the same name.

## Keeping or removing stored files

When someone replaces or removes a file and saves, Halogen deletes the old file from the disk. When a record is permanently deleted, its files are deleted too. If the save or the delete fails, the record keeps its files.

Halogen also deletes files that were uploaded but never saved, after a day. This needs the scheduled `halogen:prune` [command](../production/queues-and-files.md#schedule-halogenprune).

Before it deletes a file, Halogen searches the forms of the resources in the same panel, and keeps a file that another record still uses. It doesn't search other panels, custom pages, other relation managers or your own tables. If one of them uses the same files, you may keep the files of a deleted record using `withoutDeletingFilesWithRecord`:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;

// The confirmation emails of past orders link to the manual.
FileUpload::make($product->manual)->withoutDeletingFilesWithRecord(),
```

## Available methods

A file upload also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Upload | `FileUpload::make` | Upload one file, or several into a list. |
| Count | `minFiles`, `maxFiles` | Limit the number of files. |
| Order | `reorderable`, `withoutReorderingButtons` | Move the files in a list, or by their handles alone. |
| Position | `appendFiles` | Add the latest files to the end. |
| Simultaneous uploads | `maxParallelUploads` | Upload a few files at a time. |
| Place | `disk`, `directory` | Choose the disk and folder. |
| URLs | `visibility` | Use public or signed URLs. |
| Types | `acceptedFileTypes` | Limit the types of file. |
| Size | `minSize`, `maxSize` | Limit each file's size in kilobytes. |
| Waiting uploads | `maxPendingUploadBytes` | Limit each user's unsaved uploads, on the panel. |
| Images | `image` | Accept images and preview them. |
| Shape | `imageAspectRatio`, `imageDimensions` | Check an image's proportions and pixels. |
| Proportions | `'16:9'` | Give a width and a height, such as 16 and 9. |
| Pixels | `minWidth`, `maxWidth`, `minHeight`, `maxHeight` | Limit the width and height. |
| Editor | `imageEditor`, `imageEditorAspectRatios`, `circleCropper` | Crop, turn and flip an image first. |
| Preparation | `automaticallyCropTo`, `automaticallyResizeToWidth` | Crop or scale images in the browser. |
| Avatar | `avatar` | Take one square image and show it round. |
| Layout | `panelLayout` | Show files in rows or a grid. |
| Previews | `withoutPreviews` | Show names without previews. |
| Viewing | `openable`, `downloadable` | Open a stored file over the form, or download it. |
| Removing | `withoutDeleting` | Hide the delete button. |
| Pasting | `withoutPasting` | Ignore pasted files. |
| Original name | `storeFileNamesIn` | Save the name in another column. |
| Stored name | `fileNameUsing` | Choose the name on the disk. |
| Deleted records | `withoutDeletingFilesWithRecord` | Keep files after their record. |
