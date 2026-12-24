<?php

declare(strict_types=1);

namespace Docs\Tutorial\OrderPages;

// #region getting-started/tutorial-orders/view-page-3
use App\Models\OrderItem;
use App\Models\User;

class OrderItemPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, OrderItem $item): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, OrderItem $item): bool
    {
        return true;
    }

    public function delete(User $user, OrderItem $item): bool
    {
        return true;
    }
}
// #endregion getting-started/tutorial-orders/view-page-3
