<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region getting-started/tutorial-ship/tests-4
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

uses(InteractsWithPanels::class, RefreshDatabase::class);

it('shows an admin the orders', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->create());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot('admin');
});

it('shows the staff the orders', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->staff()->create());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot('staff');
});
// #endregion getting-started/tutorial-ship/tests-4
