<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/tables-3
use Docs\Tables\Rates\CarrierRates;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Facades\Http;

it('keeps rates with one price in one order', function () {
    Http::fake(['api.carrier.example/rates' => Http::response([
        ['service' => 'Ground', 'price' => '9.00', 'days' => 5],
        ['service' => 'Economy', 'price' => '9.00', 'days' => 8],
        ['service' => 'Freight', 'price' => '9.00', 'days' => 6],
    ])]);
    $services = fn (int $page) => collect([...(new CarrierRates)->records(new SourceQuery(
        search: null,
        searched: [],
        sort: ['price' => SortDirection::Descending, 'service' => SortDirection::Ascending],
        filters: [],
        page: $page,
        perPage: 2,
    ))->rows])->pluck('service')->all();

    expect([...$services(1), ...$services(2)])->toBe(['Economy', 'Freight', 'Ground']);
});
// #endregion test-and-deploy/test-resources/tables-3
