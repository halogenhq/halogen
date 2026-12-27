<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueueAfterCommit;
use Illuminate\Foundation\Queue\Queueable;

/**
 * Has the assistant answer in a discussion. It runs once, since a second try would pay the provider again.
 *
 * @internal
 */
final class AnswerQuestion implements ShouldBeEncrypted, ShouldQueueAfterCommit
{
    use Queueable;

    public int $tries = 1;

    // Within the 90 seconds after which a queue of Laravel's hands a job out again.
    public int $timeout = 85;

    public bool $failOnTimeout = true;

    public function __construct(public readonly AssistantQuestion $question) {}

    public function handle(DiscussionAnswers $answers): void
    {
        $answers->answer($this->question);
    }

    /** Where the worker ended the job, which had no chance to say so. */
    public function failed(): void
    {
        app(DiscussionAnswers::class)->fail($this->question);
    }
}
