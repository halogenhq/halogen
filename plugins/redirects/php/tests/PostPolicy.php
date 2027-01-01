<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

final class PostPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user): bool
    {
        return true;
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user): bool
    {
        return true;
    }

    public function delete(Member $user): bool
    {
        return true;
    }
}
