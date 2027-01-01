<?php

declare(strict_types=1);

namespace Halogen\Files;

/** A file that a `loaded()` file entry lists: its path on the entry's disk, and the name that it shows and downloads under. */
final readonly class EntryFile
{
    public function __construct(public string $path, public ?string $name = null) {}
}
