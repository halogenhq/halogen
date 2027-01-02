<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** @internal */
trait StatesOnRecord
{
    /**
     * The color of the record's value, or null for the entry's own.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): (Color|CustomColor|null)  $color
     */
    public function colorUsing(Closure $color): static
    {
        $this->colorOnRecord = $color;

        return $this;
    }

    /**
     * The icon of the record's value, or null for the entry's own. An infolist's entry alone takes it.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): (Icon|CustomIcon|null)  $icon
     */
    public function iconUsing(Closure $icon): static
    {
        $this->iconOnRecord = $icon;

        return $this;
    }
}
