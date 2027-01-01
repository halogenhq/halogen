<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;

/** @property string $name */
final class Member extends User
{
    use Notifiable;

    protected $table = 'users';

    protected $guarded = [];

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }
}
