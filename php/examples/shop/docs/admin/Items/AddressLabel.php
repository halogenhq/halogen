<?php

declare(strict_types=1);

namespace App\Admin\Items;

use Halogen\Action\Input;

/** The address of a sample that shows its label alone. */
final readonly class AddressLabel implements Input
{
    public function __construct(public string $label) {}
}
