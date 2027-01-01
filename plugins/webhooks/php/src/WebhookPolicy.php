<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the webhooks and who changes them, as the application's gate answers. */
final readonly class WebhookPolicy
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

    public function create(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function update(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function delete(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function sendTest(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function showSecret(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function changeSecret(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    private function manage(Authenticatable $user): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect('manageWebhooks') : $sees;
    }
}
