<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Post;

/** @extends FormAction<Post> */
final class SuggestKeywords extends FormAction
{
    protected string $model = Post::class;

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Star)->iconButton();
    }

    public function handle(FormState $state, Columns $columns): ?ActionResult
    {
        return null;
    }
}
