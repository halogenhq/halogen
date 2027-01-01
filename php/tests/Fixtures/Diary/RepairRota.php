<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Eloquent\Columns;
use Halogen\Schema\PlannerView;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Widgets\Context;
use Halogen\Widgets\PlannerWidget;
use Halogen\Widgets\WidgetPlanner;

/** @extends PlannerWidget<Repair> */
final class RepairRota extends PlannerWidget
{
    protected string $resource = RepairResource::class;

    public function content(Context $context, WidgetPlanner $planner, Columns $repair): WidgetPlanner
    {
        return $planner->view(PlannerView::Month)->filter($repair->paid, true);
    }
}
