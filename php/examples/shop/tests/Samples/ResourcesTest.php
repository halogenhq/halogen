<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region getting-started/tutorial-ship/tests-2
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\User;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

uses(InteractsWithPanels::class, RefreshDatabase::class);

it('lets the team run the orders, which only an admin deletes', function () {
    /** @var TestCase $this */
    $this->panel()->resource(OrderResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Order => Order::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets the team keep the customers, whom only an admin deletes', function () {
    /** @var TestCase $this */
    $this->panel()->resource(CustomerResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Customer => Customer::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets an admin keep the products that the staff read', function () {
    /** @var TestCase $this */
    $this->panel()->resource(ProductResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Product => Product::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets an admin keep the categories that the staff read', function () {
    /** @var TestCase $this */
    $this->panel()->resource(CategoryResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Category => Category::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets the team change the items of an order', function () {
    /** @var TestCase $this */
    $this->panel()->resource(OrderItemResource::class)->assertWorks(
        User::factory()->create(),
        fn (): OrderItem => OrderItem::factory()->create(),
    );
});
// #endregion getting-started/tutorial-ship/tests-2

beforeEach(fn () => Tutorial::start());
