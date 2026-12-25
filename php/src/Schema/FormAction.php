<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormAction extends WireObject implements SectionHeaderAction
{
    protected const array SPREADS = ['action'];

    public function __construct(
        public Action $action,
        public FormTransform|Absent $transform = Absent::Property,
    ) {}
}
