<?php

declare(strict_types=1);

namespace Halogen\Action;

/** A step of a run that did part of its work. */
final readonly class Step
{
    private function __construct(public string $label, public ?string $reason = null) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /** Why the step didn't finish. */
    public function reason(string $reason): self
    {
        return new self($this->label, $reason);
    }
}
