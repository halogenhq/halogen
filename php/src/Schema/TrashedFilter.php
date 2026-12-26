<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TrashedFilter extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'TrashedFilter'];

    protected const array SPREADS = ['filterBase'];

    public function __construct(public FilterBase $filterBase) {}
}
