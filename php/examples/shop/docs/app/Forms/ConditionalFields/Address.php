<?php

declare(strict_types=1);

namespace Docs\Forms\ConditionalFields;

use Halogen\Action\Input;

/** The address of a sample that shows its street and its postal code. */
final readonly class Address implements Input
{
    public function __construct(public string $street, public ?string $postal_code = null) {}
}
