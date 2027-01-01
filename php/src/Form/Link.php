<?php

declare(strict_types=1);

namespace Halogen\Form;

/** @internal */
final readonly class Link
{
    /** @param array<string, mixed> $pivot What a write puts in each row of the join table. */
    public function __construct(public string $relation, public int $maxItems, public array $pivot = []) {}
}
