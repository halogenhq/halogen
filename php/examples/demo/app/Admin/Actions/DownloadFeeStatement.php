<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/**
 * Downloads what the magazine owes a freelance writer: their posts that carry a fee, the newest first, which accounts
 * reconciles with the writer's invoice.
 *
 * @extends Action<User, NoInput>
 */
final class DownloadFeeStatement extends Action
{
    protected string $model = User::class;

    public function ability(): string
    {
        return 'downloadFeeStatement';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download fee statement'))->icon(Icon::Download)->downloads();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $header = [__('Title'), __('Published at'), __('Fee (VND)')];
        $posts = $record->posts()->whereNotNull('fee')->latest()->latest('id');

        // The rows stream as they are read, so a long-standing writer's statement never has to fit in memory.
        return ActionResult::download(response()->streamDownload(function () use ($header, $posts): void {
            $csv = fopen('php://output', 'w') ?: throw new RuntimeException('The output opens for no write.');
            fputcsv($csv, $header, escape: '');
            foreach ($posts->cursor() as $post) {
                fputcsv($csv, [$post->title, $post->published_at?->toIso8601ZuluString() ?? '', (string) $post->fee], escape: '');
            }
        }, __(':name fee statement', ['name' => $record->name]).'.csv', ['Content-Type' => 'text/csv; charset=utf-8']));
    }
}
