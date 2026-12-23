<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Support\Name;

/** @internal */
trait TakesKey
{
    private ?string $key = null;

    /** What the page's URL calls it. Its label in kebab case unless set, so set one where the label follows the user's language. */
    public function key(string $key): static
    {
        $this->key = $key;

        return $this;
    }

    /** @internal */
    public function resolvedKey(): string
    {
        return $this->key ?? (new Name($this->label))->id();
    }
}
