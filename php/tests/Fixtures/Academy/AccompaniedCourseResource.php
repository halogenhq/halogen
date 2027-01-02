<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

final class AccompaniedCourseResource extends CourseResource
{
    public function infolist(Columns $course): Infolist
    {
        return Infolist::make([TextEntry::count($course->accompanying), TextEntry::relationship($course->accompanying->title)]);
    }

    public function recordSubNavigation(): array
    {
        return [];
    }

    public function relationManagers(): array
    {
        return [];
    }
}
