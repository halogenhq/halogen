<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Halogen\Http\Answers;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;

/** The checks of the panel that serves the request, such as for a page that edits what a role may do. */
#[Scoped]
final class PanelAbilities
{
    /** @var list<PanelAbility>|null */
    private ?array $listed = null;

    /** @return list<PanelAbility> The panel's own, then those of each resource and of each page, once each. */
    public function all(): array
    {
        // A page takes this while the boot makes the panel's resources, so the request's application is read at each call.
        return $this->listed ??= app(AbilityList::class, [
            'panel' => app(PanelDefinition::class),
            'resources' => app(PanelResources::class)->everything(),
        ])->all();
    }

    /** What the panel answers the user. Null for a check that needs a record, and for one that the panel doesn't make. */
    public function allows(Authenticatable $user, PanelAbility $ability): ?bool
    {
        $listed = $ability->ability->takesRecord ? null : array_find($this->all(), fn (PanelAbility $one): bool => $one->is($ability));

        return $listed === null ? null : app(Answers::class)->inspect(...$listed->question(), user: $user)->allowed();
    }
}
