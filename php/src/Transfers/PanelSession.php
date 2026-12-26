<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\CurrentPanel;
use Halogen\Http\Answers;
use Halogen\Http\NestedResources;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Relations\ManagerAccess;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\Tenant;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Traits\Localizable;

/**
 * What the panel's middleware sets up for a request, for a job of the user's.
 *
 * @internal
 */
final readonly class PanelSession
{
    use Localizable;

    public function __construct(private Application $app, private Panels $panels, private CurrentTenant $tenant, private Answers $answers) {}

    /**
     * Runs a job of the user's once the panel, the tenant, the parent of nested records and the owner of related ones still
     * admit them. No job has the browser that passed the second factor, so one that the panel requires has to be set up.
     *
     * @template TResult
     *
     * @param  Closure(\Halogen\Resource<Model>, Authenticatable): TResult  $run
     * @return TResult
     *
     * @throws AuthorizationException
     */
    public function resume(Origin $at, Closure $run): mixed
    {
        return $this->asUser($at, function (Authenticatable $user) use ($at, $run): mixed {
            $this->app->make(PanelAccess::class)->inspect($user)->authorize();
            if ($this->app->make(EmailVerification::class)->holds($user) || $this->app->make(SecondFactors::class)->awaitsSetUp($user)) {
                throw new AuthorizationException;
            }
            if ($at->tenant !== null) {
                $this->tenant->set($this->app->make(Membership::class)->find($user, $at->tenant) ?? throw new AuthorizationException);
            }
            $resources = $this->app->make(PanelResources::class);
            $resource = $resources->get($at->lens === null ? $at->resource : PanelResources::lensName($at->resource, $at->lens));
            if ($at->parent !== null) {
                $resource = $this->app->make(NestedResources::class)->under($resource, $at->parent);
            }
            if ($at->relation !== null && $at->owner !== null) {
                $resource = $this->app->make(ManagerAccess::class)->offering($resources->bind($resource), $at->owner, $at->relation, fn (): bool => true);
            }

            return $run($resource, $user);
        });
    }

    /**
     * @template TResult
     *
     * @param  Closure(Authenticatable): TResult  $run
     * @return TResult
     *
     * @throws AuthorizationException Where the user is gone.
     */
    public function asUser(Origin $at, Closure $run): mixed
    {
        $panel = $this->panels->get($at->panel);

        return $this->within($panel, $at->locale, function () use ($panel, $at, $run): mixed {
            $user = Auth::createUserProvider(config()->string("auth.guards.{$panel->guard}.provider"))?->retrieveById($at->user) ?? throw new AuthorizationException;
            Auth::guard($panel->guard)->setUser($user);

            return $run($user);
        });
    }

    /**
     * Runs in the panel with no user and no tenant, until it sets them.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function within(PanelDefinition $panel, string $locale, Closure $run): mixed
    {
        $guard = Auth::getDefaultDriver();
        Auth::shouldUse($panel->guard);
        $own = Auth::guard($panel->guard);
        $member = $own->hasUser() ? $own->user() : null;
        try {
            return $this->under($panel, null, fn () => $this->withLocale($locale, $run));
        } finally {
            // A worker runs the next job in the same application, and the `sync` connection the rest of the request.
            $member === null ? Auth::forgetGuards() : $own->setUser($member);
            Auth::shouldUse($guard);
        }
    }

    /**
     * Runs code of the same user in the panel and under the tenant, and leaves both as they were.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function under(PanelDefinition $panel, (Model&Tenant)|null $tenant, Closure $run): mixed
    {
        $before = $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null;
        $member = $this->tenant->get();
        $this->app->instance(PanelDefinition::class, $panel);
        CurrentPanel::carry($panel->id);
        $this->tenant->set($tenant);
        // A policy may answer by the tenant.
        $this->answers->begin(isRead: false);
        $this->app->forgetInstance(PanelResources::class);
        try {
            return $run();
        } finally {
            $this->tenant->set($member);
            CurrentPanel::carry($before?->id);
            $this->answers->begin(isRead: false);
            $before === null ? $this->app->forgetInstance(PanelDefinition::class) : $this->app->instance(PanelDefinition::class, $before);
            $this->app->forgetInstance(PanelResources::class);
        }
    }
}
