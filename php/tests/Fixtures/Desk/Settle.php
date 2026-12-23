<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post> */
final class Settle extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action->content(fn (Columns $post): Infolist => Infolist::make([
            TextEntry::make($post->title),
            TextEntry::make($post->fee)->visibleFor('feature'),
            IconEntry::boolean($post->featured)->visibleUsing(fn (Post $post): bool => $post->featured),
        ]));
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        return null;
    }
}
