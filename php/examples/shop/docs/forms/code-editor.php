<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\CodeEditor;
use Halogen\Form\Form;
use Halogen\Schema\Language;

$product = new Columns(Product::class);

return [
    'forms/rich-editor/code-editor-1' => Form::make([
        // #region forms/rich-editor/code-editor-1
        CodeEditor::make($product->structured_data)->nullable(),
        // #endregion forms/rich-editor/code-editor-1
    ]),
    'forms/rich-editor/code-editor-language' => Form::make([
        // #region forms/rich-editor/code-editor-language
        CodeEditor::make($product->structured_data)->nullable()->language(Language::Json),
        // #endregion forms/rich-editor/code-editor-language
    ]),
    'forms/rich-editor/code-editor-3' => Form::make([
        // #region forms/rich-editor/code-editor-3
        CodeEditor::make($product->structured_data)
            ->nullable()
            ->language(Language::Json)
            ->default('{ "@context": "https://schema.org" }'),
        // #endregion forms/rich-editor/code-editor-3
    ]),
];
