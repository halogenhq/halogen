<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Items;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

final readonly class MeetupCard extends CustomBlock
{
    public function __construct(public string $city) {}

    public static function id(): string
    {
        return 'meetup-card';
    }

    public static function label(): string
    {
        return 'Meetup card';
    }

    public static function icon(): Icon
    {
        return Icon::CalendarDays;
    }

    public static function form(Columns $block): Form
    {
        return Form::make([TextInput::make($block->city)]);
    }

    public function render(): Htmlable
    {
        return new HtmlString(e($this->city));
    }
}
