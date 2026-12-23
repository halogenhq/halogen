<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class StoryTrend extends ChartWidget
{
    public function heading(Context $context): string
    {
        return "Stories of the {$context->filter}";
    }

    public function filters(): array
    {
        return ['week' => 'Last week', 'month' => 'Last month'];
    }

    public function content(Context $context): Chart
    {
        return Chart::line()->trend('Stories', Trend::of($context->scope(Post::query()), (new Columns(Post::class))->published_at)->last($context->filter === 'week' ? 7 : 30)->count());
    }
}
