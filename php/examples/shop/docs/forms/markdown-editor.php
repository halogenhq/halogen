<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\MarkdownEditor;
use Halogen\Schema\MarkdownEditorTool;
use Illuminate\Support\Facades\Auth;

// The application makes the images' disk public.
config(['filesystems.disks.s3.visibility' => 'public']);

$order = new Columns(Order::class);

return [
    'forms/rich-editor/markdown-editor-1' => Form::make([
        // #region forms/rich-editor/markdown-editor-1
        MarkdownEditor::make($order->notes)->nullable(),
        // #endregion forms/rich-editor/markdown-editor-1
    ]),
    'forms/rich-editor/markdown-editor-toolbar' => Form::make([
        // #region forms/rich-editor/markdown-editor-toolbar
        MarkdownEditor::make($order->notes)->nullable()->toolbarButtons([
            [MarkdownEditorTool::Bold, MarkdownEditorTool::Italic, MarkdownEditorTool::Link],
            [MarkdownEditorTool::BulletList, MarkdownEditorTool::OrderedList],
        ]),
        // #endregion forms/rich-editor/markdown-editor-toolbar
    ]),
    'forms/rich-editor/markdown-editor-3' => Form::make([
        // #region forms/rich-editor/markdown-editor-3
        MarkdownEditor::make($order->notes)->nullable()->withoutToolbarButtons(
            MarkdownEditorTool::Table,
            MarkdownEditorTool::CodeBlock,
        ),
        // #endregion forms/rich-editor/markdown-editor-3
    ]),
    'forms/rich-editor/markdown-editor-4' => Form::make([
        // #region forms/rich-editor/markdown-editor-4
        MarkdownEditor::make($order->notes)->nullable()
            ->minHeight('8rem')
            ->maxHeight('24rem'),
        // #endregion forms/rich-editor/markdown-editor-4
    ]),
    'forms/rich-editor/markdown-editor-length' => Form::make([
        // #region forms/rich-editor/markdown-editor-length
        MarkdownEditor::make($order->notes)->nullable()->maxLength(5_000),
        // #endregion forms/rich-editor/markdown-editor-length
    ]),
    'forms/rich-editor/markdown-editor-6' => Form::make([
        // #region forms/rich-editor/markdown-editor-6
        MarkdownEditor::make($order->notes)->nullable()->default('**Gift wrap:** no'),
        // #endregion forms/rich-editor/markdown-editor-6
    ]),
    'forms/rich-editor/markdown-editor-7' => Form::make([
        // #region forms/rich-editor/markdown-editor-7
        MarkdownEditor::make($order->notes)->nullable()
            ->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name.'.'),
        // #endregion forms/rich-editor/markdown-editor-7
    ]),
    'forms/rich-editor/markdown-editor-5' => Form::make([
        // #region forms/rich-editor/markdown-editor-5
        MarkdownEditor::make($order->notes)->nullable()->toolbarButtons([
            [MarkdownEditorTool::Bold, MarkdownEditorTool::Link],
            [MarkdownEditorTool::AttachFiles],
        ]),
        // #endregion forms/rich-editor/markdown-editor-5
    ]),
    'forms/rich-editor/markdown-editor-images' => Form::make([
        // #region forms/rich-editor/markdown-editor-images
        MarkdownEditor::make($order->notes)->nullable()
            ->toolbarButtons([[MarkdownEditorTool::Bold, MarkdownEditorTool::AttachFiles]])
            ->fileAttachmentsDisk('s3')
            ->fileAttachmentsDirectory('orders/notes')
            ->fileAttachmentsAcceptedFileTypes('image/jpeg', 'image/png')
            ->fileAttachmentsMaxSize(8_192)
            ->withoutDeletingFilesWithRecord(),
        // #endregion forms/rich-editor/markdown-editor-images
    ]),
];
