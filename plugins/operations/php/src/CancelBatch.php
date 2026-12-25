<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Bus\BatchRepository;
use Illuminate\Database\Eloquent\Model;

/**
 * Cancels a batch, whose jobs ask before they run.
 *
 * @extends Action<Batch>
 */
final class CancelBatch extends Action
{
    protected string $model = Batch::class;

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

    public function handle(Model $batch, Input $input): ActionResult
    {
        $this->batches->find($batch->id)?->cancel();

        return ActionResult::success(__('The batch is cancelled.'));
    }
}
