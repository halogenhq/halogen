<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Authenticatable;

final class RedirectPolicy
{
    use DecidedByGate;

    public function create(Authenticatable $user): Response
    {
        return $this->manage($user);
    }
}
