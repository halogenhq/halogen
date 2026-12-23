<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatRange;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class StoryFigures extends StatsOverviewWidget
{
    /** How many times it computed its figures. */
    public static int $runs = 0;

    public function content(Context $context): StatsOverview
    {
        self::$runs++;
        $post = new Columns(Post::class);

        return StatsOverview::make([
            Stat::count('Published', $context->scope(Post::query()))->comparePrevious($post->published_at, 30)->ranges(StatRange::days(7), StatRange::days(30))->icon(Icon::Newspaper),
            Stat::sum('Fees', $context->scope(Post::query()), $post->fee)->money('EUR')->url(ListUrl::to(StoryResource::class)->filter($post->featured, true)),
            Stat::make('Search', $context->tableQuery()->search ?? 'none'),
        ]);
    }
}
