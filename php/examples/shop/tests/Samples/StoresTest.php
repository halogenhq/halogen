<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-actions/tenancy-1
use App\Models\Coupon;
use App\Models\Store;
use Tests\TestCase;

use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

it('keeps the coupons of another store out', function () {
    /** @var TestCase $this */
    $home = Store::query()->where('slug', 'home')->firstOrFail();
    $audio = Store::query()->where('slug', 'audio')->firstOrFail();
    $coupon = Coupon::query()->whereBelongsTo($audio)->firstOrFail();
    $panel = $this->panel(tenant: $home);

    $panel->get('coupons')->assertCanNotSeeTableRecords($coupon);
    $panel->get("coupons/{$coupon->id}/edit")->assertNotFound();

    patchJson("/admin/home/coupons/{$coupon->id}", ['code' => 'TAKEN', 'percent_off' => 50])->assertNotFound();
    postJson("/admin/home/coupons/{$coupon->id}/actions/delete")->assertNotFound();
    expect($coupon->refresh()->code)->toBe('AUDIO10');
});
// #endregion test-and-deploy/test-actions/tenancy-1

beforeEach(fn () => Stores::open());
