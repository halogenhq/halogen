<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
trait TakesText
{
    private ?int $maxLength = null;

    private bool $isNullable = false;

    public function maxLength(int $length): static
    {
        $this->maxLength = $length;

        return $this;
    }

    /** Writes null for a blank value, where the column takes it. A text column holds an empty text otherwise. */
    public function nullable(): static
    {
        $this->isNullable = true;

        return $this;
    }
}
