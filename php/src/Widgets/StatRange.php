<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use InvalidArgumentException;

/**
 * What a stat's range covers up to a moment, and the span before it, each from its first moment to the one after its last.
 *
 * @internal
 */
final readonly class StatRange
{
    private CarbonImmutable $now;

    public function __construct(private string $range, CarbonImmutable $now)
    {
        if (preg_match('/^([1-9][0-9]*d|mtd|ytd)$/D', $range) !== 1) {
            throw new InvalidArgumentException("[{$range}] is no range. Give `30d`, `mtd` or `ytd`.");
        }
        $this->now = $now->utc();
    }

    /** @return array{CarbonImmutable, CarbonImmutable} */
    public function current(): array
    {
        return [$this->start($this->now), $this->now];
    }

    /** @return array{CarbonImmutable, CarbonImmutable} */
    public function previous(): array
    {
        $end = match ($this->range) {
            'mtd' => $this->now->subMonthNoOverflow(),
            'ytd' => $this->now->subYearNoOverflow(),
            default => $this->now->subDays($this->days()),
        };

        return [$this->start($end), $end];
    }

    public function days(): int
    {
        return match ($this->range) {
            'mtd' => $this->now->day,
            'ytd' => $this->now->dayOfYear,
            default => (int) $this->range,
        };
    }

    private function start(CarbonImmutable $end): CarbonImmutable
    {
        return match ($this->range) {
            'mtd' => $end->startOfMonth(),
            'ytd' => $end->startOfYear(),
            default => $end->subDays($this->days()),
        };
    }
}
