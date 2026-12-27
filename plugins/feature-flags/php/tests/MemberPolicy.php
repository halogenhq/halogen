<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

/** Nobody of the panel views the members of another company. */
final class MemberPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Member $member): bool
    {
        return ! str_ends_with($member->email, '@private.example');
    }

    public function create(Member $user): bool
    {
        return false;
    }

    public function update(Member $user): bool
    {
        return false;
    }

    public function delete(Member $user): bool
    {
        return false;
    }
}
