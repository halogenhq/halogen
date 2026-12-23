<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\Impersonation;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Halogen\Http\Catalog;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/** @internal */
final readonly class ImpersonationController
{
    private const int PER_MINUTE = 6;

    public function __construct(private PanelDefinition $panel, private Impersonation $impersonation) {}

    public function store(Request $request, AccountThrottle $throttle, string $user): RedirectResponse
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $by = Auth::user() ?? throw new AuthorizationException;
        $actor = Auth::id();
        $wait = max($throttle->hit('impersonation-by-network', AccountThrottle::network($request), self::PER_MINUTE), $throttle->hit('impersonation', (string) $actor, self::PER_MINUTE));
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }
        if ($request->query('by') !== (string) $actor) {
            throw new AuthorizationException(Catalog::current()->message('auth.impersonation.denied'));
        }
        $other = $this->impersonation->find($user) ?? abort(404);
        $this->impersonation->inspect($request, $by, $other)->authorize();
        $this->impersonation->begin($request, $by, $other);
        Dispatch::event(new ImpersonationStarted($this->panel->id, $actor, Auth::id(), $request->ip()));
        // The browser's history keeps the impersonator's pages.
        Inertia::clearHistory();

        return redirect($this->panel->url());
    }

    public function destroy(Request $request): RedirectResponse
    {
        $other = Auth::id();
        $this->impersonation->end($request) ?? abort(404);
        Dispatch::event(new ImpersonationStopped($this->panel->id, Auth::id(), $other, $request->ip()));
        Inertia::clearHistory();
        Notification::make(Catalog::current()->message('auth.impersonation.stopped'))->status(Status::Success)->send();

        return redirect($this->panel->url());
    }
}
