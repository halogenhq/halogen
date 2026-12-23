<?php

declare(strict_types=1);

namespace App\Admin\Filters;

use Halogen\Action\Input;

/** Posts that read in at least `min` and at most `max` minutes. */
final readonly class ReadingTime implements Input
{
    public function __construct(public ?int $min = null, public ?int $max = null) {}
}
