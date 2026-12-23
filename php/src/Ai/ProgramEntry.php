<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Events\AuthorizationDenied;
use Halogen\Events\Origin;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Halogen\Schema\ActivityOriginKind;
use Halogen\Support\Dispatch;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\Response;

/**
 * Serves a request as the user of its token, whom it never looks for in a session.
 *
 * @internal
 */
final readonly class ProgramEntry
{
    public function __construct(private PanelDefinition $panel, private PanelAccess $access, private EmailVerification $verification, private CurrentTenant $tenant) {}

    /**
     * @param  string|null  $tenant  The route key in the URL, of a panel with tenants.
     * @param  Closure(Request): Response  $next
     */
    public function as(Program $program, Server $server, Request $request, ?string $tenant, Closure $next): Response
    {
        return (new Origin(ActivityOriginKind::from($server->value), $program->name, $program->token))->during(fn (): Response => $this->serve($program, $request, $tenant, $next));
    }

    /** @param Closure(Request): Response $next */
    private function serve(Program $program, Request $request, ?string $tenant, Closure $next): Response
    {
        $guard = Auth::guard($this->panel->guard);
        $before = $guard->hasUser() ? $guard->user() : null;
        $guard->setUser($program->user);
        $request->attributes->set(Program::class, $program);
        try {
            $this->admit($program, $tenant);
            $response = $next($request);
        } catch (AuthorizationException $denied) {
            $this->tell($request, $program->user);

            throw $denied;
        } finally {
            // A long-lived worker keeps the guard for the next request.
            $before === null ? Auth::forgetGuards() : $guard->setUser($before);
        }
        if ($response->getStatusCode() === Response::HTTP_FORBIDDEN) {
            $this->tell($request, $program->user);
        }

        return $response;
    }

    public static function of(Request $request): Program
    {
        $program = $request->attributes->get(Program::class);

        return $program instanceof Program ? $program : abort(Response::HTTP_UNAUTHORIZED);
    }

    private function admit(Program $program, ?string $tenant): void
    {
        if (! $this->access->admits($program->user) || $this->verification->holds($program->user)) {
            throw new AuthorizationException('The panel doesn\'t admit the token\'s user.');
        }
        if ($this->panel->tenant === null) {
            return;
        }
        if ($tenant === null) {
            throw new AuthorizationException('Call the server under one of your tenants, whose URL your profile shows.');
        }
        // Another's tenant, one that the token leaves out and one that doesn't exist look the same.
        $found = app(Membership::class)->find($program->user, $tenant);
        abort_unless($found !== null && $program->grant->worksIn($found), Response::HTTP_NOT_FOUND);
        $this->tenant->set($found);
    }

    private function tell(Request $request, Authenticatable $user): void
    {
        Dispatch::event(AuthorizationDenied::of($this->panel, $user, $request));
    }
}
