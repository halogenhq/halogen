<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use App\Models\Publication;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\RequestException;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;

/** @extends ResourceAction<Post, NoInput> */
final class SyncPartnerFeed extends ResourceAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'syncPartnerFeed';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Sync partner feed'))
            ->icon(Icon::RefreshCw)
            ->pastLabel(__('Synced the partner feed'))
            ->requiresConfirmation()
            ->modalDescription(__("New articles become drafts, and those already filed take the feed's title and teaser."));
    }

    public function handle(Input $input): ActionResult
    {
        try {
            /** @var list<array{title: string, url: string, excerpt?: string|null}> $articles */
            $articles = Http::timeout(10)->get(config()->string('services.partner_feed.url'))->throw()->json();
        } catch (ConnectionException|RequestException $exception) {
            report($exception);

            return ActionResult::danger(__("The partners' feed doesn't answer. Try again later."));
        }
        [$filed, $updated] = DB::transaction(fn (): array => $this->file($articles), attempts: 3);

        return ActionResult::success(__('Synced the partner feed: :filed new, :updated updated.', ['filed' => $filed, 'updated' => $updated]));
    }

    /**
     * The article's original URL files it. A filed one is locked as it's read, so that an editor's save waits for the sync's.
     *
     * @param  list<array{title: string, url: string, excerpt?: string|null}>  $articles
     * @return array{int, int}
     */
    private function file(array $articles): array
    {
        $publication = app(CurrentTenant::class)->get();
        assert($publication instanceof Publication);
        $filed = $updated = 0;
        foreach ($articles as $article) {
            $values = ['title' => $article['title'], 'excerpt' => $article['excerpt'] ?? null];
            $post = Post::query()->whereBelongsTo($publication)->where('canonical_url', $article['url'])->lockForUpdate()->first();
            if ($post !== null) {
                $post->forceFill([...$values, 'lock_version' => $post->lock_version + 1])->save();
                $updated++;
            } else {
                Post::query()->forceCreate([...$values, 'publication_id' => $publication->id, 'user_id' => Auth::id(), 'canonical_url' => $article['url']]);
                $filed++;
            }
        }

        return [$filed, $updated];
    }
}
