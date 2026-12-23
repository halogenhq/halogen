<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
trait HoldsComponents
{
    /** @var list<Field|FormComponent> */
    private array $components = [];

    /** @param list<Field|FormComponent> $components */
    public function schema(array $components): static
    {
        $this->components = $components;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<Field|FormComponent>
     */
    public function components(): array
    {
        return $this->components;
    }
}
