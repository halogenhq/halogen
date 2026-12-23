---
title: File Entry
description: List a record's files with their name, type and size, and open them without leaving the page.
type: reference
related:
  - infolists/image-entry
  - forms/file-upload
  - production/security
api:
  rust: halogen::entries::FileEntry
  go: halogenhq.dev/halogen/entries.FileEntry
---

## Introduction

A file entry lists the files of a record, such as a product's manual. Pass the field that holds the path to :rust[`FileEntry::new`]:go[`entries.NewFileEntry`]:php[`FileEntry::make`] and say which disk the file is on using :rust[`disk`]:go[`Disk`]:php[`disk`]:

::include[../../rust/examples/shop/docs/infolists/src/file_entry.rs#infolists/file-entry/manual]{meta='title="src/admin/resources/products.rs" preview="A Manual entry that lists 9f2c61d4.pdf, a PDF of 1.2 MB, with a button to download it."'}

::include[../../go/examples/shop/docs/infolists/file-entry/admin/products.go#infolists/file-entry/manual]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/file-entry.php#infolists/file-entry/manual]{meta='title="app/Admin/ProductResource.php"'}

Your team sees the name, type and size of the file. If they click the name, [the file opens over the page](#opening-a-file).

If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value). If the file is gone from the disk, the entry shows its name and says that it's missing.

## Listing several files

To list several files, pass a field that holds a list. This is the same kind of field that a [file upload](../forms/file-upload.md#multiple) saves:

::include[../../rust/examples/shop/docs/infolists/src/file_entry.rs#infolists/file-entry/list]{meta='title="src/admin/resources/products.rs" preview="An Images entry that lists aria-front.png, aria-side.png and aria-case.png with their sizes."'}

::include[../../go/examples/shop/docs/infolists/file-entry/admin/products.go#infolists/file-entry/list]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/file-entry.php#infolists/file-entry/list]{meta='title="app/Admin/ProductResource.php"'}

If you'd rather show the pictures themselves, use an [image entry](image-entry.md).

## Showing the original names

A file upload gives each file a random name. If yours [keeps the original names](../forms/file-upload.md#keeping-file-names) in another column, you may show them using :rust[`file_names`]:go[`FileNames`]:php[`fileNames`]:

::include[../../rust/examples/shop/docs/infolists/src/file_entry.rs#infolists/file-entry/file-names]{meta='title="src/admin/resources/products.rs" preview="A Manual entry that lists Aria Headphones Manual.pdf, a PDF of 1.2 MB, with a button to download it."'}

::include[../../go/examples/shop/docs/infolists/file-entry/admin/products.go#infolists/file-entry/file-names]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/file-entry.php#infolists/file-entry/file-names]{meta='title="app/Admin/ProductResource.php"'}

A download has this name too.

## Opening a file

Images, PDFs, audio and video open in a viewer over the page. Your team may zoom an image, walk through the files with the arrow keys, download the file or open it in another tab. When they close the viewer, they're back where they were.

Every other type of file, such as a spreadsheet, only downloads.

The [image entry](image-entry.md#opening-the-photos), the [image column](../tables/image-column.md#opening-the-photos) and the [file upload](../forms/file-upload.md#opening-and-downloading-files) open their files in the same viewer.

### Which files open

The server reads the first bytes of each file to learn its type. It doesn't trust the name, because anyone can call a web page `invoice.pdf`. These types open:

| Kind | Types |
|---|---|
| Images | PNG, JPEG, GIF, WebP, AVIF |
| Documents | PDF |
| Audio | MP3, M4A, WAV, Ogg, FLAC |
| Video | MP4, WebM, QuickTime |

HTML, SVG and XML files never open, since they can run scripts. Your team may still download them.

Some browsers can't play every type of video, and most phones show no PDF inside a page. The viewer then says so and offers the download.

Each file costs one read from its disk every time the page opens. This takes longer on a remote disk, so keep long lists of files off the View page.

### Files on another address

The panel serves PDFs itself. The browser loads images, audio and video from the disk, so a disk with an address of its own, such as an S3 bucket, needs an entry in your [content security policy](../production/security.md#allowing-another-address). Allow the address for images, and for audio and video if you keep any there.

## Choosing the kind of URL

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes. If someone leaves the page open for longer, the panel asks for fresh URLs before it opens or downloads a file.

If you keep public files on another disk, you may say so using :rust[`visibility`]:go[`Visibility`]:php[`visibility`]:

::include[../../rust/examples/shop/docs/infolists/src/file_entry.rs#infolists/file-entry/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/file-entry/admin/products.go#infolists/file-entry/visibility]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/file-entry.php#infolists/file-entry/visibility]{meta='title="app/Admin/ProductResource.php"'}

If you set the visibility without naming a disk, Halogen uses the default disk.

## Where you may use a file entry

:::rust
A file entry works in the infolist of a [View page](../resources/viewing-records.md), where the policy's `view` ability decides who sees the record and its files. You may put it in a section, a tab or a [repeatable entry](repeatable-entry.md).
:::

:::go
A file entry works in the infolist of a [View page](../resources/viewing-records.md), where the policy's `view` ability decides who sees the record and its files. You may put it in a section, a tab or a [repeatable entry](repeatable-entry.md).
:::

:::rust
The panel won't start if you put one in a table row's infolist, an action's modal or a form. In a form, use a [file upload](../forms/file-upload.md).
:::

:::go
The panel won't start if you put one in a table row's infolist, an action's modal or a form. In a form, use a [file upload](../forms/file-upload.md).
:::

:::rust
The name of the file opens the viewer, so the entry can't also be a [link](entries.md#linking-a-value).
:::

:::go
The name of the file opens the viewer, so the entry can't also be a [link](entries.md#linking-a-value).
:::

:::php
A file entry works in the infolist of a [View page](../resources/viewing-records.md), where the policy's `view` ability decides who sees the record and its files. In a form, use a [file upload](../forms/file-upload.md).
:::

## Available methods

A file entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Files | `FileEntry::new` | `NewFileEntry` | `FileEntry::make` | List one file or several. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Names | `file_names` | `FileNames` | `fileNames` | Show the names that the files had when they were uploaded. |
