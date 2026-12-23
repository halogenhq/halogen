<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region users-and-access/mfa/6
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailAuthenticationCode;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('logs an admin in with an emailed code', function () {
    Notification::fake();
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    $challenge = '/admin/multi-factor-authentication/challenge';

    post('/admin/login', ['email' => $olivia->email, 'password' => 'password'])->assertRedirect($challenge);
    get($challenge)->assertOk();
    $code = Notification::sent($olivia, EmailAuthenticationCode::class)->value('code');
    post($challenge, ['provider' => 'email', 'code' => $code])->assertRedirect('/admin');

    get('/admin/orders')->assertOk();
});

it('opens the orders after the second step', function () {
    /** @var TestCase $this */
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    actingAs($olivia);

    $this->withSecondFactorPassed($olivia)->get('/admin/orders')->assertOk();
});
// #endregion users-and-access/mfa/6

beforeEach(fn () => SecondFactors::serve());
