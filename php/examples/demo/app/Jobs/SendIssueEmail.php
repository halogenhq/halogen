<?php

declare(strict_types=1);

namespace App\Jobs;

use App\Enums\IssueStatus;
use App\Models\Issue;
use App\Models\Subscriber;
use App\Notifications\IssueEmail;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use LogicException;
use Throwable;

/** One reader's copy, so that an address that the mail server refuses fails that reader's alone. */
final class SendIssueEmail implements ShouldQueue
{
    use Queueable;

    public function __construct(private readonly int $issue, private readonly int $reader) {}

    public function handle(): void
    {
        $issue = Issue::query()->findOrFail($this->issue);
        if ($issue->status !== IssueStatus::Sent) {
            $this->fail(new LogicException("Issue #{$issue->number} hasn't been sent, so it goes to no reader."));

            return;
        }
        Subscriber::query()->findOrFail($this->reader)->notifyNow(new IssueEmail($issue));
        try {
            $issue->countReached();
        } catch (Throwable $failure) {
            // The reader has the email, so a count that fails must not send it again.
            report($failure);
        }
    }
}
