<?php

declare(strict_types=1);

// #region test-and-deploy/test-extensions/6
use App\Stores\RateCards;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\Http;
use Tests\TestCase;

function rateCards(): StoreFixtures
{
    return new StoreFixtures(
        ['dhl-express', 'ups-ground', 'usps-priority'],
        search: ['ground', ['ups-ground']],
        sort: 'zone',
        outside: 'fedex-freight',
    );
}

it('keeps the rate cards as a record store does', function () {
    Http::fake(['shipping.example.com/rates' => Http::response([
        ['service' => 'usps-priority', 'zone' => 'domestic', 'contract' => true],
        ['service' => 'dhl-express', 'zone' => 'world', 'contract' => true],
        ['service' => 'fedex-freight', 'zone' => 'world', 'contract' => false],
        ['service' => 'ups-ground', 'zone' => 'domestic', 'contract' => true],
    ])]);

    TestCase::assertStoreConforms(new RateCards, rateCards());
});
// #endregion test-and-deploy/test-extensions/6
