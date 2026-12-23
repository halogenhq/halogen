<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region users-and-access/registration/5
use App\Models\User;

use function Pest\Laravel\post;

it('signs a colleague up with an unverified address', function () {
    post('/admin/register', [
        'name' => 'Ana Lima',
        'email' => 'Ana@example.com',
        'password' => 'correct horse battery staple',
        'password_confirmation' => 'correct horse battery staple',
    ])->assertRedirect('/admin/verify-email');

    $ana = User::query()->where('email', 'ana@example.com')->firstOrFail();
    expect($ana->hasVerifiedEmail())->toBeFalse();
});
// #endregion users-and-access/registration/5

beforeEach(fn () => SignUps::serve());
