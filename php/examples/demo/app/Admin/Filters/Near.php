<?php

declare(strict_types=1);

namespace App\Admin\Filters;

use Halogen\Action\Input;

/** A pin on the map, and how far around it an organiser looks. */
final readonly class Near implements Input
{
    public function __construct(public float $latitude, public float $longitude, public int $km) {}
}
