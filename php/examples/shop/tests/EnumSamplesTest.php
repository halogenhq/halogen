<?php

declare(strict_types=1);

use App\Enums\OrderStatus as ShopStatus;
use Docs\Enums\OrderStatus;

// The samples of docs/resources/enums.md.
it('looks as the shop does', function (OrderStatus $status) {
    $shop = ShopStatus::from($status->value);

    expect([$status->name, $status->color(), $status->icon()])
        ->toBe([$shop->name, $shop->color(), ShopStatus::icons()[$status->value]]);
})->with(OrderStatus::cases());
