<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\RichContent\CustomBlock;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

/** A block whose form asks for what only a resource's own form has. */
final readonly class FaultyBlock extends CustomBlock
{
    public function __construct(public int $size, public ?string $photo = null) {}

    public static function id(): string
    {
        return 'faulty';
    }

    public static function label(): string
    {
        return 'Faulty';
    }

    public static function form(Columns $block): Form
    {
        return Form::make([FileUpload::make($block->photo)]);
    }

    public function render(): Htmlable
    {
        return new HtmlString('');
    }
}
