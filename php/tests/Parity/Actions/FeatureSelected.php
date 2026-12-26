<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\BulkAction;
use Halogen\Tests\Parity\Post;

/** @extends BulkAction<Post> */
final class FeatureSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Post $record): void {}
}
