<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Trash;

use Halogen\Tests\Parity\User;

final class PostPolicy
{
    public function restore(User $user, Post $post): bool
    {
        return true;
    }
}
