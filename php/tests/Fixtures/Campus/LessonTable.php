<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Lesson> */
final class LessonTable extends TableWidget
{
    protected string $resource = CampusLessons::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return $table;
    }
}
