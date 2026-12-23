<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Models\Publication;
use App\Models\User;
use Illuminate\Support\Carbon;

trait SeedsRecords
{
    /** A moment that many days from the run's, in UTC. */
    private function at(int $days, int $hour, int $minute = 0): Carbon
    {
        return today('UTC')->addDays($days)->setTime($hour, $minute);
    }

    private function member(string $email): User
    {
        return User::query()->where('email', $email)->firstOrFail();
    }

    private function publication(string $slug): Publication
    {
        return Publication::query()->where('slug', $slug)->firstOrFail();
    }
}
