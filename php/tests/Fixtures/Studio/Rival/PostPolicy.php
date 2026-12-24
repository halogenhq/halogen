<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Rival;

use Halogen\Tests\Fixtures\Models\User;

final class PostPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }
}
