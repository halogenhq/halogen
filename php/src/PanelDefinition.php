<?php

declare(strict_types=1);

namespace Halogen;

/**
 * What a panel's builder set, which its requests read.
 *
 * @internal
 */
final readonly class PanelDefinition
{
    /** @param string $path Without slashes around it, and empty at the root. */
    public function __construct(
        public string $id,
        public string $path,
        public ?string $brandName,
        public RendererBundle $renderer,
    ) {}

    public function url(string $path): string
    {
        return url("{$this->path}/{$path}");
    }
}
