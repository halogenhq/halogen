<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Auth\Notifications\ResetPassword;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueue;
use SensitiveParameter;

/**
 * Laravel's mail with the link of the panel's own page, which `ResetPassword::toMailUsing()` words as any other.
 *
 * @internal
 */
final class ResetPasswordLink extends ResetPassword implements ShouldBeEncrypted, ShouldQueue
{
    use Queueable;

    public function __construct(#[SensitiveParameter] string $token, #[SensitiveParameter] public readonly string $url)
    {
        parent::__construct($token);
    }

    protected function resetUrl($notifiable): string
    {
        return $this->url;
    }
}
