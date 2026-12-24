<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Plural;
use App\Jobs\ReindexPost;
use App\Models\Post;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Support\Facades\Auth;

/** Puts every post of the title into the website's search again, longer than a request or a job's minute, on the search queue's worker. */
final class RebuildSearchIndex extends PageAction
{
    public function ability(): string
    {
        return 'update-settings';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Rebuild the search index'))
            ->pastLabel(__('Rebuilt the search index'))
            ->icon(Icon::ScanSearch)
            ->requiresConfirmation()
            ->modalDescription(__("Every post of the title goes into the website's search again, in the background."))
            ->queue('search')
            ->timeout(30 * 60)
            ->withoutOverlapping()
            ->authorizationTooltip();
    }

    public function handle(Input $input): ActionResult
    {
        $user = Auth::user();
        assert($user instanceof User);
        $posts = Post::query()->where('publication_id', app(CurrentTenant::class)->get()?->getKey());
        $count = $posts->count();
        $posts->lazyById()->each(fn (Post $post) => ReindexPost::dispatch($post, $user));

        return ActionResult::success(Plural::of($count, "The search index holds the title's one post.", "The search index holds the title's :count posts."));
    }
}
