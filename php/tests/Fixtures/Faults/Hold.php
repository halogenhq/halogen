<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\Action;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;

/** @extends Action<Post> */
final class Hold extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(User $user): void {}
}
