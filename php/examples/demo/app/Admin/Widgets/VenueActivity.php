<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\MeetupResource;
use App\Models\Meetup;
use App\Models\Venue;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Support\Facades\Gate;

final class VenueActivity extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $held = Meetup::query()->where('venue_id', $context->record(Venue::class)->id)->where('starts_at', '<', now());
        $last = $held->clone()->latest('starts_at')->first();
        if ($last === null) {
            $empty = EmptyState::make(__('No meetups held yet'))
                ->description(__('The meetups that the venue hosts show here once they have taken place.'))
                ->icon(Icon::CalendarDays);

            return StatsOverview::make([])->emptyState(Gate::allows('create', Meetup::class) ? $empty->action(__('Plan a meetup'), MeetupResource::createUrl()) : $empty);
        }

        return StatsOverview::make([
            Stat::count(__('Meetups held'), $held->clone())->description(__('The last one :last'))->descriptionValue('last', Formatted::since($last->starts_at)),
            // A meetup without a limit reserves no seat.
            Stat::sum(__('Seats reserved'), $held->clone(), (new Columns(Meetup::class))->reserved_seats)->target((int) $held->sum('capacity')),
        ]);
    }
}
