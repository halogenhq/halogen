<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Order> */
final class ParcelTable extends TableWidget
{
    protected string $resource = ParcelResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return $table->limit(5);
    }
}
