<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\Schema\SummaryKind;

/** The sum of a column's numbers, which is 0 without any. */
final class Sum extends Summarizer
{
    public static function make(): self
    {
        return new self;
    }

    /** @internal */
    public function kind(): SummaryKind
    {
        return SummaryKind::Sum;
    }

    /** @internal */
    public function accepts(): array
    {
        return [ValueKind::Number];
    }
}
