<?php

declare(strict_types=1);

namespace Halogen\Table;

/** @internal */
enum Pagination
{
    case Numbered;
    case Simple;
    case Cursor;
    /** Cursor pages, each of which joins those above it. */
    case Scroll;
    /** One page. */
    case None;

    public function isByCursor(): bool
    {
        return $this === self::Cursor || $this === self::Scroll;
    }
}
