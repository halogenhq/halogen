<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards\Faulty;

use Halogen\Action\Input;

final readonly class BrokenFilters implements Input
{
    public function __construct(public int $limit, public ?string $cover = null, public ?int $author_id = null) {}
}
