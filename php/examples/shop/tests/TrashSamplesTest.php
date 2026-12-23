<?php

declare(strict_types=1);

use App\Enums\Role;
use Docs\Models\Customer;
use Docs\Models\Product;
use Docs\Trash\CustomerPolicy;
use Docs\Trash\CustomerResource;
use Docs\Trash\ProductPolicy;
use Docs\Trash\ProductResource;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\RestoreAction;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\post;

// The samples of the page about deleting records, and of the restore that a toast offers.

beforeEach(function () {
    Gate::policy(Customer::class, CustomerPolicy::class);
    Gate::policy(Product::class, ProductPolicy::class);
    ServesPanel::serve(ServesPanel::panel()->resources([CustomerResource::class, ProductResource::class]));
});

it('moves a customer to the trash, finds them there and brings them back', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Admin);
    $customer = Customer::query()->firstOrFail();
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->callAction(DeleteAction::class, $customer)->assertSaved();
    expect($customer->refresh()->trashed())->toBeTrue()
        ->and(session('inertia.flash_data.toasts.0.actions.0.label'))->toBe('Restore');
    $customers->index()->assertCanNotSeeTableRecords($customer);
    $customers->search($customer->name)->filter('trashed', '1')->index()->assertCanSeeTableRecords($customer);
    $customers->search($customer->name)->filter('trashed', '0')->index()
        ->assertCanSeeTableRecords($customer)
        ->assertRecordActionVisible(RestoreAction::class, $customer)
        ->assertRecordActionVisible(ForceDeleteAction::class, $customer);

    $customers->callAction(RestoreAction::class, $customer)->assertSaved();
    expect($customer->refresh()->trashed())->toBeFalse();
});

it('restores a selection from the toast of its delete', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Admin);
    $selected = Customer::query()->limit(2)->get()->all();
    $this->panel()->resource(CustomerResource::class)->callBulkAction(DeleteBulkAction::class, $selected)->assertSaved();
    expect(Customer::query()->findMany([$selected[0]->id, $selected[1]->id]))->toBeEmpty();

    post(toastButton())->assertRedirect();
    expect(Customer::query()->findMany([$selected[0]->id, $selected[1]->id]))->toHaveCount(2);
});

it('keeps the trash from the staff', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Staff);
    $customer = Customer::query()->firstOrFail();
    $customer->delete();
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->callAction(RestoreAction::class, $customer)->assertForbidden();
    $customers->callAction(ForceDeleteAction::class, $customer)->assertForbidden();
});

it('finds the deleted products by the name that the page gives the filter', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->firstOrFail();
    $product->delete();
    $products = $this->panel()->resource(ProductResource::class);

    $products->filter('deleted', '0')->index()->assertCanSeeTableRecords($product)->assertCountTableRecords(1);
});

it('adds the column that the trait needs', function () {
    Schema::table('customers', fn (Blueprint $table) => $table->dropSoftDeletes());
    Artisan::call('migrate', ['--path' => dirname(__DIR__).'/docs/database/samples/2026_12_24_000002_add_deleted_at_to_customers_table.php', '--realpath' => true]);

    $customer = Customer::query()->firstOrFail();
    $customer->delete();
    expect($customer->trashed())->toBeTrue();
});
