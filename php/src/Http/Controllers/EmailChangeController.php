<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\EmailChange;
use Halogen\Accounts\Impersonation;
use Halogen\Events\EmailChanged;
use Halogen\Events\EmailChangeReverted;
use Halogen\Http\Catalog;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/** @internal */
final readonly class EmailChangeController
{
    private const int PER_MINUTE = 6;

    public function __construct(private PanelDefinition $panel, private EmailChange $change, private AccountThrottle $throttle) {}

    public function verify(Request $request, Impersonation $impersonation): RedirectResponse
    {
        [$user, $email, $from] = $this->link($request);
        abort_if($user !== (string) Auth::id() || $impersonation->isActive($request), 403);
        $changed = $this->change->verify($user, $email, $from);
        if ($changed === null) {
            return $this->expired($this->panel->url());
        }
        Dispatch::event(new EmailChanged($this->panel->id, RecordKey::of($changed->getAuthIdentifier()), $request->ip()));
        Notification::make(Catalog::current()->message('auth.email_change.verified', ['email' => $email]))->status(Status::Success)->send();

        return redirect($this->panel->url());
    }

    /** Whoever is logged in, if anyone. */
    public function revert(Request $request): RedirectResponse
    {
        [$user, $email, $from] = $this->link($request);
        $kept = $this->change->revert($user, $email, $from);
        if ($kept === null) {
            return $this->expired($this->panel->loginUrl());
        }
        Dispatch::event(new EmailChangeReverted($this->panel->id, RecordKey::of($kept->getAuthIdentifier()), $request->ip()));
        Notification::make(Catalog::current()->message('auth.email_change.reverted', ['email' => $email]))->status(Status::Success)->persistent()->send();

        return redirect($this->panel->loginUrl());
    }

    /** @return array{string, string, string} The user's key, the address that the link sets and the one that it replaces. */
    private function link(Request $request): array
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $link = array_map(fn (string $name): string => is_string($value = $request->query($name)) ? $value : abort(403), ['user', 'email', 'from']);
        $wait = max($this->throttle->hit('email-change-by-network', AccountThrottle::network($request), self::PER_MINUTE), $this->throttle->hit('email-change', $link[0], self::PER_MINUTE));
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }

        return $link;
    }

    private function expired(string $url): RedirectResponse
    {
        Notification::make(Catalog::current()->message('auth.email_change.expired'))->status(Status::Danger)->send();

        return redirect($url);
    }
}
