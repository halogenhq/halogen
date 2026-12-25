<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ValueFormatMoment extends WireObject implements ValueFormat
{
    protected const array TAGS = ['type' => 'moment'];

    public function __construct(public DateFormat $format) {}
}
