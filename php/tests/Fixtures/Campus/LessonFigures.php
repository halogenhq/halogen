<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class LessonFigures extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([
            Stat::count('Lessons', $context->scope(Lesson::query()->where('done', true)->orWhere('done', false))),
            Stat::count('Courses', $context->scope(Course::query())),
        ]);
    }
}
