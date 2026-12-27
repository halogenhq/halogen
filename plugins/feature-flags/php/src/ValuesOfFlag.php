<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/**
 * The stored values of the page's flag. A store has no query that could keep the table to them, so it opens on a filter.
 *
 * @extends TableWidget<StoredValue>
 */
final class ValuesOfFlag extends TableWidget
{
    protected string $resource = StoredValueResource::class;

    public function heading(Context $context): string
    {
        return __('Stored values');
    }

    public function content(Context $context, WidgetTable $table, Columns $value): WidgetTable
    {
        return $table->filter($value->flag, $context->record(Flag::class)->name)->recordActions();
    }
}
