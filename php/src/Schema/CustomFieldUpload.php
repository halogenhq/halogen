<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CustomFieldUpload extends WireObject
{
    /** @param  list<string>|Absent  $acceptedFileTypes */
    public function __construct(
        public array|Absent $acceptedFileTypes = Absent::Property,
        public bool|Absent $image = Absent::Property,
        public int|Absent $maxSize = Absent::Property,
        public int|Absent $minSize = Absent::Property,
    ) {}
}
