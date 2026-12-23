<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Auth\Access\Response;

final class RedirectPolicy
{
    public function viewAny(KeepsLinks $user): Response
    {
        return self::answer($user->canReadLinks());
    }

    public function view(KeepsLinks $user, Redirect $redirect): Response
    {
        return self::answer($user->canReadLinks());
    }

    public function create(KeepsLinks $user): Response
    {
        return self::answer($user->canKeepLinks());
    }

    public function update(KeepsLinks $user, Redirect $redirect): Response
    {
        return self::answer($user->canKeepLinks());
    }

    public function delete(KeepsLinks $user, Redirect $redirect): Response
    {
        return self::answer($user->canKeepLinks());
    }

    private static function answer(bool $isAllowed): Response
    {
        return $isAllowed ? Response::allow() : Response::deny(__("The editors keep the website's links."));
    }
}
