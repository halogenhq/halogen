<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * What a block holds, by the number that Yjs writes it with.
 *
 * @internal
 */
enum Kind: int
{
    case Collected = 0;
    case Deleted = 1;
    case Json = 2;
    case Binary = 3;
    case Text = 4;
    case Embed = 5;
    case Format = 6;
    case Type = 7;
    case Any = 8;
    case Document = 9;
    case Skipped = 10;

    /** What was collected, or what the sender leaves out, has a length alone. */
    public function isPlaced(): bool
    {
        return $this !== self::Collected && $this !== self::Skipped;
    }
}
