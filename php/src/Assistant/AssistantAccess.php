<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Accounts\Impersonation;
use Halogen\Assistant\Model\Model;
use Halogen\Http\Answers;
use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Http\Request;

/**
 * Whom the assistant answers, and which model does.
 *
 * @internal
 */
final readonly class AssistantAccess
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private Impersonation $impersonation, private Answers $answers, private Dispatcher $events, private ProviderSource $providers) {}

    /** Whether the user talks to it here. Who acts as another reads none of their conversations. */
    public function admits(Request $request, Authenticatable $user): bool
    {
        return $this->opens($request) && $this->model($user) !== null;
    }

    /** Whether the user opens the saved screens, which stay while the provider is off. */
    public function opensScreens(Request $request): bool
    {
        return $this->panel->keepsScreens && $this->opens($request);
    }

    public function sharesScreens(): bool
    {
        $ability = $this->panel->assistant?->shareAbility;

        return $ability !== null && $this->answers->inspect($ability)->allowed();
    }

    /** The model for a job of the user's, which carries no request to ask whether they act as another. */
    public function modelOfJob(Authenticatable $user): ?Model
    {
        return $this->isOpen() ? $this->model($user) : null;
    }

    private function opens(Request $request): bool
    {
        return ! $this->impersonation->isActive($request) && $this->isOpen();
    }

    private function isOpen(): bool
    {
        $assistant = $this->panel->assistant;

        return $assistant !== null
            && ($this->panel->tenant === null || $this->tenant->get() !== null)
            && ($assistant->ability === null || $this->answers->inspect($assistant->ability)->allowed());
    }

    public function model(Authenticatable $user): ?Model
    {
        $assistant = $this->panel->assistant;
        $provider = $assistant === null ? null : $this->providers->of($assistant, $user);

        return $assistant === null || $provider === null || Model::problem($provider) !== null ? null : new Model($provider, $assistant->model, $this->events);
    }
}
