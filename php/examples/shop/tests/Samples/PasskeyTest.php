<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region testing/actions-and-accounts/passkey
use App\Enums\Role;
use App\Models\User;
use Halogen\Testing\FakeAuthenticator;
use Illuminate\Support\Facades\Auth;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;

it('answers the next login with a passkey of the profile', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $laptop = new FakeAuthenticator;
    $factors = '/admin/multi-factor-authentication';

    actingAs($staff);
    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect();
    $options = getJson("{$factors}/passkeys/create")->assertOk()->getContent();
    post("{$factors}/passkeys", ['name' => 'Work laptop', 'credential' => $laptop->create((string) $options)])->assertRedirect();
    Auth::logout();

    post('/admin/login', ['email' => $staff->email, 'password' => 'password'])->assertRedirect("{$factors}/challenge");
    $asked = $this->panel()->get('multi-factor-authentication/challenge?provider=passkey')->prop('passkeyOptions');
    post("{$factors}/challenge", ['provider' => 'passkey', 'code' => $laptop->get((string) json_encode($asked))])->assertRedirect('/admin');
});
// #endregion testing/actions-and-accounts/passkey

beforeEach(fn () => SecondFactors::serve());
