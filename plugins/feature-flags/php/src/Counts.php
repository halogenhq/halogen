<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

/** How many of a flag's stored values are on, off or something else. */
final readonly class Counts
{
    public function __construct(public int $on = 0, public int $off = 0, public int $other = 0) {}

    public function of(?FlagState $state): int
    {
        return match ($state) {
            FlagState::On => $this->on,
            FlagState::Off => $this->off,
            FlagState::Other => $this->other,
            default => $this->on + $this->off + $this->other,
        };
    }
}
