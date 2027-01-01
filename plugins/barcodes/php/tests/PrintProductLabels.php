<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\Barcode;
use Halogen\Barcodes\BarcodeFormat;
use Halogen\Barcodes\Labels;
use Halogen\Barcodes\LabelSize;
use Halogen\Barcodes\PrintLabels;
use Halogen\Eloquent\Columns;

/** @extends PrintLabels<Product> */
final class PrintProductLabels extends PrintLabels
{
    public function ability(): string
    {
        return 'view';
    }

    public function labels(Columns $product): Labels
    {
        return Labels::make(Barcode::make($product->barcode)->format(BarcodeFormat::Ean13))
            ->textUsing(fn (Product $product): string => $product->name)
            ->copiesUsing(fn (Product $product): int => $product->stock)
            ->sizes([LabelSize::averyL7160(), LabelSize::roll(62, 29)]);
    }
}
