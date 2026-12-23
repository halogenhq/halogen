<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\MeetupKind;
use Carbon\CarbonImmutable;
use Halogen\Action\Input;

final readonly class ScheduleMeetupInput implements Input
{
    public function __construct(
        public string $title,
        public CarbonImmutable $starts_at,
        public ?CarbonImmutable $ends_at,
        public MeetupKind $kind = MeetupKind::Talk,
    ) {}
}
