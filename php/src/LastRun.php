<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** The last run, scheduled or not, when it failed as a whole, until one succeeds. */
final class LastRun extends StatsOverviewWidget
{
    public function __construct(private readonly Destinations $destinations) {}

    public function content(Context $context): StatsOverview
    {
        $failed = $this->destinations->failedAt();

        return StatsOverview::make($failed === null ? [] : [
            Stat::make(__('Last run'), __('Failed'))
                ->description(__('It failed :failed. The log has the error.'))
                ->descriptionValue('failed', Formatted::since($failed))
                ->icon(Icon::CircleX)
                ->color(Color::Danger),
        ]);
    }
}
