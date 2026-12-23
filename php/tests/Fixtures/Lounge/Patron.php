<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Facades\Date;

#[Table('users')]
final class Patron extends User implements MustVerifyEmail
{
    use Notifiable;

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [...parent::casts(), 'email_verified_at' => 'datetime'];
    }

    public static function join(string $email = 'ada@example.com', bool $isVerified = true): self
    {
        return self::query()->create([
            'name' => 'Ada Lovelace', 'email' => $email, 'password' => 'secret-password', 'email_verified_at' => $isVerified ? Date::now() : null,
        ]);
    }
}
