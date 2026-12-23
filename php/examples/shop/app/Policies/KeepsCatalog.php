<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\User;
use Illuminate\Auth\Access\Response;

trait KeepsCatalog
{
    private function keepsCatalog(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin changes the catalog.');
    }
}
