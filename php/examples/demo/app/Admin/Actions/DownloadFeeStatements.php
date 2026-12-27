<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Post;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;
use RuntimeException;

/**
 * Downloads what the magazine owes the selected writers in one file, which accounts reconciles with their invoices at the
 * end of the month.
 *
 * @extends BulkCollectionAction<User, NoInput>
 */
final class DownloadFeeStatements extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'downloadFeeStatement';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download fee statements'))->icon(Icon::Download)->downloads()->deselectRecordsAfterCompletion();
    }

    /** @param Collection<int, User> $records */
    public function handle(Collection $records): ActionResult
    {
        $names = $records->mapWithKeys(fn (User $writer): array => [$writer->id => $writer->name]);
        $posts = Post::query()->whereIn('user_id', $names->keys())->whereNotNull('fee')->orderBy('user_id')->latest()->latest('id');
        if ($posts->doesntExist()) {
            return ActionResult::danger(__('None of them has a post with a fee'));
        }
        $header = [__('Writer'), __('Title'), __('Published at'), __('Fee (VND)')];

        return ActionResult::download(response()->streamDownload(function () use ($header, $names, $posts): void {
            $csv = fopen('php://output', 'w') ?: throw new RuntimeException('The output opens for no write.');
            fputcsv($csv, $header, escape: '');
            foreach ($posts->cursor() as $post) {
                fputcsv($csv, [$names[$post->user_id], $post->title, $post->published_at?->toIso8601ZuluString() ?? '', (string) $post->fee], escape: '');
            }
        }, __('Fee statements').'.csv', ['Content-Type' => 'text/csv; charset=utf-8']));
    }
}
