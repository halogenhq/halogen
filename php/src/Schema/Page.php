<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Page extends WireObject
{
    protected const array TAGS = ['v' => 1];

    /** @param  list<ActionItem>|Absent  $headerActions */
    public function __construct(
        public Form $form,
        public string $slug,
        public string $title,
        public array|Absent $headerActions = Absent::Property,
        public Width|Absent $maxContentWidth = Absent::Property,
        public string|Absent $subheading = Absent::Property,
        public bool|Absent $submit = Absent::Property,
        public string|Absent $submitDenial = Absent::Property,
        public string|Absent $submitLabel = Absent::Property,
    ) {}
}
