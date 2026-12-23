<?php

declare(strict_types=1);

namespace Halogen\Action;

/**
 * What the modal of an attach or an associate takes.
 *
 * @internal
 */
final readonly class LinkInput implements Input
{
    /** @param list<string> $records */
    public function __construct(public array $records) {}
}
