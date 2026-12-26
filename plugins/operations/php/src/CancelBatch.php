<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Bus\BatchRepository;

/**
 * Cancels a batch, whose jobs ask before they run.
 *
 * @extends Action<Batch>
 */
final class CancelBatch extends Action
{
    public function __construct(private readonly BatchRepository $batches) {}

    public function ability(): string
    {
        return 'cancel';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Cancel'))
            ->icon(Icon::Ban)
            ->color(Color::Danger)
            ->destructive()
            ->requiresConfirmation()
            ->modalDescription(__("The batch's jobs that check for it are skipped. Those already running finish."))
            ->visibleUsing(fn (Batch $batch): bool => $batch->finished_at === null);
    }

    public function handle(Batch $batch): ActionResult
    {
        $this->batches->find($batch->id)?->cancel();

        return ActionResult::success(__('The batch is cancelled.'));
    }
}
