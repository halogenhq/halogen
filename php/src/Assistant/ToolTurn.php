<?php

declare(strict_types=1);

namespace Halogen\Assistant;

/**
 * A call of the model's, as it goes back to the provider.
 *
 * @internal
 */
final readonly class ToolTurn
{
    /** @param array<string, mixed> $arguments */
    public function __construct(public string $id, public string $name, public array $arguments) {}
}
