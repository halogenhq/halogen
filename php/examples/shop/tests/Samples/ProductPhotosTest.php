<?php

declare(strict_types=1);

// #region resources/record-stores/4
use App\Enums\Role;
use App\Models\User;
use App\Stores\ProductPhotos;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\Storage;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps the photos as a record store does', function () {
    Storage::fake('public');
    Storage::disk('public')->put('products/aria-front.jpg', 'the front');
    Storage::disk('public')->put('products/aria-side.jpg', 'the right');
    Storage::disk('public')->put('products/nova-front.jpg', 'the speaker');
    Storage::disk('public')->put('logo.svg', "the shop's logo");
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    TestCase::assertStoreConforms(new ProductPhotos, new StoreFixtures(
        ['aria-front.jpg', 'aria-side.jpg', 'nova-front.jpg'],
        search: ['aria', ['aria-front.jpg', 'aria-side.jpg']],
        sort: 'size',
        outside: '../logo.svg',
    ));
});
// #endregion resources/record-stores/4
