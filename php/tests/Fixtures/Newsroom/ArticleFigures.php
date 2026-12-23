<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;
use Halogen\Widgets\PartitionValue;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class ArticleFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $byIssue = Partition::by($context->scope(Article::query()->where('title', 'Rust')->orWhere('title', 'Go')), (new Columns(Article::class))->issue->title)->count();

        return StatsOverview::make([
            Stat::count('Articles', $context->scope(Article::query())),
            ...array_map(fn (PartitionValue $value): Stat => Stat::make($value->label, $value->value), $byIssue),
        ]);
    }
}
