<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/exports-and-imports-3
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Illuminate\Http\UploadedFile;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('imports a sign-up sheet and refuses a wrong address', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    actingAs($staff);
    $sheet = <<<'CSV'
        Full name,Email,Country
        Mai Pham,mai@example.com,Vietnam
        Sam Rivera,not an address,Canada
        CSV;

    post('/admin/customers/imports', [
        'file' => UploadedFile::fake()->createWithContent('customers.csv', $sheet),
        'mapping' => ['name' => 'Full name', 'email' => 'Email', 'country' => 'Country'],
    ])->assertSessionHasNoErrors();

    expect(Customer::query()->where('email', 'mai@example.com')->sole()->country)->toBe('Vietnam')
        ->and(Customer::query()->where('name', 'Sam Rivera')->exists())->toBeFalse()
        ->and($staff->notifications()->sole()->data['body'])->toBe('1 row imported. 1 row failed.');
});
// #endregion test-and-deploy/test-resources/exports-and-imports-3

beforeEach(fn () => servesTransfers('Docs\Imports\CustomerResource'));
