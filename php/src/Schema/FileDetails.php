<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FileDetails extends WireObject
{
    public function __construct(
        public string $name,
        public string|Absent $downloadUrl = Absent::Property,
        public int|Absent $expiresAt = Absent::Property,
        public int|Absent $size = Absent::Property,
        public string|Absent $type = Absent::Property,
        public string|Absent $url = Absent::Property,
        public FileViewer|Absent $viewer = Absent::Property,
    ) {}
}
