<?php

declare(strict_types=1);

namespace Docs\Tables\Planner;

// #region tables/planner/1
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Schema\PlannerView;
use Halogen\Table\Planner;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            Select::relationship($product->category->name)->required(),
            DateTimePicker::make($product->sale_starts_at),
            DateTimePicker::make($product->sale_ends_at),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            TextColumn::make($product->sale_starts_at)->dateTime(),
        ])->planner(
            Planner::make($product->sale_starts_at)
                ->end($product->sale_ends_at)
                ->relationship($product->category->name)
                ->defaultView(PlannerView::Week),
        );
    }
}
// #endregion tables/planner/1
