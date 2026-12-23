<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\Delivery;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class DeliveryPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Delivery $delivery): bool
    {
        return true;
    }

    /** The provider's script reports on an editor's token. */
    public function create(User $user): Response
    {
        return $this->reports($user);
    }

    public function update(User $user, Delivery $delivery): Response
    {
        return $this->reports($user);
    }

    public function delete(User $user, Delivery $delivery): bool
    {
        return false;
    }

    private function reports(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__('The editors write the newsletter.'));
    }
}
