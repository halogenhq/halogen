<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region getting-started/tutorial/quickstart-7
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class ProductResourceTest extends TestCase
{
    use InteractsWithPanels, RefreshDatabase;

    public function test_the_pages_and_the_writes_of_the_products_work(): void
    {
        $user = User::factory()->create();

        // After the factory, name the users whom the policy denies something, once it denies anyone.
        $this->panel('admin')
            ->resource(ProductResource::class)
            ->assertWorks($user, fn () => Product::factory()->create());
    }
}
// #endregion getting-started/tutorial/quickstart-7
