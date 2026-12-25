<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ValueFormatDuration extends WireObject implements ValueFormat
{
    protected const array TAGS = ['type' => 'duration'];
}
