<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Skip;
use Halogen\Schema\Icon;

/**
 * Queues the senders' jobs again for the selected calls.
 *
 * @extends BulkAction<ReceivedCall>
 */
final class ProcessSelectedAgain extends BulkAction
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
            ->modalDescription(__('The job runs again for each call, even if it has already done its work.'));
    }

    public function handle(ReceivedCall $received): void
    {
        $sender = $this->plugin->senders[$received->name] ?? throw new Skip(__('No sender of that name is set up.'));
        $call = $sender->callOf((int) $received->id) ?? throw new Skip(__('The call is gone.'));
        AfterCommit::run(fn () => $sender->process($call));
    }
}
