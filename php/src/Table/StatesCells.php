<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @internal */
trait StatesCells
{
    use LinksCells;

    /**
     * The color of each cell, or null for the column's own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Color|CustomColor|null)  $color
     */
    public function colorUsing(Closure $color): self
    {
        $this->cellColor = $color;

        return $this;
    }

    /**
     * The icon of each cell, or null for the column's own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Icon|CustomIcon|null)  $icon
     */
    public function iconUsing(Closure $icon): self
    {
        $this->cellIcon = $icon;

        return $this;
    }

    /**
     * What each cell shows on hover and focus, or null for the column's own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $tooltip
     */
    public function tooltipUsing(Closure $tooltip): self
    {
        $this->cellTooltip = $tooltip;

        return $this;
    }
}
