<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->role !== 'guest';
    }

    public function create(User $user): bool
    {
        return in_array($user->role, ['admin', 'editor'], true);
    }

    public function update(User $user, Order $order): Response
    {
        return $order->status === OrderStatus::Sent ? Response::deny('It left the depot.') : Response::allow();
    }

    public function reorder(User $user): bool
    {
        return $user->role === 'admin';
    }

    public function delete(User $user, Order $order): bool
    {
        return false;
    }

    public function export(User $user): Response
    {
        return $user->role === 'freelancer' ? Response::deny('Ask the desk for a file.') : Response::allow();
    }

    public function viewCosts(User $user): bool
    {
        return $user->role === 'admin';
    }
}
