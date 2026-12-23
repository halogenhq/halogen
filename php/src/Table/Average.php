<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\Schema\SummaryKind;

/** The average of a column's numbers. */
final class Average extends Summarizer
{
    public static function make(): self
    {
        return new self;
    }

    public function kind(): SummaryKind
    {
        return SummaryKind::Average;
    }

    public function accepts(): array
    {
        return [ValueKind::Number];
    }
}
