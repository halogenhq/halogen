<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\Input;

final readonly class PlanInput implements Input
{
    public function __construct(
        public string $title,
        public bool $is_remote,
        public ?string $room = null,
        public ?string $link = null,
        public ?int $fee = null,
    ) {}
}
