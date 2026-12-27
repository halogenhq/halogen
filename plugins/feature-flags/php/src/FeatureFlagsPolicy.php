<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the flags and who changes them, as the application's gate answers. */
final readonly class FeatureFlagsPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewFeatureFlags');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function manage(Authenticatable $user): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect('manageFeatureFlags') : $sees;
    }
}
