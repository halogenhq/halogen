<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Order;
use App\Models\User;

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

    public function delete(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, Order $order): bool
    {
        return true;
    }

    // #region resources/activity-log/3
    public function viewActivity(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
    // #endregion resources/activity-log/3
}
