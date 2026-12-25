<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/** @extends Action<FailedJob> */
final class RetryJob extends Action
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
            ->modalDescription(__('The job runs again on its own queue, with all its tries.'));
    }

    public function handle(Model $job, Input $input): ActionResult
    {
        try {
            return $this->retries->retry($job->job_id)
                ? ActionResult::success(__('The job is queued again.'))
                : ActionResult::danger(__('The job is gone: it was retried or forgotten.'));
        } catch (Throwable $error) {
            report($error);

            return ActionResult::danger(__("The job wasn't queued again. The log has the error."));
        }
    }
}
