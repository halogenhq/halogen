<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;

/**
 * Ada runs the office and clears signatures, Dan drives, and Bao reads.
 *
 * @property int $id
 * @property string $name
 */
final class Member extends User
{
    use Notifiable;

    protected $table = 'users';

    protected $guarded = [];

    protected $hidden = ['password', 'remember_token'];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }
}
