<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the deliveries and the received calls, which nobody writes, and who sends and processes them again. */
final readonly class WebhookCallPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewWebhooks');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function delete(Authenticatable $user): bool
    {
        return false;
    }

    public function sendAgain(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function processAgain(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    private function manage(Authenticatable $user): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect('manageWebhooks') : $sees;
    }
}
