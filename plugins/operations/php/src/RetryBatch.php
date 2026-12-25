<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Bus\BatchRepository;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * Queues a batch's failed jobs again, as `queue:retry-batch` does.
 *
 * @extends Action<Batch>
 */
final class RetryBatch extends Action
{
    protected string $model = Batch::class;

    public function __construct(private readonly BatchRepository $batches, private readonly Retries $retries) {}

    public function ability(): string
    {
        return 'retry';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Retry failed jobs'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('Each job that failed for good runs again, with all its tries. A job that skips a cancelled batch does nothing.'))
            ->visibleUsing(fn (Batch $batch): bool => $batch->failed_jobs > 0);
    }

    public function handle(Model $batch, Input $input): ActionResult
    {
        $queued = 0;
        try {
            foreach ($this->batches->find($batch->id)->failedJobIds ?? [] as $id) {
                $queued += $this->retries->retry($id) ? 1 : 0;
            }
        } catch (Throwable $error) {
            report($error);

            return ActionResult::danger(__("The failed jobs weren't all queued again. The log has the error."));
        }

        return $queued === 0
            ? ActionResult::danger(__('No failed job of the batch is kept.'))
            : ActionResult::success(trans_choice("The batch's failed job is queued again.|The batch's :count failed jobs are queued again.", $queued));
    }
}
