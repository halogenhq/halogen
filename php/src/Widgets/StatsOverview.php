<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Icons\IconDrawings;
use Halogen\Schema\Absent;
use Halogen\Schema\StatsOverview as Schema;

/** What a `StatsOverviewWidget` shows. */
final class StatsOverview
{
    private ?EmptyState $emptyState = null;

    /** @param list<Stat<*>> $stats */
    private function __construct(private readonly array $stats) {}

    /** @param list<Stat<*>> $stats */
    public static function make(array $stats): self
    {
        return new self($stats);
    }

    public function emptyState(EmptyState $emptyState): self
    {
        $this->emptyState = $emptyState;

        return $this;
    }

    /** @internal */
    public function toSchema(?string $range = null): Schema
    {
        $stats = array_map(fn (Stat $stat) => $stat->toSchema($range), $this->stats);
        $emptyState = $this->emptyState?->toSchema();

        return new Schema($stats, $emptyState ?? Absent::Property, IconDrawings::in($stats, $emptyState) ?? Absent::Property);
    }
}
