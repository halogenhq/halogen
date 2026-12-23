<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Plural;
use App\Enums\IssueStatus;
use App\Enums\SubscriberStatus;
use App\Jobs\SendIssueEmail;
use App\Models\Issue;
use App\Models\Subscriber;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Model;

/**
 * Sends an issue to every subscribed reader of its title. The panel holds the issue's row while it runs, so of two sends
 * the second finds it sent.
 *
 * @extends Action<Issue, NoInput>
 */
final class SendIssue extends Action
{
    protected string $model = Issue::class;

    public function ability(): string
    {
        return 'send';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Send'))
            ->pastLabel(__('Sent the issue'))
            ->requiresConfirmation()
            ->modalDescriptionUsing(fn (Issue $issue): string => __('Every subscribed reader receives #:number now.', ['number' => $issue->number]))
            ->visibleUsing(fn (Issue $issue): bool => $issue->status !== IssueStatus::Sent)
            // An issue without a section has nothing to read yet.
            ->disabledUsing(fn (Issue $issue): bool => $issue->sections === [])
            ->queued();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $readers = Subscriber::query()
            ->where('publication_id', $record->publication_id)
            ->where('status', SubscriberStatus::Subscribed)
            ->get('id');
        $record->forceFill(['status' => IssueStatus::Sent, 'sent_at' => now(), 'readers' => $readers->count(), 'reached' => 0])->save();
        $readers->each(fn (Subscriber $reader) => SendIssueEmail::dispatch($record->id, $reader->id)->afterCommit());

        return ActionResult::success(Plural::of($readers->count(), 'Sent to 1 reader.', 'Sent to :count readers.'));
    }
}
