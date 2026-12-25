<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnLayoutStack extends WireObject implements ColumnLayout
{
    protected const array TAGS = ['type' => 'stack'];

    /** @param  list<ColumnLayout>  $components */
    public function __construct(
        public array $components,
        public Alignment|Absent $alignment = Absent::Property,
    ) {}
}
