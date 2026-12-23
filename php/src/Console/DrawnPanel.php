<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Renderer;
use Halogen\RendererBundle;

/**
 * A panel with pages, whose renderer a generator writes for.
 *
 * @internal
 */
final readonly class DrawnPanel
{
    /** @param class-string<Renderer> $rendererClass */
    public function __construct(public string $id, public RendererBundle $renderer, public string $rendererClass) {}
}
