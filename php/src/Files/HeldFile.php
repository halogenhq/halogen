<?php

declare(strict_types=1);

namespace Halogen\Files;

/**
 * A file that a record holds, with the name that the record keeps of it.
 *
 * @internal
 */
final readonly class HeldFile
{
    public function __construct(public FileStorage $storage, public string $path, public ?string $name) {}
}
