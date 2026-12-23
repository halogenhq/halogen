<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-actions/tenancy-1
use App\Models\Coupon;
use App\Models\Store;
use Docs\Tenancy\CouponResource;
use Tests\TestCase;

it('keeps the coupons of another store out', function () {
    /** @var TestCase $this */
    $home = Store::query()->where('slug', 'home')->firstOrFail();
    $audio = Store::query()->where('slug', 'audio')->firstOrFail();
    $coupons = $this->panel(tenant: $home)->resource(CouponResource::class);

    $coupons->assertTenantIsolation(Coupon::query()->whereBelongsTo($audio)->firstOrFail());
    $coupons->assertTenantOwns(['code' => 'SPRING15', 'percent_off' => 15, 'store_id' => $audio->id]);
});
// #endregion test-and-deploy/test-actions/tenancy-1

beforeEach(fn () => Stores::open());
