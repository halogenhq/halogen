<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/**
 * Stops the newsletter for the readers who asked support to, or for the whole list of a partner that closed.
 *
 * @extends BulkAction<Subscriber, NoInput>
 */
final class UnsubscribeSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Unsubscribe'))
            ->pastLabel(__('Unsubscribed'))
            ->requiresConfirmation()
            ->visibleUsing(fn (Subscriber $reader): bool => $reader->status !== SubscriberStatus::Unsubscribed)
            ->queued();
    }

    public function handle(Subscriber $subscriber): void
    {
        $subscriber->forceFill(['status' => SubscriberStatus::Unsubscribed])->save();
    }
}
