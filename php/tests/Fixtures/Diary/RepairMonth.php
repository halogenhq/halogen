<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Widgets\CalendarWidget;

/** @extends CalendarWidget<Repair> */
final class RepairMonth extends CalendarWidget
{
    protected string $resource = RepairResource::class;
}
