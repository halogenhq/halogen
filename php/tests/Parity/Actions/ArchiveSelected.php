<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Post;

/** @extends BulkAction<Post> */
final class ArchiveSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Archive);
    }

    public function handle(Post $record): void {}
}
