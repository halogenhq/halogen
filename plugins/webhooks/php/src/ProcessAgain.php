<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Queues the sender's job again for a stored call.
 *
 * @extends Action<ReceivedCall>
 */
final class ProcessAgain extends Action
{
    public function __construct(private readonly Webhooks $plugin) {}

    public function ability(): string
    {
        return 'processAgain';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Process again'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('The job runs again for this call, even if it has already done its work.'))
            ->visibleUsing(fn (ReceivedCall $call): bool => $call->is_known);
    }

    public function handle(ReceivedCall $received): ActionResult
    {
        $sender = $this->plugin->senders[$received->name] ?? null;
        if ($sender === null) {
            return ActionResult::danger(__('No sender of that name is set up.'));
        }
        $call = $sender->callOf((int) $received->id);
        if ($call === null) {
            return ActionResult::danger(__('The call is gone.'));
        }

        return AfterCommit::tell(fn () => $sender->process($call), __('The call is queued again.'), __("It wasn't queued. The log has the error."));
    }
}
