<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

/** @extends StatsOverviewWidget<SectionFilters> */
final class SectionFigures extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return 'By section';
    }

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([Stat::count('Articles', $context->scope(Article::query()->where('section', $context->filters->section)))]);
    }
}
