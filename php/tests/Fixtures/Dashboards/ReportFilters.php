<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use DateTimeInterface;
use Halogen\Action\Input;

final readonly class ReportFilters implements Input
{
    public function __construct(
        public ?DateTimeInterface $from = null,
        public ?DateTimeInterface $to = null,
        public ?int $author_id = null,
        public bool $featured = false,
        public ?string $fee = null,
        public ?int $limit = null,
    ) {}
}
