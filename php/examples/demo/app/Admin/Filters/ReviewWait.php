<?php

declare(strict_types=1);

namespace App\Admin\Filters;

use Halogen\Action\Input;

/** Posts that have waited for the reviewer for at least `days` days. */
final readonly class ReviewWait implements Input
{
    public function __construct(public ?int $reviewer_id = null, public ?int $days = null) {}
}
