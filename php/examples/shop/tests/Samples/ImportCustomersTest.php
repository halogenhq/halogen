<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Docs\Imports\CustomerResource;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

beforeEach(fn () => servesTransfers(CustomerResource::class));

// #region test-and-deploy/test-resources/exports-and-imports-3
it('imports a sign-up sheet and refuses a wrong address', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    actingAs($staff);
    $sheet = <<<'CSV'
        Full name,Email,Country
        Mai Pham,mai@example.com,Vietnam
        Sam Rivera,not an address,Canada
        CSV;

    $this->panel()->resource(CustomerResource::class)->import($sheet, mapping: ['name' => 'Full name', 'email' => 'Email', 'country' => 'Country']);

    expect(Customer::query()->where('email', 'mai@example.com')->sole()->country)->toBe('Vietnam')
        ->and(Customer::query()->where('name', 'Sam Rivera')->exists())->toBeFalse()
        ->and($staff->notifications()->sole()->data['body'])->toBe('1 row imported. 1 row failed.');
});
// #endregion test-and-deploy/test-resources/exports-and-imports-3
