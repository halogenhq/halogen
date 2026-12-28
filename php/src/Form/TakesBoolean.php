<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\ValueKind;

/** @internal */
trait TakesBoolean
{
    private bool $isAccepted = false;

    private bool $isDeclined = false;

    /** What the create page starts with, which is off otherwise. */
    public function default(bool $value): static
    {
        return $this->setDefault($value);
    }

    public function accepted(): static
    {
        $this->isAccepted = true;

        return $this;
    }

    public function declined(): static
    {
        $this->isDeclined = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Boolean];
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['boolean:strict', ...($this->isAccepted ? ['accepted'] : []), ...($this->isDeclined ? ['declined'] : [])];
    }

    /** @internal */
    public function defaults(): array
    {
        return parent::defaults() + [$this->name() => false];
    }

    /** @internal */
    public function blank(): bool
    {
        return false;
    }

    /** @internal */
    public function problems(): array
    {
        return $this->isAccepted && $this->isDeclined ? ['asks for both on and off: keep `accepted()` or `declined()`.'] : [];
    }

    protected function read(string $text): ?bool
    {
        return filter_var($text, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE);
    }

    protected function hasDefault(): bool
    {
        return true;
    }
}
