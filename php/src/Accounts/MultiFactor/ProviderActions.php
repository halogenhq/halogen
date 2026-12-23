<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Http\ActionSchema;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Schema\Action;

/**
 * What the profile offers for a provider of the application's own.
 *
 * @internal
 */
final readonly class ProviderActions
{
    public function __construct(private PanelResources $resources, private ResourceActions $actions, private ResourceAccess $access, private ActionSchema $schema) {}

    /** @return list<Action> Those that the user may run. */
    public function of(MultiFactorAuthenticationProvider $provider): array
    {
        $page = $this->resources->get($provider::class);
        $schemas = [];
        foreach ($this->actions->inLayout($page, $provider->actions())->all() as $action) {
            if (! $action->isVisible(null) || $action->isDisabled(null) || $this->access->answers($page, $action, null)->denied()) {
                continue;
            }
            $action->own()?->requiresPasswordConfirmation();
            $schemas[] = $this->schema->one($page, $action);
        }

        return $schemas;
    }
}
