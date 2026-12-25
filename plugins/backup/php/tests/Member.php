<?php

declare(strict_types=1);

namespace Halogen\Backup\Tests;

use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;

/**
 * A Reader sees no backups, a Viewer sees them, and a Manager makes, deletes and downloads them too. A Stray has every
 * ability but the one to see them.
 *
 * @property string $name
 */
final class Member extends User
{
    use Notifiable;

    protected $table = 'users';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['password' => 'hashed'];
    }

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret-password']);
    }
}
