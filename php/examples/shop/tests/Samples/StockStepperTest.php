<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-extensions/4
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('gives the stepper what its schema describes', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->create(['role' => Role::Admin]));

    $this->panel()->resource(ProductResource::class)->create()
        ->assertCustomProps('StockStepper', resource_path('js/halogen/stock-stepper.schema.json'));
});
// #endregion test-and-deploy/test-extensions/4

beforeEach(fn () => Stepper::serve());
