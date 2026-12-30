<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\Schema\SummaryKind;

/** A column's least and greatest value. */
final class Range extends Summarizer
{
    public static function make(): self
    {
        return new self;
    }

    /** @internal */
    public function kind(): SummaryKind
    {
        return SummaryKind::Range;
    }

    /** @internal */
    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number, ValueKind::Date];
    }
}
