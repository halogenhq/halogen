<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Tests\Parity\Post;

/** @extends Action<Post> */
final class Unpublish extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->color(Color::Danger)->requiresConfirmation();
    }

    public function handle(Post $record): null
    {
        return null;
    }
}
