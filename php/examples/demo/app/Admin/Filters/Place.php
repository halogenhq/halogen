<?php

declare(strict_types=1);

namespace App\Admin\Filters;

use Halogen\Action\Input;

final readonly class Place implements Input
{
    public function __construct(public float $lat, public float $lng) {}
}
