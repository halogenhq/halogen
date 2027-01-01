<?php

declare(strict_types=1);

use App\Models\Order;
use App\Models\Product;
use Docs\Forms\RichEditor\ProductResource;
use Docs\RichText\ProductCard;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Files\FileVisibility;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\RichEditorNode;
use Halogen\Form\Slot;
use Halogen\Form\ToolbarButtonGroup;
use Halogen\RichContent\RichContentExtension;
use Halogen\RichContent\TextColor;
use Halogen\Schema\Icon;
use Halogen\Schema\RichEditorTool;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'forms/rich-editor/1' => (new ProductResource)->form($product),
    'forms/rich-editor/3' => Form::make([
        // #region forms/rich-editor/3
        RichEditor::make($product->description)->nullable()->toolbarButtons([
            [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
            [RichEditorTool::BulletList, RichEditorTool::OrderedList],
        ]),
        // #endregion forms/rich-editor/3
    ]),
    'forms/rich-editor/5' => Form::make([
        // #region forms/rich-editor/5
        RichEditor::make($product->description)->nullable()->withoutToolbarButtons(
            RichEditorTool::Subscript,
            RichEditorTool::Superscript,
        ),
        // #endregion forms/rich-editor/5
    ]),
    'forms/rich-editor/4' => Form::make([
        // #region forms/rich-editor/4
        RichEditor::make($product->description)->nullable()->toolbarButtons([
            [RichEditorTool::Bold, RichEditorTool::Italic],
            [
                ToolbarButtonGroup::make('Heading', [RichEditorTool::H2, RichEditorTool::H3])
                    ->icon(Icon::Type)
                    ->textualButtons(),
                ToolbarButtonGroup::make('Alignment', [
                    RichEditorTool::AlignStart,
                    RichEditorTool::AlignCenter,
                    RichEditorTool::AlignEnd,
                ]),
            ],
        ]),
        // #endregion forms/rich-editor/4
    ]),
    'forms/rich-editor/6' => Form::make([
        // #region forms/rich-editor/6
        RichEditor::make($product->description)->nullable()
            ->toolbarButtons([
                [RichEditorTool::Bold, RichEditorTool::Italic],
                [RichEditorTool::Table],
            ])
            ->floatingToolbar(
                RichEditorNode::Table,
                RichEditorTool::TableAddRowAfter,
                RichEditorTool::TableDeleteRow,
                RichEditorTool::TableToggleHeaderRow,
            ),
        // #endregion forms/rich-editor/6
    ]),
    'forms/rich-editor/without-sticky-toolbar' => Form::make([
        // #region forms/rich-editor/without-sticky-toolbar
        RichEditor::make($product->description)->nullable()->withoutStickyToolbar(),
        // #endregion forms/rich-editor/without-sticky-toolbar
    ]),
    'forms/rich-editor/max-length' => Form::make([
        // #region forms/rich-editor/max-length
        RichEditor::make($product->description)->nullable()
            ->maxLength(300)
            ->belowContent(Slot::characterCount()),
        // #endregion forms/rich-editor/max-length
    ]),
    'forms/rich-editor/8' => Form::make([
        // #region forms/rich-editor/8
        RichEditor::make($product->description)->nullable()
            ->minHeight('16rem')
            ->maxHeight('40rem'),
        // #endregion forms/rich-editor/8
    ]),
    'forms/rich-editor/7' => Form::make([
        // #region forms/rich-editor/7
        RichEditor::make($product->description)->nullable()
            ->toolbarButtons([[RichEditorTool::Bold, RichEditorTool::TextColor]])
            ->textColors(
                TextColor::make('brand', '#3654d5', '#9aaef5')->label('Brand'),
                TextColor::make('sale', '#dc2626', '#f87171')->label('Sale'),
            ),
        // #endregion forms/rich-editor/7
    ]),
    'forms/rich-editor/link-protocols' => Form::make([
        // #region forms/rich-editor/link-protocols
        RichEditor::make($product->description)->nullable()->linkProtocols('sms'),
        // #endregion forms/rich-editor/link-protocols
    ]),
    'forms/rich-editor/attachment-limits' => Form::make([
        // #region forms/rich-editor/attachment-limits
        RichEditor::make($product->description)->nullable()
            ->fileAttachmentsAcceptedFileTypes('image/jpeg', 'image/png')
            ->fileAttachmentsMaxSize(4_096),
        // #endregion forms/rich-editor/attachment-limits
    ]),
    'forms/rich-editor/9' => Form::make([
        // #region forms/rich-editor/9
        RichEditor::make($product->description)->nullable()
            ->fileAttachmentsDisk('s3')
            ->fileAttachmentsDirectory('products/descriptions')
            ->fileAttachmentsVisibility(FileVisibility::Public),
        // #endregion forms/rich-editor/9
    ]),
    'forms/rich-editor/resizable-images' => Form::make([
        // #region forms/rich-editor/resizable-images
        RichEditor::make($product->description)->nullable()->resizableImages(),
        // #endregion forms/rich-editor/resizable-images
    ]),
    'forms/rich-editor/without-deleting-files' => Form::make([
        // #region forms/rich-editor/without-deleting-files
        RichEditor::make($product->description)->nullable()->withoutDeletingFilesWithRecord(),
        // #endregion forms/rich-editor/without-deleting-files
    ]),
    'forms/rich-editor/11' => Form::make([
        // #region forms/rich-editor/11
        RichEditor::make($product->description)->nullable()
            ->toolbarButtons([
                [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                [RichEditorTool::CustomBlocks],
            ])
            ->customBlocks(ProductCard::class),
        // #endregion forms/rich-editor/11
    ]),
    'forms/rich-editor/12' => Form::make([
        // #region forms/rich-editor/12
        RichEditor::make($order->notes)->nullable()->mentions(
            Product::class,
            fn (Columns $product) => $product->name,
            fn (Columns $product): array => [$product->name, $product->sku],
        ),
        // #endregion forms/rich-editor/12
    ]),
    'forms/rich-editor/14' => Form::make([
        // #region forms/rich-editor/14
        RichEditor::make($product->description)->nullable()->extensions(
            RichContentExtension::make('callouts')
                ->element('aside', 'data-tone')
                ->node('callout', 'tone'),
        ),
        // #endregion forms/rich-editor/14
    ]),
    'forms/rich-editor/15' => Form::make([
        // #region forms/rich-editor/15
        RichEditor::make($product->description)->nullable()->collaborative(),
        // #endregion forms/rich-editor/15
    ]),
    'forms/rich-editor/block-entry' => Infolist::make([
        // #region forms/rich-editor/block-entry
        TextEntry::make($product->description)
            ->html()
            ->customBlocks(ProductCard::class),
        // #endregion forms/rich-editor/block-entry
    ]),
];
