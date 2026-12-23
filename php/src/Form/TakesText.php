<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
trait TakesText
{
    use TakesNull;

    private ?int $maxLength = null;

    public function maxLength(int $length): static
    {
        $this->maxLength = $length;

        return $this;
    }
}
