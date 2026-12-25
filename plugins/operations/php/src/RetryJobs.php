<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * Queues the selected failed jobs again, as after an outage. One that can't be queued leaves the others to theirs.
 *
 * @extends BulkAction<FailedJob>
 */
final class RetryJobs extends BulkAction
{
    protected string $model = FailedJob::class;

    public function __construct(private readonly Retries $retries) {}

    public function ability(): string
    {
        return 'retry';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Retry'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('Each job runs again on its own queue, with all its tries.'));
    }

    public function handle(Model $job, Input $input): void
    {
        try {
            $isQueued = $this->retries->retry($job->job_id);
        } catch (Throwable $error) {
            report($error);

            throw new Fail(__('Not queued again. The log has the error.'));
        }
        if (! $isQueued) {
            throw new Skip(__('Retried or forgotten already'));
        }
    }
}
