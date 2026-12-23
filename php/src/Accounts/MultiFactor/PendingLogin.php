<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Illuminate\Contracts\Auth\Authenticatable;

/** @internal */
final readonly class PendingLogin
{
    public function __construct(public Authenticatable $user, public bool $isRemembered) {}
}
