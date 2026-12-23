<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Database\Eloquent\Builder;

/** @extends StatsOverviewWidget<ReportFilters> */
final class ReportFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $asked = $context->filters;
        $posts = $context->scope(Post::query())->when($asked->author_id, fn (Builder $query, int $author) => $query->where('author_id', $author));

        return StatsOverview::make([
            Stat::count('Posts', $posts),
            Stat::make('From', $asked->from?->format('Y-m-d') ?? 'always'),
            Stat::make('Featured', $asked->featured ? 'yes' : 'no'),
            Stat::make('Fee', $asked->fee ?? 'any'),
            Stat::make('Limit', $asked->limit ?? 0),
        ]);
    }
}
