<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Form extends WireObject
{
    /**
     * @param  Map<int>  $columns
     * @param  list<Component>  $components
     * @param  list<SaveButton>|Absent  $saveButtons
     */
    public function __construct(
        public Map $columns,
        public array $components,
        public FormLocales|Absent $locales = Absent::Property,
        public bool|Absent $locked = Absent::Property,
        public Width|Absent $maxWidth = Absent::Property,
        public array|Absent $saveButtons = Absent::Property,
        public bool|Absent $tableOfContents = Absent::Property,
    ) {}
}
