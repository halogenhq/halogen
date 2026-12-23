<?php

declare(strict_types=1);

namespace App\Notifications;

use App\Models\Subscriber;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;
use Illuminate\Support\Facades\URL;

final class ConfirmSubscription extends Notification implements ShouldQueue
{
    use Queueable;

    /** @return list<string> */
    public function via(Subscriber $reader): array
    {
        return ['mail'];
    }

    public function toMail(Subscriber $reader): MailMessage
    {
        return (new MailMessage)
            ->subject('Confirm your subscription to The Forge')
            ->greeting("Hi {$reader->first_name},")
            ->line("Please confirm that you want The Forge's newsletter at this address:")
            ->action('Confirm', URL::signedRoute('subscriptions.confirm', $reader))
            ->line("If you didn't sign up for it, ignore this email and you won't get the newsletter.");
    }
}
