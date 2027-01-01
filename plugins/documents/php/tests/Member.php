<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Illuminate\Foundation\Auth\User;

/**
 * Ada manages the documents, Bao sees them, and Cam works on orders alone.
 *
 * @property int $id
 * @property string $name
 */
final class Member extends User
{
    protected $table = 'users';

    protected $guarded = [];

    protected $hidden = ['password', 'remember_token'];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }
}
