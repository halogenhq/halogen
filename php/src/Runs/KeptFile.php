<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Transfers\Origin;

/**
 * The file that an action's run made, on the panel's files disk.
 *
 * @internal
 */
final readonly class KeptFile
{
    /**
     * @param  string  $file  Its name on the disk, whose ULID says when the run made it.
     * @param  string|null  $record  The key of the resource's record that the run was on.
     */
    public function __construct(public Origin $origin, public string $file, public string $name, public bool $isOpenable, public ?string $record = null) {}

    public function id(): string
    {
        return explode('.', $this->file, 2)[0];
    }

    // Apart from the files of the list's exports, whose own route serves them.
    public function path(): string
    {
        return "{$this->origin->directory()}/actions/{$this->file}";
    }
}
