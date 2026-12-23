<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Mechanic> */
final class MechanicTable extends TableWidget
{
    protected string $resource = MechanicResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return $table;
    }
}
