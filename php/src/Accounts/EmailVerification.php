<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\PanelDefinition;
use Illuminate\Auth\Events\Verified;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Notifications\Dispatcher;
use Illuminate\Contracts\Routing\UrlGenerator;

/** @internal */
final readonly class EmailVerification
{
    public function __construct(private PanelDefinition $panel, private Dispatcher $notifications, private UrlGenerator $url, private Application $app) {}

    /** @phpstan-assert-if-true MustVerifyEmail&Authenticatable $user */
    public function holds(?Authenticatable $user): bool
    {
        return $this->panel->accounts->verifiesEmail && $user instanceof MustVerifyEmail && ! $user->hasVerifiedEmail();
    }

    public function promptUrl(): string
    {
        return $this->panel->url('verify-email');
    }

    /** Emails a link that binds to the user and to the address that it goes to. */
    public function send(MustVerifyEmail&Authenticatable $user): void
    {
        $id = $user->getAuthIdentifier();
        // A proxy may change the host that a full URL's signature would cover.
        $link = $this->url->temporarySignedRoute(
            "halogen.{$this->panel->id}.verify-email.verify",
            now()->addMinutes(config()->integer('auth.verification.expire', 60)),
            ['id' => is_scalar($id) ? (string) $id : '', 'hash' => self::hash($user)],
            absolute: false,
        );
        $this->notifications->send($user, (new VerifyEmailLink(url($link)))->locale($this->app->getLocale()));
    }

    /** @return bool Whether the link was the user's own, for the address that they have. */
    public function verify(MustVerifyEmail&Authenticatable $user, string $id, string $hash): bool
    {
        $own = $user->getAuthIdentifier();
        if (! is_scalar($own) || ! hash_equals((string) $own, $id) || ! hash_equals(self::hash($user), $hash)) {
            return false;
        }
        if (! $user->hasVerifiedEmail() && $user->markEmailAsVerified()) {
            event(new Verified($user));
        }

        return true;
    }

    private static function hash(MustVerifyEmail $user): string
    {
        return hash('sha256', $user->getEmailForVerification());
    }
}
