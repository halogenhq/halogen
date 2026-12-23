<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use InvalidArgumentException;

/** The span up to the current moment, in UTC, that a stat covers and compares with the one before it. */
final readonly class StatRange
{
    private function __construct(public string $value) {}

    public static function days(int $days): self
    {
        return self::of("{$days}d");
    }

    public static function monthToDate(): self
    {
        return new self('mtd');
    }

    public static function yearToDate(): self
    {
        return new self('ytd');
    }

    /** @internal As the contract spells it. */
    public static function of(string $value): self
    {
        return preg_match('/^([1-9][0-9]*d|mtd|ytd)$/D', $value) === 1
            ? new self($value)
            : throw new InvalidArgumentException("[{$value}] is no range of a stat, which covers one day or more.");
    }

    /**
     * @internal From its first moment to the one after its last.
     *
     * @return array{CarbonImmutable, CarbonImmutable}
     */
    public function current(CarbonImmutable $now): array
    {
        return [$this->start($now->utc()), $now->utc()];
    }

    /**
     * @internal
     *
     * @return array{CarbonImmutable, CarbonImmutable}
     */
    public function previous(CarbonImmutable $now): array
    {
        $end = match ($this->value) {
            'mtd' => $now->utc()->subMonthNoOverflow(),
            'ytd' => $now->utc()->subYearNoOverflow(),
            default => $now->utc()->subDays((int) $this->value),
        };

        return [$this->start($end), $end];
    }

    /** @internal How many each span covers, or how many the month or the year has had. */
    public function length(CarbonImmutable $now): int
    {
        return match ($this->value) {
            'mtd' => $now->utc()->day,
            'ytd' => $now->utc()->dayOfYear,
            default => (int) $this->value,
        };
    }

    private function start(CarbonImmutable $end): CarbonImmutable
    {
        return match ($this->value) {
            'mtd' => $end->startOfMonth(),
            'ytd' => $end->startOfYear(),
            default => $end->subDays((int) $this->value),
        };
    }
}
