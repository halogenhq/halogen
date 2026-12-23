<?php

declare(strict_types=1);

namespace Halogen\Table;

use Brick\Math\BigDecimal;
use Brick\Math\RoundingMode;

/** @internal */
final class DecimalAverage
{
    // Exact, where a float loses the digits of a large sum, and rounded as the databases round.
    public static function of(string $sum, int $count): string
    {
        $sum = BigDecimal::of($sum);

        return (string) $sum->dividedBy($count, $sum->getScale(), RoundingMode::HalfUp);
    }
}
