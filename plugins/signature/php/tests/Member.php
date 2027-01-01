<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Accounts\HasImpersonation;
use Illuminate\Foundation\Auth\User;
use Illuminate\Notifications\Notifiable;

/**
 * Ada and Cleo run the office and clear signatures, Dan and Eve drive, and Bao reads.
 *
 * @property int $id
 * @property string $name
 */
final class Member extends User implements HasImpersonation
{
    use Notifiable;

    protected $table = 'users';

    protected $guarded = [];

    protected $hidden = ['password', 'remember_token'];

    public function canImpersonate(): bool
    {
        return $this->name === 'Ada';
    }

    public function canBeImpersonated(): bool
    {
        return ! $this->canImpersonate();
    }

    public static function named(string $name): self
    {
        return self::query()->firstOrCreate(['email' => strtolower($name).'@example.com'], ['name' => $name, 'password' => 'secret']);
    }
}
