<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;

/**
 * Who sent a request that brings a token: the user whom it acts as, and what it lets their program do.
 *
 * @internal
 */
final readonly class Program
{
    public function __construct(public Authenticatable&Model $user, public Grant $grant, public string $credential, public string $name, public string $token) {}
}
