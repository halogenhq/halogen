<?php

declare(strict_types=1);

namespace Docs\Forms\Select;

use Halogen\Action\Input;

/** The address of the samples that show its label or its city alone. */
final readonly class Address implements Input
{
    public function __construct(public string $label = '', public string $city = '') {}
}
