<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
trait TakesNull
{
    private bool $isNullable = false;

    /** Writes null for a blank value, where the column takes it. */
    public function nullable(): static
    {
        $this->isNullable = true;

        return $this;
    }
}
