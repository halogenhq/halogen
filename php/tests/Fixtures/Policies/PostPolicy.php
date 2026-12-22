<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Policies;

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;

final class PostPolicy
{
    public function viewFee(User $user, Post $post): bool
    {
        return true;
    }
}
