<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Tests\Fixtures\Models\User;

/** Says who views an order, which `OrderPolicy` leaves to `update`. */
final class ReadOrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return ! $order->is_gift;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return $order->status !== OrderStatus::Sent;
    }

    public function reorder(User $user): bool
    {
        return true;
    }

    public function delete(User $user, Order $order): bool
    {
        return false;
    }

    public function export(User $user): bool
    {
        return true;
    }

    public function viewCosts(User $user): bool
    {
        return true;
    }
}
