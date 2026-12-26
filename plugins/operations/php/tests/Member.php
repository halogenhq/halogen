<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Illuminate\Foundation\Auth\User;

/**
 * Whom the application lets see the queued work and change it, or not.
 *
 * @property bool $sees
 * @property bool $manages
 */
final class Member extends User
{
    protected $guarded = [];

    public static function who(bool $sees, bool $manages): self
    {
        return new self(['id' => 1, 'sees' => $sees, 'manages' => $manages]);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['sees' => 'boolean', 'manages' => 'boolean'];
    }
}
