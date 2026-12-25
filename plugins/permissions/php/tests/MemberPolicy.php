<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

final class MemberPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Member $member): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user, Member $member): bool
    {
        return true;
    }

    public function delete(Member $user, Member $member): bool
    {
        return true;
    }
}
