<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends FormAction<Post> */
final class RoundFee extends FormAction
{
    protected string $model = Post::class;

    public static bool $asksForPassword = false;

    public function definition(Definition $action): Definition
    {
        return self::$asksForPassword ? $action->requiresPasswordConfirmation() : $action;
    }

    public function handle(FormState $state, Columns $columns): ?ActionResult
    {
        $state->set($columns->fee, (string) round((float) $state->get($columns->fee)));

        return null;
    }
}
