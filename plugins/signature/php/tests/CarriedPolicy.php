<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Illuminate\Database\Eloquent\Model;

/** Of a delivery, a parcel and a crate. */
final class CarriedPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Model $carried): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return $user->name !== 'Bao';
    }

    public function update(Member $user, Model $carried): bool
    {
        return $user->name !== 'Bao';
    }

    public function delete(Member $user, Model $carried): bool
    {
        return $user->name === 'Ada';
    }

    public function handOver(Member $user, Model $carried): bool
    {
        return $user->name === 'Dan';
    }

    public function clearSignature(Member $user, Model $carried): bool
    {
        return in_array($user->name, ['Ada', 'Cleo'], true) && $carried->getAttribute('title') !== 'Closed';
    }
}
