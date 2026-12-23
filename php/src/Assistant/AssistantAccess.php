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
        $assistant = $this->panel->assistant;

        return $assistant !== null
            && ! $this->impersonation->isActive($request)
            && ($this->panel->tenant === null || $this->tenant->get() !== null)
            && ($assistant->ability === null || $this->answers->inspect($assistant->ability)->allowed())
            && $this->model($user) !== null;
    }

    public function model(Authenticatable $user): ?Model
    {
        $assistant = $this->panel->assistant;
        $provider = $assistant === null ? null : $this->providers->of($assistant, $user);

        return $assistant === null || $provider === null || Model::problem($provider) !== null ? null : new Model($provider, $assistant->model, $this->events);
    }
}
