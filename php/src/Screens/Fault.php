<?php

declare(strict_types=1);

namespace Halogen\Screens;

use JsonSerializable;

/**
 * What keeps a screen from its viewer, under the path of what it names, such as `parts[1].date`.
 *
 * @internal
 */
final readonly class Fault implements JsonSerializable
{
    public function __construct(public string $path, public string $message) {}

    /** @return array{path: string, message: string} */
    public function jsonSerialize(): array
    {
        return ['path' => $this->path, 'message' => $this->message];
    }
}
