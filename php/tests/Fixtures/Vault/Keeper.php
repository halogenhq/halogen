<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Attributes\Table;
use Laravel\Fortify\TwoFactorAuthenticatable;

#[Table('users')]
final class Keeper extends User
{
    use MultiFactorAuthenticatable, TwoFactorAuthenticatable;

    /** @param array<string, mixed> $with */
    public static function join(string $email = 'ada@example.com', array $with = []): self
    {
        $keeper = self::query()->create(['name' => 'Ada Lovelace', 'email' => $email, 'password' => 'secret-password', ...$with]);

        return $keeper->refresh();
    }
}
