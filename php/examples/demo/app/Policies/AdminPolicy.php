<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class AdminPolicy
{
    public function viewPanel(User $user): bool
    {
        // The panel has no page yet that asks an invitee to verify their address.
        return $user->hasVerifiedEmail();
    }

    public function viewAnalytics(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('Only editors read the analytics.'));
    }

    public function viewSettings(User $user): Response
    {
        return $user->role->canEdit() || $user->role === Role::Viewer || $user->role === Role::Author
            ? Response::allow()
            : Response::deny(__("The editors keep the publication's settings."));
    }

    public function updateSettings(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('Only editors change the settings.'));
    }

    public function clearDrafts(User $user): Response
    {
        return $user->role->isWriter() ? Response::allow() : Response::deny(__('Only writers keep drafts here.'));
    }
}
