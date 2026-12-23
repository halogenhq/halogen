<?php

declare(strict_types=1);

namespace Halogen\Tests\RichContent;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

final readonly class MeetupCard extends CustomBlock
{
    public function __construct(public int $meetup_id, public ?string $note = null) {}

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
        return Form::make([
            TextInput::make($block->meetup_id)->minValue(1)->required(),
            TextInput::make($block->note)->maxLength(20)->nullable(),
        ]);
    }

    public function render(): Htmlable
    {
        return new HtmlString("<article>Meetup {$this->meetup_id}".($this->note === null ? '' : ': '.e($this->note)).'</article>');
    }
}
