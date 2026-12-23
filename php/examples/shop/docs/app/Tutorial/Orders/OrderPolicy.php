<?php

declare(strict_types=1);

namespace Docs\Tutorial\Orders;

// #region getting-started/tutorial-orders/3
use App\Models\Order;
use App\Models\User;

class OrderPolicy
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

    public function delete(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
}
// #endregion getting-started/tutorial-orders/3
