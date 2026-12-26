<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the queued work and who changes it, as the application's gate answers. */
final readonly class OperationsPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewOperations');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function delete(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function retry(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function cancel(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    private function manage(Authenticatable $user): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect('manageOperations') : $sees;
    }
}
