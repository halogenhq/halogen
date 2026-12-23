<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\EmailVerification;
use Halogen\Http\Catalog;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Inertia\Response;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/** @internal */
final readonly class EmailVerificationController
{
    private const int PER_MINUTE = 2;

    public function __construct(private PanelDefinition $panel, private EmailVerification $verification) {}

    public function show(): Response|RedirectResponse
    {
        $user = Auth::user();

        return $this->verification->holds($user)
            ? Inertia::render(PageComponent::AuthEmailVerificationPrompt->value, ['email' => $user->getEmailForVerification()])
            : $this->goOn();
    }

    public function store(AccountThrottle $throttle): RedirectResponse
    {
        $user = Auth::user();
        if (! $this->verification->holds($user)) {
            return $this->goOn();
        }
        $wait = $throttle->hit('verify-email', (string) Auth::id(), self::PER_MINUTE);
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }
        $this->verification->send($user);
        Notification::make(Catalog::current()->message('auth.email_verification.sent'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->verification->promptUrl());
    }

    public function verify(Request $request, string $id, string $hash): RedirectResponse
    {
        $user = Auth::user();
        abort_unless($request->hasValidSignature(absolute: false) && $user instanceof MustVerifyEmail && $this->verification->verify($user, $id, $hash), 403);

        return $this->goOn();
    }

    private function goOn(): RedirectResponse
    {
        return redirect()->intended($this->panel->url());
    }
}
