<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\NavigationBadge;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends ResourceAction<Post, VisitInput> */
final class SyncFeed extends ResourceAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->authorizationTooltip()
            ->countBadgeUsing(fn (): NavigationBadge => new NavigationBadge((string) Post::query()->count()))
            ->schema(VisitInput::class, fn (Columns $input, Columns $post): array => [TextInput::make($input->url)->url()->required()]);
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success("Synced {$input->url}.");
    }
}
