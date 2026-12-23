<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Dashboard;
use Halogen\Tests\Fixtures\Academy\Lesson;

final class LessonDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [LessonFigures::make()->live(Lesson::class), LessonTable::class];
    }
}
