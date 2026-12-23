<?php

declare(strict_types=1);

namespace Docs\Tables\Calendar;

// #region tables/calendar/1
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Calendar;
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
        return Form::make([
            DateTimePicker::make($product->sale_starts_at),
            DateTimePicker::make($product->sale_ends_at),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            TextColumn::make($product->sale_starts_at)->dateTime(),
        ])->calendar(Calendar::make($product->sale_starts_at));
    }
}
// #endregion tables/calendar/1
