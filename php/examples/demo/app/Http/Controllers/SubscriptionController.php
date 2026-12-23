<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Illuminate\Http\Response;

final class SubscriptionController
{
    /** A reader who has since unsubscribed or bounced keeps their status. */
    public function confirm(Subscriber $subscriber): Response
    {
        if ($subscriber->status === SubscriberStatus::Pending) {
            $subscriber->forceFill(['status' => SubscriberStatus::Subscribed, 'confirmed_at' => now()])->save();
        }

        return response('Thanks: your subscription to The Forge is confirmed.')->header('Content-Type', 'text/plain; charset=utf-8');
    }
}
