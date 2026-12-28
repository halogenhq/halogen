<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Repair> */
final class RepairTable extends TableWidget
{
    /** @var list<string>|null */
    public static ?array $named = null;

    protected string $resource = RepairResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return self::$named === null ? $table : $table->columns(self::$named);
    }
}
