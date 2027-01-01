<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Sends the selected deliveries again, as after a receiver was down.
 *
 * @extends BulkAction<Delivery>
 */
final class SendSelectedAgain extends BulkAction
{
    public function __construct(private readonly Webhooks $plugin) {}

    public function ability(): string
    {
        return 'sendAgain';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Send again'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('Each body and its ID stay the same, so the receiver can tell what it has seen.'));
    }

    public function handle(Delivery $delivery): void
    {
        $delivery->update(['status' => DeliveryStatus::Pending, 'finished_at' => null]);
        AfterCommit::run(fn () => $delivery->queue($this->plugin->tries));
    }
}
