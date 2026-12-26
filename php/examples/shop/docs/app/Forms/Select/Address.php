<?php

declare(strict_types=1);

namespace Docs\Forms\Select;

use Halogen\Action\Input;

/** The address of a sample that shows its label alone. */
final readonly class Address implements Input
{
    public function __construct(public string $label) {}
}
