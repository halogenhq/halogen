<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\Action\Input;

/** A tag's names, by language. */
final readonly class RenameTagInput implements Input
{
    /** @param array<string> $names */
    public function __construct(public array $names = []) {}
}
