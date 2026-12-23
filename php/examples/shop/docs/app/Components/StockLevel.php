<?php

declare(strict_types=1);

namespace Docs\Components;

// #region extending/custom-components/8
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Table\CustomColumn;

final class StockLevel
{
    // The shop reorders below 10 units, and a full shelf holds 100.
    private const array PROPS = ['reorderAt' => 10, 'fullAt' => 100];

    /** @param Column<Product, int> $column */
    public static function column(Column $column): CustomColumn
    {
        return CustomColumn::make($column, 'StockLevel')->props(self::PROPS);
    }

    /** @param Column<Product, int> $column */
    public static function entry(Column $column): CustomEntry
    {
        return CustomEntry::make($column, 'StockLevelEntry')->props(self::PROPS);
    }
}
// #endregion extending/custom-components/8
