<?php

declare(strict_types=1);

use App\Models\Category;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Files\FileVisibility;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Schema\PanelLayout;

$product = new Columns(Product::class);
$category = new Columns(Category::class);

return [
    'forms/file-upload/1' => Form::make([
        // #region forms/file-upload/1
        FileUpload::make($product->manual),
        // #endregion forms/file-upload/1
    ]),
    'forms/file-upload/list' => Form::make([
        // #region forms/file-upload/list
        FileUpload::make($product->images),
        // #endregion forms/file-upload/list
    ]),
    'forms/file-upload/count' => Form::make([
        // #region forms/file-upload/count
        FileUpload::make($product->images)->minFiles(1)->maxFiles(8),
        // #endregion forms/file-upload/count
    ]),
    'forms/file-upload/reorderable' => Form::make([
        // #region forms/file-upload/reorderable
        FileUpload::make($product->images)->reorderable(),
        // #endregion forms/file-upload/reorderable
    ]),
    'forms/file-upload/5' => Form::make([
        // #region forms/file-upload/5
        FileUpload::make($product->images)->reorderableWithButtons(),
        // #endregion forms/file-upload/5
    ]),
    'forms/file-upload/append-files' => Form::make([
        // #region forms/file-upload/append-files
        FileUpload::make($product->images)->appendFiles(),
        // #endregion forms/file-upload/append-files
    ]),
    'forms/file-upload/parallel' => Form::make([
        // #region forms/file-upload/parallel
        FileUpload::make($product->images)->maxParallelUploads(2),
        // #endregion forms/file-upload/parallel
    ]),
    'forms/file-upload/disk' => Form::make([
        // #region forms/file-upload/disk
        FileUpload::make($product->images)->disk('public')->directory('products'),
        // #endregion forms/file-upload/disk
    ]),
    'test-and-deploy/workers/files-1' => Form::make([
        // #region test-and-deploy/workers/files-1
        FileUpload::make($product->images)->image()->disk('public')->directory('products')->maxFiles(8),
        // #endregion test-and-deploy/workers/files-1
    ]),
    'forms/file-upload/3' => Form::make([
        // #region forms/file-upload/3
        FileUpload::make($product->images)
            ->disk('s3')
            ->directory('products')
            ->visibility(FileVisibility::Public),
        // #endregion forms/file-upload/3
    ]),
    'forms/file-upload/types' => Form::make([
        // #region forms/file-upload/types
        FileUpload::make($product->manual)->acceptedFileTypes('application/pdf'),
        // #endregion forms/file-upload/types
    ]),
    'forms/file-upload/sizes' => Form::make([
        // #region forms/file-upload/sizes
        FileUpload::make($product->manual)->minSize(10)->maxSize(20_480),
        // #endregion forms/file-upload/sizes
    ]),
    'forms/file-upload/image' => Form::make([
        // #region forms/file-upload/image
        FileUpload::make($product->images)->image(),
        // #endregion forms/file-upload/image
    ]),
    'forms/file-upload/4' => Form::make([
        // #region forms/file-upload/4
        FileUpload::make($category->image)->image()->imageAspectRatio('16:9')->imageDimensions(minWidth: 1200),
        // #endregion forms/file-upload/4
    ]),
    'forms/file-upload/image-dimensions' => Form::make([
        // #region forms/file-upload/image-dimensions
        FileUpload::make($category->image)
            ->image()
            ->imageDimensions(minWidth: 800, maxWidth: 4000, minHeight: 800, maxHeight: 4000),
        // #endregion forms/file-upload/image-dimensions
    ]),
    'forms/file-upload/image-editor' => Form::make([
        // #region forms/file-upload/image-editor
        FileUpload::make($category->image)->imageEditor(),
        // #endregion forms/file-upload/image-editor
    ]),
    'forms/file-upload/editor-ratios' => Form::make([
        // #region forms/file-upload/editor-ratios
        FileUpload::make($category->image)->imageEditorAspectRatios('16:9', '1:1'),
        // #endregion forms/file-upload/editor-ratios
    ]),
    'forms/file-upload/circle-cropper' => Form::make([
        // #region forms/file-upload/circle-cropper
        FileUpload::make($category->image)->circleCropper(),
        // #endregion forms/file-upload/circle-cropper
    ]),
    'forms/file-upload/crop-and-resize' => Form::make([
        // #region forms/file-upload/crop-and-resize
        FileUpload::make($category->image)->image()->automaticallyCropTo('16:9')->automaticallyResizeToWidth(2400),
        // #endregion forms/file-upload/crop-and-resize
    ]),
    'forms/file-upload/avatar' => Form::make([
        // #region forms/file-upload/avatar
        FileUpload::make($category->image)->avatar(),
        // #endregion forms/file-upload/avatar
    ]),
    'forms/file-upload/grid' => Form::make([
        // #region forms/file-upload/grid
        FileUpload::make($product->images)->image()->panelLayout(PanelLayout::Grid),
        // #endregion forms/file-upload/grid
    ]),
    'forms/file-upload/without-previews' => Form::make([
        // #region forms/file-upload/without-previews
        FileUpload::make($product->images)->image()->withoutPreviews(),
        // #endregion forms/file-upload/without-previews
    ]),
    'forms/file-upload/links' => Form::make([
        // #region forms/file-upload/links
        FileUpload::make($product->manual)->openable()->downloadable(),
        // #endregion forms/file-upload/links
    ]),
    'forms/file-upload/without-deleting' => Form::make([
        // #region forms/file-upload/without-deleting
        FileUpload::make($product->manual)->withoutDeleting(),
        // #endregion forms/file-upload/without-deleting
    ]),
    'forms/file-upload/without-pasting' => Form::make([
        // #region forms/file-upload/without-pasting
        FileUpload::make($product->manual)->withoutPasting(),
        // #endregion forms/file-upload/without-pasting
    ]),
    'forms/file-upload/file-names' => Form::make([
        // #region forms/file-upload/file-names
        FileUpload::make($product->manual)->storeFileNamesIn($product->manual_name),
        Hidden::make($product->manual_name),
        // #endregion forms/file-upload/file-names
    ]),
    'forms/file-upload/6' => Form::make([
        // #region forms/file-upload/6
        // "Aria Headphones Manual.PDF" becomes "aria-headphones-manual.pdf".
        FileUpload::make($product->manual)
            ->fileNameUsing(fn (string $name): string => str_replace(' ', '-', strtolower($name))),
        // #endregion forms/file-upload/6
    ]),
    'forms/file-upload/8' => Form::make([
        // #region forms/file-upload/8
        // The confirmation emails of past orders link to the manual.
        FileUpload::make($product->manual)->withoutDeletingFilesWithRecord(),
        // #endregion forms/file-upload/8
    ]),
];
