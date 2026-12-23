<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\BulkAction;
use Halogen\Action\Input;
use Halogen\Tests\Parity\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Post> */
final class FeatureSelected extends BulkAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): void {}
}
