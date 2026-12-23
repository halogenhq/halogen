<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Models\AgendaItem;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Support\Carbon;

/** A meetup's programme at a glance, whose end the venue's booking has to cover. */
final class AgendaOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $slots = $context->scope(AgendaItem::query())->get();
        $confirmed = $slots->where('confirmed', true)->count();
        $ends = $slots->max(fn (AgendaItem $slot): Carbon => Carbon::parse($slot->starts_at)->addMinutes($slot->minutes ?? 0));

        return StatsOverview::make([
            Stat::make(__('Slots'), $slots->count())->icon(Icon::ListOrdered),
            Stat::make(__('Confirmed'), $confirmed)->icon(Icon::CircleCheck)->color($confirmed === $slots->count() ? Color::Success : Color::Warning),
            ...$ends instanceof Carbon ? [Stat::make(__('Ends at'), $ends->format('H:i'))->icon(Icon::Clock)] : [],
        ]);
    }
}
