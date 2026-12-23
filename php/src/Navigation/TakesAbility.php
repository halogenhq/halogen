<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Illuminate\Database\Eloquent\Model;

trait TakesAbility
{
    public private(set) ?string $ability = null;

    /** @var class-string<Model>|null */
    public private(set) ?string $abilityModel = null;

    /**
     * Shows the item to those whom the ability allows.
     *
     * @param  class-string<Model>|null  $model  The model whose policy to ask, where it isn't a gate's own ability.
     */
    public function visibleFor(string $ability, ?string $model = null): static
    {
        $this->ability = $ability;
        $this->abilityModel = $model;

        return $this;
    }
}
