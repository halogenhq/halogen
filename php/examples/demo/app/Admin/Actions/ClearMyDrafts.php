<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Plural;
use App\Models\Post;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;

/**
 * A writer starts their pitches over.
 *
 * @extends PageAction<NoInput>
 */
final class ClearMyDrafts extends PageAction
{
    public function ability(): string
    {
        return 'clear-drafts';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Clear my drafts'))
            ->pastLabel(__('Cleared their drafts'))
            ->icon(Icon::Trash)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription(__('Your unpublished posts are deleted. Your published posts stay.'));
    }

    public function handle(Input $input): ActionResult
    {
        $user = Auth::user();
        assert($user instanceof User);
        // Locked as they're read, so that one an editor publishes meanwhile stays.
        $count = DB::transaction(function () use ($user): int {
            $drafts = $user->posts()->where('publication_id', app(CurrentTenant::class)->get()?->getKey())->where('published', false)->lockForUpdate()->get();
            $drafts->each(fn (Post $draft): ?bool => $draft->delete());

            return $drafts->count();
        }, attempts: 3);

        return ActionResult::success(Plural::of($count, 'Deleted :count draft.', 'Deleted :count drafts.'));
    }
}
