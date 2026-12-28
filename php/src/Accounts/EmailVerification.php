<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\PanelDefinition;
use Halogen\Support\ConfiguredNumber;
use Illuminate\Auth\Events\Verified;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Notifications\Dispatcher;
use Illuminate\Contracts\Routing\UrlGenerator;

/** @internal */
final readonly class EmailVerification
{
    public function __construct(private PanelDefinition $panel, private UrlGenerator $url, private Application $app) {}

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
        // A proxy may change the host that a full URL's signature would cover.
        $link = $this->url->temporarySignedRoute(
            "halogen.{$this->panel->id}.verify-email.verify",
            now()->addMinutes(ConfiguredNumber::of('auth.verification.expire', 60)),
            ['hash' => $this->hash($user)],
            absolute: false,
        );
        $this->app->make(Dispatcher::class)->send($user, (new VerifyEmailLink(url($link)))->locale($this->app->getLocale()));
    }

    /** @return bool Whether the link was this panel's own to the user, for the address that they have. */
    public function verify(MustVerifyEmail&Authenticatable $user, string $hash): bool
    {
        if (! hash_equals($this->hash($user), $hash)) {
            return false;
        }
        if (! $user->hasVerifiedEmail() && $user->markEmailAsVerified()) {
            event(new Verified($user));
        }

        return true;
    }

    // Names neither the user nor the address, which a link in a log would give away.
    private function hash(MustVerifyEmail&Authenticatable $user): string
    {
        $id = $user->getAuthIdentifier();

        return hash('sha256', implode("\0", [$this->panel->id, is_scalar($id) ? (string) $id : '', $user->getEmailForVerification()]));
    }
}
