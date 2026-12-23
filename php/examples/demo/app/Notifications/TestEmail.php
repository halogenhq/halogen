<?php

declare(strict_types=1);

namespace App\Notifications;

use App\Models\User;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;

final class TestEmail extends Notification
{
    public function __construct(public readonly string $from, private readonly string $site) {}

    /** @return list<string> */
    public function via(User $user): array
    {
        return ['mail'];
    }

    public function toMail(User $user): MailMessage
    {
        return (new MailMessage)
            ->from($this->from)
            ->subject(__('A test email from :site', ['site' => $this->site]))
            ->line(__("The publication's mail settings work."));
    }
}
