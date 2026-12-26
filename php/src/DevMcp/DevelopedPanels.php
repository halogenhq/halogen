<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Closure;
use Halogen\Doctor\Checkup;
use Halogen\Eloquent\Conditions;
use Halogen\Form\Field;
use Halogen\Http\PanelAccess;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\PanelServices;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\EloquentUserProvider;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Auth;

/**
 * The application's panels, each read as a request to it would.
 *
 * @internal
 */
final readonly class DevelopedPanels
{
    public function __construct(private Application $app, private Panels $panels) {}

    /** @return list<array<string, mixed>> */
    public function list(): array
    {
        return array_map(fn (PanelDefinition $panel): array => $this->in($panel, fn (): array => $this->app->make(DevelopedPanel::class)->summary()), $this->panels->all());
    }

    /** @return array<string, mixed> */
    public function checkup(): array
    {
        $this->app->forgetScopedInstances();

        return $this->app->make(Checkup::class)->reports();
    }

    /** @return array<string, mixed> */
    public function describe(string $id, string $slug): array
    {
        return $this->in($this->panel($id), function () use ($slug): array {
            // The services made here hold the access that no policy limits.
            PanelServices::forget($this->app);
            $this->app->instance(ResourceAccess::class, ResourceAccess::open($this->app->make(Gate::class)));
            try {
                return $this->app->make(DevelopedPanel::class)->describe($slug);
            } finally {
                PanelServices::forget($this->app);
            }
        });
    }

    /** @return array<string, mixed> */
    public function pageSchema(string $id, string $slug, string $page, string $key): array
    {
        $panel = $this->panel($id);

        return $this->in($panel, function () use ($panel, $slug, $page, $key): array {
            $developed = $this->app->make(DevelopedPanel::class);
            $pages = $developed->pages($developed->resource($slug));
            if (! in_array($page, $pages, true)) {
                throw new Refusal("The resource `{$slug}` has no `{$page}` page. Its pages: ".implode(', ', $pages).'.');
            }
            $this->enter($panel, $key);
            // The resources are the user's own, as a request makes them.
            PanelServices::forget($this->app);

            return $this->app->make(DevelopedPanel::class)->pageSchema($slug, $page, $key);
        });
    }

    private function panel(string $id): PanelDefinition
    {
        $panels = $this->panels->all();

        return array_find($panels, fn (PanelDefinition $panel): bool => $panel->id === $id)
            ?? throw new Refusal("The application has no panel `{$id}`. Its panels: ".implode(', ', array_map(fn (PanelDefinition $panel): string => $panel->id, $panels)).'.');
    }

    private function enter(PanelDefinition $panel, string $key): void
    {
        $user = $this->user($panel, $key) ?? throw new Refusal("The panel `{$panel->id}` has no user with the key `{$key}`.");
        Auth::guard($panel->guard)->setUser($user);
        if ($this->app->make(PanelAccess::class)->inspect($user)->denied()) {
            throw new Refusal("The panel `{$panel->id}` doesn't let the user `{$key}` in.");
        }
        if ($panel->tenant !== null) {
            $tenant = $this->app->make(Membership::class)->home($user) ?? throw new Refusal("The user `{$key}` has no tenant in the panel `{$panel->id}`.");
            $this->app->make(CurrentTenant::class)->set($tenant);
        }
    }

    private function user(PanelDefinition $panel, string $key): ?Authenticatable
    {
        $provider = Auth::createUserProvider(config()->string("auth.guards.{$panel->guard}.provider"));
        if ($provider instanceof EloquentUserProvider) {
            $user = $provider->createModel();
            // PostgreSQL fails on a key that the column can't hold.
            if (! Conditions::takesKey($user, $user->getAuthIdentifierName(), $key)) {
                return null;
            }
        }

        return $provider?->retrieveById($key);
    }

    /**
     * In the panel's own locale, since its `localeUsing()` reads a request.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    private function in(PanelDefinition $panel, Closure $run): mixed
    {
        // Each call reads what the application holds then, as each request does.
        $this->app->forgetScopedInstances();

        return $this->app->make(PanelSession::class)->within($panel, $panel->languages->locale ?? config()->string('app.locale'), fn (): mixed => Field::withholdingDefaults($run));
    }
}
