<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;

/**
 * Dates a finished post now and turns it on, so that its writer needn't set both fields.
 *
 * @extends FormAction<Post>
 */
final class PublishNow extends FormAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publishPosts';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Publish now'));
    }

    public function handle(FormState $state, Columns $columns): null
    {
        $state->set($columns->published, true)->set($columns->published_at, now());

        return null;
    }
}
