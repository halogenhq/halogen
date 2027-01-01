<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Authorization\PolicyAbility;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Routing\Router;

/**
 * What the application adds to a panel beside its resources and pages.
 *
 * @internal
 */
final class PanelExtensions
{
    /** @var list<string> */
    public array $stylesheets = [];

    /** @var list<HookComponent> */
    public array $hooks = [];

    /** @var list<Closure(Router): mixed> */
    public array $routes = [];

    /** @var list<Closure(Router): mixed> */
    public array $authenticatedRoutes = [];

    /** @var list<Closure(Authenticatable, PolicyAbility): ?bool> */
    public array $authorizers = [];

    /** @var list<ResourcesUsing> */
    public array $additions = [];

    /** @var list<Closure(PanelInfo): void> */
    public array $boot = [];

    /** @var list<array{string, Closure(): int}> */
    public array $prune = [];
}
