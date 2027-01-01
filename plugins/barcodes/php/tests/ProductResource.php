<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\Barcode;
use Halogen\Barcodes\BarcodeFormat;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    /** @param Columns<Product> $product */
    private static function barcode(Columns $product): Barcode
    {
        return Barcode::make($product->barcode)->format(BarcodeFormat::Ean13);
    }

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required(), self::barcode($product)->input()->unique()]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            self::barcode($product)->entry('code'),
            Barcode::computed(fn (Product $product): string => "https://shop.example.com/products/{$product->id}")
                ->format(BarcodeFormat::QrCode)->label('Link')->withoutText()->entry('link'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name), self::barcode($product)->column('code')])
            ->toolbarActions([PrintProductLabels::class]);
    }
}
