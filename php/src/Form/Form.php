<?php

declare(strict_types=1);

namespace Halogen\Form;

final readonly class Form
{
    /** @param list<Field> $fields */
    private function __construct(public array $fields) {}

    /** @param list<Field> $fields */
    public static function make(array $fields): self
    {
        return new self($fields);
    }
}
