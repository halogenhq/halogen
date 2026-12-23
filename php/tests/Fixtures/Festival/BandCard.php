<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

final readonly class BandCard extends CustomBlock
{
    public function __construct(public string $name, public ?string $caption = null) {}

    public static function id(): string
    {
        return 'band-card';
    }

    public static function label(): string
    {
        return 'Band card';
    }

    public static function icon(): Icon
    {
        return Icon::Star;
    }

    public static function form(Columns $block): Form
    {
        return Form::make([TextInput::make($block->name)->required()->maxLength(20), TextInput::make($block->caption)]);
    }

    public function render(): Htmlable
    {
        return new HtmlString('<b>'.e($this->name).'</b>');
    }
}
