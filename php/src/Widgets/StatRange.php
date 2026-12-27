<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use InvalidArgumentException;

/** The span up to the current moment that a stat covers and compares with the one before it. */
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

    public static function quarterToDate(): self
    {
        return new self('qtd');
    }

    public static function yearToDate(): self
    {
        return new self('ytd');
    }

    /** @internal As the contract spells it. */
    public static function of(string $value): self
    {
        return preg_match('/^([1-9][0-9]*d|mtd|qtd|ytd)$/D', $value) === 1
            ? new self($value)
            : throw new InvalidArgumentException("[{$value}] is no range of a stat, which covers one day or more.");
    }

    /**
     * @internal From its first moment to the one after its last. A month, a quarter and a year start in the time zone of $now.
     *
     * @return array{CarbonImmutable, CarbonImmutable}
     */
    public function current(CarbonImmutable $now): array
    {
        $end = $this->end($now);

        return [$this->start($end), $end];
    }

    /**
     * @internal
     *
     * @return array{CarbonImmutable, CarbonImmutable}
     */
    public function previous(CarbonImmutable $now): array
    {
        $end = match ($this->value) {
            'mtd' => $now->subMonthNoOverflow(),
            'qtd' => $now->subMonthsNoOverflow(3),
            'ytd' => $now->subYearNoOverflow(),
            default => $this->end($now)->subDays((int) $this->value),
        };

        return [$this->start($end), $end];
    }

    /** @internal How many each span covers, or how many the month, the quarter or the year has had. */
    public function length(CarbonImmutable $now): int
    {
        return match ($this->value) {
            'mtd' => $now->day,
            'qtd' => $now->dayOfYear - $now->startOfQuarter()->dayOfYear + 1,
            'ytd' => $now->dayOfYear,
            default => (int) $this->value,
        };
    }

    // A day of a range of days is 24 hours, which a change of the clocks would lengthen or shorten in another zone.
    private function end(CarbonImmutable $now): CarbonImmutable
    {
        return in_array($this->value, ['mtd', 'qtd', 'ytd'], true) ? $now : $now->utc();
    }

    private function start(CarbonImmutable $end): CarbonImmutable
    {
        return match ($this->value) {
            'mtd' => $end->startOfMonth(),
            'qtd' => $end->startOfQuarter(),
            'ytd' => $end->startOfYear(),
            default => $end->subDays((int) $this->value),
        };
    }
}
