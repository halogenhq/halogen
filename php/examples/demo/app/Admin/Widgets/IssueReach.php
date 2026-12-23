<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Models\Delivery;
use App\Models\Issue;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** Empty until the issue is sent, and without its opens until the newsletter's provider reports on them. */
final class IssueReach extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $issue = $context->record(Issue::class);
        if ($issue->reached === null || $issue->readers === null) {
            return StatsOverview::make([]);
        }
        $delivery = $issue->track_opens ? Delivery::query()->whereBelongsTo($issue)->first() : null;

        return StatsOverview::make([
            Stat::make(__('Readers reached'), $issue->reached)->target($issue->readers),
            ...($delivery === null ? [] : [Stat::make(__('Opened'), $delivery->opened)->target($delivery->delivered)]),
        ]);
    }
}
