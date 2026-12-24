<?php

declare(strict_types=1);

namespace Docs\Components;

// #region extending/custom-components/2
// #region extending/custom-elements/2
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Form\CustomField;

final class StockStepper
{
    /** @param Column<Product, int> $column */
    public static function make(Column $column, int $step): CustomField
    {
        return CustomField::make($column, 'StockStepper')->props(['step' => $step]);
    }
}
// #endregion extending/custom-elements/2
// #endregion extending/custom-components/2
