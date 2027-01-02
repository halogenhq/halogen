<?php

declare(strict_types=1);

use App\Models\Order;
use App\Models\Product;
use Docs\Tables\Summaries\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Table\Average;
use Halogen\Table\Count;
use Halogen\Table\CustomSummary;
use Halogen\Table\IconColumn;
use Halogen\Table\Range;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Illuminate\Support\Facades\DB;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'tables/grouping/summaries-1' => (new ProductResource)->table($product),
    'tables/summaries/average' => Table::make([
        // #region tables/summaries/average
        TextColumn::make($product->name),
        TextColumn::make($product->stock)->summarize(Sum::make(), Average::make()),
        // #endregion tables/summaries/average
    ]),
    'tables/summaries/inputs' => Table::make([
        // #region tables/summaries/inputs
        TextColumn::make($product->name),
        TextInputColumn::make($product->stock)->suffix('units')->summarize(Sum::make()),
        // #endregion tables/summaries/inputs
    ]),
    'tables/grouping/summaries-2' => Table::make([
        // #region tables/grouping/summaries-2
        TextColumn::make($order->number),
        TextColumn::make($order->placed_at)->date()->summarize(Range::make()),
        TextColumn::make($order->shipped_at)->date()->summarize(Count::make()),
        // #endregion tables/grouping/summaries-2
    ]),
    'tables/grouping/summaries-count-icons' => Table::make([
        // #region tables/grouping/summaries-count-icons
        TextColumn::make($order->number),
        IconColumn::boolean($order->gift_wrap)
            ->trueIcon(Icon::Gift)
            ->labels([1 => 'Gift wrapped', 0 => 'Plain'])
            ->summarize(Count::make()->icons()),
        // #endregion tables/grouping/summaries-count-icons
    ]),
    'tables/summaries/custom' => Table::make([
        // #region tables/summaries/custom
        TextColumn::make($order->number),
        TextColumn::make($order->shipping_country)->summarize(
            CustomSummary::make('countries', DB::raw('count(distinct shipping_country)'))->label('Countries'),
        ),
        // #endregion tables/summaries/custom
    ]),
    'tables/grouping/summaries-4' => Table::make([
        // #region tables/grouping/summaries-4
        TextColumn::make($product->name),
        TextColumn::make($product->stock)->summarize(Sum::make()->label('Units')->locale('de-DE')),
        // #endregion tables/grouping/summaries-4
    ]),
];
