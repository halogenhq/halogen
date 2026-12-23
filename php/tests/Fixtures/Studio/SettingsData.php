<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Models\Status;

final readonly class SettingsData implements Input
{
    public function __construct(
        public string $name,
        public ?string $tagline = null,
        public ?CarbonImmutable $opens_on = null,
        public Status $status = Status::Draft,
        public bool $is_open = true,
        public ?string $api_key = null,
        public ?int $fee = null,
    ) {}
}
