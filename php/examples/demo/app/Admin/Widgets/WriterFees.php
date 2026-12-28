<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\Dashboards\DashboardFilters;
use App\Models\Post;
use Halogen\Eloquent\Columns;
use Halogen\I18n\Timezone;
use Halogen\Schema\Color;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** @extends StatsOverviewWidget<DashboardFilters> */
final class WriterFees extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return __('Writer fees this month');
    }

    public function content(Context $context): StatsOverview
    {
        $published = $context->scope(Post::query())->where('published', true)->where('published_at', '>=', now(Timezone::current())->startOfMonth()->utc());
        $fee = (new Columns(Post::class))->fee;

        return StatsOverview::make([
            Stat::sum(__('Fees'), $published->clone(), $fee)->money('VND')->color(Color::Warning),
            Stat::max(__('Highest fee'), $published, $fee)->money('VND'),
        ]);
    }
}
