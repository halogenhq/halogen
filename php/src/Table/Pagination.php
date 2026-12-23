<?php

declare(strict_types=1);

namespace Halogen\Table;

/** @internal */
enum Pagination
{
    case Numbered;
    case Simple;
    case Cursor;
}
