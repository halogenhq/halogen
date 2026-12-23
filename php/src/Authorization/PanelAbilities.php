<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Halogen\Http\Answers;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;

/** The checks of the panel that serves the request, such as for a page that edits what a role may do. */
#[Scoped]
final class PanelAbilities
{
    /** @var list<PanelAbility>|null */
    private ?array $listed = null;

    /** @internal A page takes this while the panel's resources are made, so it reads them later. */
    public function __construct(private readonly Container $container) {}

    /** @return list<PanelAbility> The panel's own, then those of each resource and of each page, once each. */
    public function all(): array
    {
        return $this->listed ??= $this->container->make(AbilityList::class, [
            'panel' => $this->container->make(PanelDefinition::class),
            'resources' => $this->container->make(PanelResources::class)->everything(),
        ])->all();
    }

    /** What the panel answers the user. Null for a check that needs a record, and for one that the panel doesn't make. */
    public function allows(Authenticatable $user, PanelAbility $ability): ?bool
    {
        $listed = $ability->ability->takesRecord ? null : array_find($this->all(), fn (PanelAbility $one): bool => $one->is($ability));

        return $listed === null ? null : $this->container->make(Answers::class)->inspect(...$listed->question(), user: $user)->allowed();
    }
}
