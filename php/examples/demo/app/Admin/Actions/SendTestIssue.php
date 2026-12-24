<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Issue;
use App\Models\User;
use App\Notifications\IssueEmail;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * Sends an issue to the editor's own address, to read it as the subscribers will. The mail server may take seconds to
 * answer, so the mail goes from the queue while the desk goes on with the issue.
 *
 * @extends Action<Issue, NoInput>
 */
final class SendTestIssue extends Action
{
    protected string $model = Issue::class;

    public function ability(): string
    {
        return 'sendTest';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Send test'))
            ->pastLabel(__('Sent a test'))
            ->disabledUsing(fn (Issue $issue): bool => $issue->sections === []);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $user = Auth::user();
        assert($user instanceof User);
        $user->notify((new IssueEmail($record))->afterCommit());

        return ActionResult::success(__('Test sent to :email.', ['email' => $user->email]));
    }
}
