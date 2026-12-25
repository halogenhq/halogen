<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Spatie\Health\ResultStores\StoredCheckResults\StoredCheckResult;

/** How many checks need attention, on the home dashboard. */
final class HealthSummary extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $run = LatestRun::get();
        $problems = $run->problems();
        $stat = match (true) {
            $run->checks === null => Stat::make(__('Health'), __('No results yet')),
            $problems->isEmpty() => Stat::make(__('Health'), __('All checks pass'))->color(Color::Success),
            default => Stat::make(__('Checks that need attention'), $problems->count())
                ->description($problems->map(fn (StoredCheckResult $check): string => CheckWords::label($check->name, $check->label))->join(', '))
                ->color(Color::Danger),
        };

        return StatsOverview::make([$stat->icon(Icon::HeartPulse)->url(HealthPage::url())]);
    }
}
