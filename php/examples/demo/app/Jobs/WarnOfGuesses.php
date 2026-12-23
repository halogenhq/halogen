<?php

declare(strict_types=1);

namespace App\Jobs;

use App\Models\User;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

final class WarnOfGuesses implements ShouldQueue
{
    use Queueable;

    public function __construct(public readonly string $email, public readonly string $ip) {}

    public function handle(): void
    {
        $member = User::query()->where('email', $this->email)->first();
        if ($member !== null) {
            Notification::make(fn (): string => __('Your login was held off'))
                ->body(fn (): string => __("Too many wrong passwords came from :ip. If that wasn't you, change your password.", ['ip' => $this->ip]))
                ->status(Status::Warning)
                ->icon(Icon::KeyRound)
                ->sendToDatabase($member);
        }
    }
}
