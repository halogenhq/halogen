<?php

declare(strict_types=1);

namespace App\Admin;

// #region tables/custom-data/2
use App\Models\ShippingRate;
use Halogen\Eloquent\Columns;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Http;
use SortDirection;

/** @extends TableSource<ShippingRate> */
final class CarrierRates extends TableSource
{
    protected string $model = ShippingRate::class;

    public function table(Columns $rate): Table
    {
        return Table::make([
            TextColumn::make($rate->service),
            TextColumn::make($rate->price)->money('USD')->sortable(),
            TextColumn::make($rate->days)->numeric(0)->suffix(' days'),
        ])->defaultSort($rate->price)->paginated([2, 10, 25]);
    }

    public function sortable(Columns $rate): array
    {
        return [$rate->price, $rate->service];
    }

    public function records(SourceQuery $query): SourcePage
    {
        $rates = Http::get('https://api.carrier.example/rates')->throw()->collect()->mapInto(ShippingRate::class);
        foreach (array_reverse($query->sort) as $field => $direction) {
            $rates = $rates->sortBy($field, descending: $direction === SortDirection::Descending);
        }

        return new SourcePage($rates->slice($query->offset(), $query->perPage), total: $rates->count());
    }
}
// #endregion tables/custom-data/2
