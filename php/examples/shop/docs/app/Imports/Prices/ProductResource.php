<?php

declare(strict_types=1);

namespace Docs\Imports\Prices;

use Docs\Imports;
use Halogen\Eloquent\Columns;
use Halogen\Form\Toggle;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;

final class ProductResource extends Imports\ProductResource
{
    // #region resources/importing/cast-options
    public function import(Columns $product): Importer
    {
        return Importer::make([
            ImportColumn::make($product->sku)->requiredMapping(),
            ImportColumn::make($product->price)->castUsing(
                fn (string $cell, PriceImportOptions $options): string => $options->decimal_comma
                    ? strtr($cell, ['.' => '', ',' => '.'])
                    : str_replace(',', '', $cell),
            ),
        ])
            ->resolveRecord($product->sku)
            ->options(PriceImportOptions::class, fn (Columns $options): array => [
                Toggle::make($options->decimal_comma),
            ]);
    }
    // #endregion resources/importing/cast-options
}
