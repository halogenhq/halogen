<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Post;

/** @extends Action<Post> */
final class Archive extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Archive)->color(Color::Warning)->iconButton()->tooltip('Move to the archive');
    }

    public function handle(Post $record): null
    {
        return null;
    }
}
