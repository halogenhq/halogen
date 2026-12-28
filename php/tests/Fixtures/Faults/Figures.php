<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Dashboards\SectionFilters;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

/** @extends StatsOverviewWidget<SectionFilters> */
final class Figures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $post = new Columns(Post::class);
        Trend::of(Post::query(), $post->title); // @phpstan-ignore argument.type

        return StatsOverview::make([
            Stat::sum('Featured', Post::query(), $post->featured), // @phpstan-ignore argument.type
            Stat::make('Author', $context->filters->author), // @phpstan-ignore property.notFound
        ]);
    }
}
