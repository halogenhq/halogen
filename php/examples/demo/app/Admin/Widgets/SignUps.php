<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatRange;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** The readers who joined over the days, the month or the quarter so far that the community team reports to a sponsor. */
final class SignUps extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([
            Stat::count(__('New subscribers'), $context->scope(Subscriber::query())->where('status', SubscriberStatus::Subscribed))
                ->comparePrevious((new Columns(Subscriber::class))->created_at, 30)
                ->ranges(StatRange::days(7), StatRange::days(30), StatRange::days(90), StatRange::monthToDate(), StatRange::quarterToDate())
                ->icon(Icon::Users),
        ]);
    }
}
