<?php

declare(strict_types=1);

namespace Docs\Policies;

use App\Enums\Role;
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

    // #region users-and-access/authorization/authorization-1
    public function update(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('Only a pending or processing order changes.');
    }

    public function delete(User $user, Order $order): Response
    {
        return $user->role === Role::Admin
            ? Response::allow()
            : Response::deny('Only an admin deletes an order.');
    }
    // #endregion users-and-access/authorization/authorization-1

    // #region users-and-access/authorization/field-authorization-1
    public function setStatus(User $user): bool
    {
        return $user->role === Role::Admin;
    }
    // #endregion users-and-access/authorization/field-authorization-1

    // #region resources/pages/edit-page-5
    public function cancel(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('Only a pending or processing order is cancelled.');
    }
    // #endregion resources/pages/edit-page-5

    // #region resources/pages/1
    public function cancelUnpaid(User $user): Response
    {
        return $user->role === Role::Admin
            ? Response::allow()
            : Response::deny('Only an admin cancels unpaid orders.');
    }
    // #endregion resources/pages/1

    public function ship(User $user, Order $order): bool
    {
        return $order->status->isOpen();
    }

    public function refund(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }

    // #region actions/placing-actions/2
    public function cancelStale(User $user): Response
    {
        return $user->isAdmin()
            ? Response::allow()
            : Response::deny('Only an admin cancels orders in bulk.');
    }
    // #endregion actions/placing-actions/2

    // #region actions/index/denial-notification
    public function archive(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
    // #endregion actions/index/denial-notification

    // #region forms/sections/tabs-9
    public function viewTotal(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion forms/sections/tabs-9

    // #region users-and-access/policies/discussions
    public function discuss(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('This order\'s discussion is closed.');
    }

    public function moderateDiscussion(User $user, Order $order): bool
    {
        return $user->isAdmin();
    }
    // #endregion users-and-access/policies/discussions
}
