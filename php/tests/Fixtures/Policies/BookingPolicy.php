<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Policies;

use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Fixtures\Models\User;

final class BookingPolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function create(): bool
    {
        return true;
    }

    public function update(User $user, Booking $booking): bool
    {
        return $booking->status !== 'closed';
    }

    public function delete(): bool
    {
        return true;
    }

    public function approve(User $user): bool
    {
        return $user->role === 'admin';
    }
}
