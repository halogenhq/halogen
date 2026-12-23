<?php

declare(strict_types=1);

namespace Docs\Infolists\Published;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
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

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    // #region infolists/index/2
    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            ImageEntry::make($product->images)
                ->alt('Photo of the product')
                ->disk('public')
                ->stacked()
                ->columnSpanFull(),
            TextEntry::make($product->status)
                ->badge()
                ->labels(ProductStatus::labels())
                ->colors(ProductStatus::colors()),
            TextEntry::relationship($product->category->name)->label('Category'),
            TextEntry::make($product->price)->money('USD'),
            TextEntry::make($product->stock)->numeric(0)->suffix(' units'),
        ]);
    }
    // #endregion infolists/index/2

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }
}
