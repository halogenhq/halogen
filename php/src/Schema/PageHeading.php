<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class PageHeading extends WireObject
{
    public function __construct(
        public string|Absent $breadcrumb = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public string|Absent $subheading = Absent::Property,
        public string|Absent $title = Absent::Property,
    ) {}
}
