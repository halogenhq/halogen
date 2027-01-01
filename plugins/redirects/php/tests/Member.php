<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Illuminate\Foundation\Auth\User;

/**
 * The editor manages the redirects, the viewer sees them, and the writer has nothing to do with them.
 *
 * @property string $role
 */
final class Member extends User
{
    protected $guarded = [];

    public static function who(string $role): self
    {
        return new self(['id' => 1, 'role' => $role]);
    }
}
