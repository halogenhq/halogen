<?php

declare(strict_types=1);

namespace App\Admin\Blocks;

use App\Models\Meetup;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Contracts\View\View;
use Illuminate\Support\HtmlString;

/** Invites a post's readers to a meetup to come. */
final readonly class MeetupCard extends CustomBlock
{
    public function __construct(public int $meetup_id) {}

    public static function id(): string
    {
        return 'meetup-card';
    }

    public static function label(): string
    {
        return __('Meetup card');
    }

    public static function icon(): Icon
    {
        return Icon::CalendarDays;
    }

    public static function form(Columns $block): Form
    {
        $upcoming = Meetup::query()->where('starts_at', '>=', now())->whereNull('cancelled_at')->oldest('starts_at')->get();

        return Form::make([
            Select::make($block->meetup_id)
                ->label(__('Meetup'))
                ->options($upcoming->mapWithKeys(fn (Meetup $meetup): array => [$meetup->id => $meetup->title])->all())
                ->required(),
        ]);
    }

    /** A deleted meetup leaves nothing in the article. */
    public function render(): Htmlable
    {
        $meetup = Meetup::query()->with('venue')->find($this->meetup_id);

        return $meetup === null ? new HtmlString : new HtmlString($this->card($meetup)->render());
    }

    private function card(Meetup $meetup): View
    {
        return view('blocks.meetup-card', ['meetup' => $meetup, 'startsAt' => $meetup->starts_at->setTimezone('Asia/Ho_Chi_Minh')]);
    }
}
