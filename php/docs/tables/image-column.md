# Image Column

Show photos from URLs, a storage disk or another service, crop, stack and describe them, and open them over the list.

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field to `ImageColumn::make`, describe the photos using `alt` and name the storage disk that holds them using `disk`:

```php title="app/Admin/ProductResource.php" preview="Two pairs of headphones side by side in the Images column."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;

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

    public function table(Columns $product): Table
    {
        return Table::make([
            ImageColumn::make($product->images)->alt('Product photo')->disk('public'),
        ]);
    }
}
```

A screen reader announces the description in place of each photo. If the row already says what the photo shows, you may use `decorative` to let screen readers skip it:

```php title="app/Admin/ProductResource.php"
ImageColumn::make($product->images)->decorative()->disk('public')->limit(1),
```

Use either `alt` or `decorative`. Halogen checks the choice when the panel starts.

To change the heading or choose who may see the photos, see [columns](columns.md).

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk, and Halogen turns it into a URL. Pass the same disk to `disk`. If the values are already URLs, leave it out.

By default, files on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs. On other disks, Halogen signs URLs that last 30 minutes, and only sends them for records the user may view.

If you keep public photos on another disk, you may ask for public URLs using `visibility`:

```php title="app/Admin/ProductResource.php"
use Halogen\Files\FileVisibility;
use Halogen\Table\ImageColumn;

ImageColumn::make($product->images)
    ->alt('Product photo')
    ->disk('s3')
    ->visibility(FileVisibility::Public),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

A related record's photos need a disk with public URLs. Otherwise, the panel won't start.

### Showing a fallback image

By default, a row without a photo shows a gray square with an image icon, and a row whose list is empty shows a dash. You may show a picture instead using `defaultUrl`. Here, `$noPhoto` holds a URL such as `/images/no-photo.svg`:

```php title="app/Admin/ProductResource.php" preview="An Images column with headphones in the first row and a gray placeholder picture in the second."
ImageColumn::make($product->images)->alt('Product photo')->disk('public')->defaultUrl($noPhoto),
```

The fallback is always a URL, even if the photos come from a disk.

## Loading photos from elsewhere

The photos may live outside the record's own columns, such as in the service of your photo studio or in the table of a [plugin](../plugins/index.md). You may load the photos of a whole page at once using `ImageColumn::loaded`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\ImageColumn;
use Halogen\Table\TextColumn;

TextColumn::make($product->name),
ImageColumn::loaded('studio_photos', StudioPhotos::of(...))->square()->limit(3),
```

```php title="app/Admin/StudioPhotos.php"
use App\Models\Product;
use Halogen\Files\NamedImage;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Http;

/** The photos that the studio keeps of each product. */
final class StudioPhotos
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<NamedImage>>
     */
    public static function of(Collection $products): array
    {
        /** @var array<int, list<array{name: string, url: string|null}>> $photos */
        $photos = Http::post('https://api.studio.example/photos', ['products' => $products->modelKeys()])->throw()->json();

        return array_map(fn (array $of): array => array_map(fn (array $photo): NamedImage => new NamedImage($photo['name'], $photo['url']), $of), $photos);
    }
}
```

The first argument names the column. The second is a function, which receives the records of the page and returns the photos of each record by its key.

Each photo has a name, which a screen reader announces, so you don't need `alt`. It also has the URL to show. A file without a URL, such as a PDF, shows as an icon.

The rows appear before the photos arrive. Since the photos have their own URLs, the methods that need a disk don't apply here. You also can't sort by this column. In a relation manager or a table widget, the photos load with the rows.

The column loads the photos for everyone who sees the list. If only some users may see them, use `visibleFor`.

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using `imageHeight` and `imageWidth`:

```php title="app/Admin/ProductResource.php" preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."
use Halogen\Table\ImageColumn;

ImageColumn::make($product->images)->alt('Product photo')->disk('public')->imageHeight(48)->imageWidth(72),
```

To give both sides the same length, use `imageSize`. If the field holds a list, you may also show the first few photos and count the others using `limit`:

```php title="app/Admin/ProductResource.php" preview="A 32-pixel thumbnail followed by a count of two more photos."
ImageColumn::make($product->images)->alt('Product photo')->disk('public')->imageSize(32)->limit(1),
```

## Showing several photos

To stack, limit or wrap photos, the field must hold a list.

You may crop each photo to a square using `square`. If there are several photos, `stacked` overlaps them to save space:

```php title="app/Admin/ProductResource.php" preview="A Photos column with two overlapping square thumbnails and a count of one more photo."
use Halogen\Table\ImageColumn;

ImageColumn::make($product->images)
    ->label('Photos')
    ->alt('Product photo')
    ->disk('public')
    ->square()
    ->stacked()
    ->limit(2),
```

### Overlapping round photos

To crop photos to circles, use `circular`. By default, each stacked photo overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both using `overlap` and `ring`. The ring may be between 0 and 8 pixels wide:

```php title="app/Admin/ProductResource.php" preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."
ImageColumn::make($product->images)
    ->alt('Product photo')
    ->disk('public')
    ->circular()
    ->stacked()
    ->overlap(12)
    ->ring(3),
```

### Wrapping onto another line

If you want to see each photo in full, you may let them continue on another line using `wrap`:

```php title="app/Admin/ProductResource.php" preview="Aria Wireless Headphones beside three square thumbnails, with two on the first line and one below."
ImageColumn::make($product->images)->alt('Product photo')->disk('public')->square()->width('8rem')->wrap(),
```

## Choosing the photo on a card

When the table shows [cards](columns.md#cards), a card uses the first image column that isn't hidden by default. If you choose which columns appear on the card, give the image a place too. The `cardImage` method puts the first photo beside the title:

```php title="app/Admin/ProductResource.php" preview="Photos and the name Aria Wireless Headphones. On a narrow screen, the first photo sits beside the name on a card."
use Halogen\Table\ImageColumn;
use Halogen\Table\TextColumn;

ImageColumn::make($product->images)->alt('Product photo')->disk('public')->cardImage(),
TextColumn::make($product->name)->cardTitle(),
```

## Opening the photos

You may let your team open a photo in full size over the list using `openable`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\ImageColumn;

ImageColumn::make($product->images)->alt('Product photo')->disk('public')->openable(),
```

A click on a photo then opens the photo and not the record. In the viewer, your team may zoom in, download the photo and walk through the others of the same row with the arrow keys. A stack of photos opens at the first one. The [file entry](../infolists/file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. This costs one read from the disk for each photo in the list, so show fewer rows on a page if the disk is remote.

This method needs a disk or a visibility. The panel won't start without one.

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Images | `ImageColumn::make` | Read one image or a list. |
| Images from elsewhere | `ImageColumn::loaded` | Load the images of a page in one call. |
| Description | `alt`, `decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Fallback | `defaultUrl` | Show an image when the field is empty. |
| Dimensions | `imageHeight`, `imageWidth`, `imageSize` | Set one or both dimensions in pixels. |
| Shape | `square`, `circular` | Crop images to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | Overlap photos and set the space around each one. |
| Limit | `limit` | Show the first photos and count the rest. |
| Wrapping | `wrap` | Let images continue on another line. |
| Viewer | `openable` | Open a photo over the list. |
| Card | `cardImage` | Use the first image beside the card title. |
