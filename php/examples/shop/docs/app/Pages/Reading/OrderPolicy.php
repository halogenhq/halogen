<?php

declare(strict_types=1);

namespace Docs\Pages\Reading;

// #region resources/pages/view-page-2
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
        return $user->isAdmin() || $order->status->isOpen();
    }

    public function delete(User $user, Order $order): Response
    {
        return $user->isAdmin()
            ? Response::allow()
            : Response::deny('Only an admin deletes an order.');
    }
}
// #endregion resources/pages/view-page-2
