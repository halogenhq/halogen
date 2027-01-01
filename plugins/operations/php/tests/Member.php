<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;

/**
 * Whom the application lets see the queued work and change it, or not.
 *
 * @property bool $sees
 * @property bool $manages
 */
final class Member extends User
{
    use Notifiable;

    protected $table = 'users';

    protected $guarded = [];

    public static function who(bool $sees, bool $manages): self
    {
        return new self(['id' => 1, 'sees' => $sees, 'manages' => $manages]);
    }

    /** One that the jobs of a queued action find. */
    public static function hire(string $name, bool $manages): self
    {
        return self::query()->create(['name' => $name, 'email' => strtolower($name).'@example.com', 'password' => 'secret', 'sees' => true, 'manages' => $manages]);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['sees' => 'boolean', 'manages' => 'boolean'];
    }
}
