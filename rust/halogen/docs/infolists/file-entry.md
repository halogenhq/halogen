# File Entry

List a record's files with their name, type and size, and open them without leaving the page.

## Introduction

A file entry lists the files of a record, such as a product's manual. Pass the field that holds the path to `FileEntry::new` and name the file's disk using `disk`:

```rs title="src/admin/resources/products.rs" preview="A Manual entry that lists 9f2c61d4.pdf, a PDF of 1.2 MB, with a button to download it."
use halogen::entries::{FileEntry, Infolist};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([FileEntry::new(Product::manual).disk("public")])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

Your team sees the name, type and size of the file. If they click the name, [the file opens over the page](#opening-a-file).

If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value). If the file is gone from the disk, the entry shows its name and says that it's missing.

## Listing several files

To list several files, pass a field that holds a list. A [file upload](../forms/file-upload.md#multiple) saves this kind of field:

```rs title="src/admin/resources/products.rs" preview="An Images entry that lists aria-front.png, aria-side.png and aria-case.png with their sizes."
FileEntry::new(Product::images).disk("public"),
```

If you'd rather show the pictures themselves, use an [image entry](image-entry.md).

## Showing the original names

A file upload gives each file a random name. If yours [keeps the original names](../forms/file-upload.md#keeping-file-names) in another column, you may show them using `file_names`:

```rs title="src/admin/resources/products.rs" preview="A Manual entry that lists Aria Headphones Manual.pdf, a PDF of 1.2 MB, with a button to download it."
FileEntry::new(Product::manual)
    .disk("public")
    .file_names(Product::manual_name),
```

The file also has this name when someone downloads it.

## Loading files from elsewhere

A product's certificates may be in a directory or a table of their own, and not in one of the product's fields. You may list them using `FileEntry::loaded`. Give the entry a name, a function that returns the key to look up and one that loads the files:

```rs title="src/admin/resources/products.rs"
use std::collections::HashMap;

use halogen::entries::{EntryFile, FileEntry, Infolist};
use laravel::storage;
use laravel::stream::TryStreamExt;

use crate::models::Product;

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([FileEntry::loaded(
        "certificates",
        |product: &Product| product.id,
        certificates,
    )
    .disk("local")])
}

async fn certificates(
    products: Vec<i64>,
) -> laravel::Result<HashMap<i64, Vec<EntryFile>>> {
    let disk = storage::disk("local")?;
    let mut files = HashMap::new();
    for id in products {
        let paths: Vec<String> = disk
            .files(&format!("certificates/{id}"))
            .try_collect()
            .await?;
        let named = paths.into_iter().zip(1..).map(|(path, place)| {
            EntryFile::new(path).name(format!("Certificate {place}.pdf"))
        });
        files.insert(id, named.collect());
    }
    Ok(files)
}
```

An `EntryFile` holds the path on the entry's disk and the name that your team sees. Without a name, the entry shows the last part of the path. The files appear in the order that you return them.

If the answer leaves the key out, the entry shows its placeholder.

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

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes. If someone leaves the page open for longer, the panel asks for fresh URLs before it opens or downloads a file.

If you keep public files on another disk, you may say so using `visibility`:

```rs title="src/admin/resources/products.rs"
FileEntry::new(Product::manual)
    .disk("s3")
    .visibility(FileVisibility::Public),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

## Where you may use a file entry

A file entry works in the infolist of a [View page](../resources/viewing-records.md). The policy's `view` ability decides who sees the record and its files.

You may put it in a section, a tab or a [repeatable entry](repeatable-entry.md). The panel won't start if you put one in a table row's infolist or an action's modal, and the compiler rejects one in a form.

The name of the file opens the viewer, so the entry can't also be a [link](entries.md#linking-a-value).

If your team should change the files, use a [file upload](../forms/file-upload.md) in the form.

## Available methods

A file entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Files | `FileEntry::new` | List one file or several. |
| Files from elsewhere | `FileEntry::loaded`, `EntryFile::new`, `name` | List the files that your function returns. |
| Storage | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Names | `file_names` | Show the names that the files had when they were uploaded. |
