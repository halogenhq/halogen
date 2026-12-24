<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Model;

/** A policy that opens to a guest more than a panel ever does. */
final class ProgrammePolicy
{
    public function viewAny(?User $user): bool
    {
        return true;
    }

    public function view(?User $user, Model $record): bool
    {
        return $user !== null || $record->getAttribute('title') !== 'For the staff';
    }

    public function create(?User $user): bool
    {
        return true;
    }

    public function update(?User $user, Model $record): bool
    {
        return true;
    }

    public function delete(?User $user, Model $record): bool
    {
        return true;
    }

    public function reorder(?User $user): bool
    {
        return true;
    }

    public function export(?User $user): bool
    {
        return true;
    }

    public function import(?User $user): bool
    {
        return true;
    }

    public function viewActivity(?User $user, Model $record): bool
    {
        return true;
    }

    public function discuss(?User $user, Model $record): bool
    {
        return true;
    }

    public function seeFee(User $user): bool
    {
        return true;
    }
}
