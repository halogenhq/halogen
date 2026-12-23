<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Contracts\Auth\Authenticatable;

/** The user of a panel with `impersonation()`. */
interface HasImpersonation extends Authenticatable
{
    /** Whether the user may act as others. */
    public function canImpersonate(): bool;

    /** Whether others may act as the user. Leave out those who may impersonate, or one admin acts as another. */
    public function canBeImpersonated(): bool;
}
