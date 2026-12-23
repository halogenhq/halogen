<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region extending/build-a-plugin/7
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

it('conforms to the panel', function () {
    /** @var TestCase $this */
    $this->assertPluginConforms('stock-alerts', resource_path('js/halogen'));
});

it('keeps the list from the rest of the team', function () {
    /** @var TestCase $this */
    $this->get('/admin/stock-alerts/low-stock')->assertRedirect('/admin/login');

    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $this->actingAs($staff)->get('/admin/stock-alerts/low-stock')->assertForbidden();
});

it('lets an admin download the list', function () {
    /** @var TestCase $this */
    Product::query()->update(['stock' => 40]);
    Product::query()->where('sku', 'AUD-1003')->update(['stock' => 8]);

    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $download = $this->actingAs($admin)->get('/admin/stock-alerts/low-stock');
    $download->assertOk()->assertDownload('low-stock.csv');
    expect($download->streamedContent())->toBe("sku,name,stock\nAUD-1003,\"Studio Monitor Headphones\",8\n");
});

it('counts the products in the notice', function () {
    /** @var TestCase $this */
    Product::query()->update(['stock' => 40]);
    Product::query()->where('sku', 'AUD-1003')->update(['stock' => 8]);
    $this->actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    $props = $this->panel()->assertRenderHookProps('StockAlertsNotice', resource_path('js/halogen/stock-alerts-notice.schema.json'));

    expect($props)->toBe(['count' => 1, 'threshold' => 10, 'url' => url('/admin/stock-alerts/low-stock')]);
});
// #endregion extending/build-a-plugin/7
