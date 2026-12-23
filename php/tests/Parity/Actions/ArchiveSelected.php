<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Post> */
final class ArchiveSelected extends BulkAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Archive);
    }

    public function handle(Model $record, Input $input): void {}
}
