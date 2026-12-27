<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\Dashboards\DashboardFilters;
use App\Admin\MeetupResource;
use App\Models\Meetup;
use Halogen\I18n\Timezone;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;

/** @extends CustomWidget<DashboardFilters> */
final class NextMeetup extends CustomWidget
{
    public function component(): string
    {
        return 'NextMeetup';
    }

    public function heading(Context $context): string
    {
        return __('Next meetup');
    }

    public function content(Context $context): array
    {
        $meetup = Meetup::query()->with('venue')->where('starts_at', '>=', now())->oldest('starts_at')->first();
        $venue = $meetup?->venue;
        $day = $meetup?->starts_at->setTimezone(Timezone::current())->toDateString();

        return [
            'title' => $meetup?->title,
            'startsAt' => $meetup?->starts_at->toIso8601ZuluString(),
            'venue' => $venue?->name,
            'location' => $venue?->latitude === null || $venue->longitude === null ? null : ['lat' => $venue->latitude, 'lng' => $venue->longitude],
            'calendarUrl' => $day === null ? null : MeetupResource::indexUrl(['layout' => 'calendar', 'date' => $day]),
            'words' => [
                'none' => __('No meetup is planned'),
                'inPerson' => __('In person'),
                'online' => __('Online'),
                'when' => __('When'),
                'where' => __('Where'),
                'calendar' => __('See the month on the calendar'),
                'openMap' => __('Open the map at :place'),
            ],
        ];
    }
}
