<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;

const APP_SECRET = 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP';

function user(string $role = 'editor', string $email = 'ada@example.com', string $name = 'Ada Lovelace'): User
{
    return User::query()->create(['name' => $name, 'email' => $email, 'password' => 'secret-password', 'role' => $role]);
}

/** @param array<string, mixed> $with */
function keeper(array $with = [], string $email = 'ada@example.com'): Keeper
{
    return Keeper::join($email, ['app_authentication_secret' => APP_SECRET, 'app_authentication_recovery_codes' => [AppFactor::hash('one-recovery-code')], ...$with]);
}

function actsAs(Keeper $keeper): void
{
    actingAs($keeper)->withSession(SecondFactorSession::passed('web', $keeper));
}

function confirmed(Keeper $keeper, ?string $code = null): Keeper
{
    actsAs($keeper);
    Session::put('halogen.password_confirmed', ['user' => 'web:'.$keeper->id, 'at' => now()->getTimestamp()]);

    return $keeper;
}
