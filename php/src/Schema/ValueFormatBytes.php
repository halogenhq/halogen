<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ValueFormatBytes extends WireObject implements ValueFormat
{
    protected const array TAGS = ['type' => 'bytes'];
}
