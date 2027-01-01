<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

final class OrderPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Order $order): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user, Order $order): bool
    {
        return true;
    }

    public function delete(Member $user, Order $order): bool
    {
        return true;
    }

    public function openInvoice(Member $user, Order $order): bool
    {
        return ! str_starts_with($order->number, 'SECRET');
    }

    public function changeInvoice(Member $user, Order $order): bool
    {
        return $user->name !== 'Cam' && $this->openInvoice($user, $order);
    }
}
