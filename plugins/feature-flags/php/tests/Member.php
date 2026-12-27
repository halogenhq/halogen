<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Illuminate\Foundation\Auth\User;

/**
 * @property int $id
 * @property string $name
 * @property string $email
 */
final class Member extends User
{
    protected $table = 'users';

    protected $guarded = [];

    /** Whom the application lets see the flags and change them. */
    public static function staff(string $name = 'Grace Hopper'): self
    {
        return self::named($name, 'forge.example');
    }

    public static function named(string $name, string $domain = 'reader.example'): self
    {
        return self::query()->create(['name' => $name, 'email' => strtolower(explode(' ', $name)[0])."@{$domain}", 'password' => 'secret']);
    }
}
