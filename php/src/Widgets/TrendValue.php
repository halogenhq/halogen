<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use Halogen\Schema\Interval;

/** The figure of one bucket of a trend, zero where no row falls in it. */
final readonly class TrendValue
{
    /**
     * @param  bool  $isPartial  Whether the bucket is still filling.
     * @param  ListUrl<*>|null  $url  The records behind it.
     */
    public function __construct(
        public CarbonImmutable $start,
        public Interval $interval,
        public int|float $value,
        public bool $isPartial = false,
        public ?ListUrl $url = null,
    ) {}

    /** As a chart's label, which the browser writes in the user's language. */
    public function label(): string
    {
        return match ($this->interval) {
            Interval::Minute, Interval::Hour => $this->start->utc()->format('Y-m-d\TH:i:s\Z'),
            default => $this->start->format('Y-m-d'),
        };
    }
}
