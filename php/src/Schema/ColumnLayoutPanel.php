<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnLayoutPanel extends WireObject implements ColumnLayout
{
    protected const array TAGS = ['type' => 'panel'];

    /** @param  list<ColumnLayout>  $components */
    public function __construct(
        public array $components,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
    ) {}
}
