<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Illuminate\Foundation\Auth\User;

/**
 * Whom the application lets see the results and run the checks, or not.
 *
 * @property bool $sees
 * @property bool $runs
 */
final class Member extends User
{
    protected $guarded = [];

    public static function who(bool $sees, bool $runs): self
    {
        return new self(['id' => 1, 'sees' => $sees, 'runs' => $runs]);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['sees' => 'boolean', 'runs' => 'boolean'];
    }
}
