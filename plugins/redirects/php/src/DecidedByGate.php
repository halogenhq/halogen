<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the redirects and the missing pages, and who changes them, as the application's gate answers. */
trait DecidedByGate
{
    public function __construct(private readonly Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->asks($user, $this->gate->has('viewRedirects') ? 'viewRedirects' : 'manageRedirects', __("You can't see the redirects."));
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function update(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    public function delete(Authenticatable $user): Response
    {
        return $this->manage($user);
    }

    private function manage(Authenticatable $user): Response
    {
        return $this->asks($user, 'manageRedirects', __("You can't change the redirects."));
    }

    private function asks(Authenticatable $user, string $ability, string $refusal): Response
    {
        $answer = $this->gate->forUser($user)->inspect($ability);

        return $answer->allowed() || $answer->message() !== null ? $answer : Response::deny($refusal);
    }
}
