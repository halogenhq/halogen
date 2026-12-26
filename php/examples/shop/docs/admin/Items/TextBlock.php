<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/builder-2
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\MarkdownEditor;

final readonly class TextBlock implements Input
{
    public function __construct(public string $content) {}

    /**
     * @param  Columns<self>  $text
     * @return list<Field>
     */
    public static function fields(Columns $text): array
    {
        return [MarkdownEditor::make($text->content)->required()];
    }
}
// #endregion forms/repeater/builder-2
