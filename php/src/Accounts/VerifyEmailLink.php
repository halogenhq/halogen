<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Auth\Notifications\VerifyEmail;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueue;

/**
 * Laravel's mail with the link of the panel's own route, which `VerifyEmail::toMailUsing()` words as any other.
 *
 * @internal
 */
final class VerifyEmailLink extends VerifyEmail implements ShouldBeEncrypted, ShouldQueue
{
    use Queueable;

    public function __construct(public readonly string $url) {}

    protected function verificationUrl($notifiable): string
    {
        return $this->url;
    }
}
