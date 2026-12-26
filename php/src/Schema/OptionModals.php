<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OptionModals extends WireObject
{
    public function __construct(
        public bool|Absent $createOptionForm = Absent::Property,
        public bool|Absent $editOptionForm = Absent::Property,
        public bool|Absent $tableSelect = Absent::Property,
    ) {}
}
