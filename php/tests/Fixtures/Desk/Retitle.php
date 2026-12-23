<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\RowPatch;
use Halogen\Action\Step;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post> */
final class Retitle extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresVersion()->rateLimit(Limit::perMinute(3))
            ->labelUsing(fn (Post $post): string => "Retitle {$post->title}")
            ->colorUsing(fn (): Color => Color::Info)
            ->iconUsing(fn (): Icon => Icon::Pencil)
            ->countBadgeUsing(fn (Post $post): NavigationBadge => new NavigationBadge((string) $post->id))
            ->optimisticUsing(fn (Post $post, Columns $columns): RowPatch => RowPatch::make()->set($columns->title, "{$post->title}!"));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['title' => "{$record->title}!"])->save();

        return ActionResult::partial([Step::make('Title')], [Step::make('Feed')->reason('it is down')]);
    }
}
