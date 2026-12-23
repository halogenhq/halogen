<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;

final class ConfirmSubscriptionController
{
    public function __invoke(Subscriber $subscriber): string
    {
        if ($subscriber->status === SubscriberStatus::Pending) {
            $subscriber->forceFill(['status' => SubscriberStatus::Subscribed, 'confirmed_at' => now()])->save();
        }

        return 'Thanks: your subscription to The Forge is confirmed.';
    }
}
