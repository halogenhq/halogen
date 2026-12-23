<?php

declare(strict_types=1);

namespace Docs\Tables\Views;

use App\Models\Order;
use App\Models\User;

final class OrderPolicy
{
    public function viewAny(User $user): bool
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

    // #region tables/saved-views/4
    public function shareViews(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion tables/saved-views/4
}
