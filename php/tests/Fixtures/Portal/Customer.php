<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Support\Facades\Date;

/** Whom the application's own guard logs in, and the session guard never does. */
#[Table('users')]
final class Customer extends Editor
{
    use MultiFactorAuthenticatable;

    /** @param array<string, mixed> $with */
    public static function join(string $email = 'ada@example.com', array $with = []): self
    {
        return self::query()->create(['name' => 'Ada Lovelace', 'email' => $email, 'password' => 'secret-password', 'email_verified_at' => Date::now(), ...$with])->refresh();
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [...parent::casts(), 'email_verified_at' => 'datetime'];
    }
}
