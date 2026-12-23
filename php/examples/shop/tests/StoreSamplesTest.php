<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Notice;
use App\Models\Product;
use App\Models\ProductPhoto;
use App\Stores\Notices;
use Docs\Stores\PhotoResource;
use Docs\Stores\ProductPhotoPolicy;
use Halogen\Action\DeleteAction;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Tests\ServesPanel;
use Tests\TestCase;

// The samples of docs/resources/custom-data-sources.md.

it('lists the photos, and deletes one that no product shows', function () {
    /** @var TestCase $this */
    Storage::fake('public');
    foreach (['aria-front.jpg' => 'the front', 'nova-front.jpg' => 'the speaker'] as $name => $photo) {
        Storage::disk('public')->put("products/{$name}", $photo);
    }
    Product::query()->firstOrFail()->forceFill(['images' => ['products/nova-front.jpg']])->save();
    Gate::policy(ProductPhoto::class, ProductPhotoPolicy::class);
    ServesPanel::signIn(Role::Admin);
    ServesPanel::serve(ServesPanel::panel()->resources([PhotoResource::class]));
    $photos = $this->panel()->resource(PhotoResource::class);

    expect(data_get($photos->index()->prop('records.data'), '*.name'))->toBe(['nova-front.jpg', 'aria-front.jpg']);
    $photos->callAction(DeleteAction::class, 'nova-front.jpg')->assertForbidden();
    $photos->callAction(DeleteAction::class, 'aria-front.jpg')->assertRedirect();
    Storage::disk('public')->assertMissing('products/aria-front.jpg')->assertExists('products/nova-front.jpg');
});

it('keeps the notices of the website', function () {
    foreach (['closed', 'delays', 'sale'] as $key) {
        DB::table('storefront_notices')->insert(['key' => $key, 'body' => "About {$key}", 'revision' => 1]);
    }

    TestCase::assertStoreConforms(new Notices, new StoreFixtures(
        ['closed', 'delays', 'sale'],
        create: (new Notice)->forceFill(['body' => 'We ship again on Monday.']),
        update: ['sale', fn (Notice $notice): string => $notice->body = 'The sale ends tonight.'],
    ));
    expect(DB::table('storefront_notices')->where('key', 'sale')->value('revision'))->toEqual(2);
});
