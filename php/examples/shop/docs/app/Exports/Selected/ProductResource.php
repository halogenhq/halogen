<?php

declare(strict_types=1);

namespace Docs\Exports\Selected;

use Docs\Exports;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ExportBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

final class ProductResource extends Exports\ProductResource
{
    // #region resources/exports/6
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ])->toolbarActions([ExportBulkAction::make(), DeleteBulkAction::make()]);
    }
    // #endregion resources/exports/6
}
