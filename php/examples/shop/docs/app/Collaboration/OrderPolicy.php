<?php

declare(strict_types=1);

namespace Docs\Collaboration;

use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return true;
    }

    public function ship(User $user, Order $order): bool
    {
        return $order->status->isOpen();
    }

    public function delete(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }

    // #region panels/collaboration/discussions-5
    public function discuss(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('A shipped or cancelled order\'s discussion is closed.');
    }

    public function moderateDiscussion(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
    // #endregion panels/collaboration/discussions-5
}
