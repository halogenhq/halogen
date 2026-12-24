<?php

declare(strict_types=1);

namespace Halogen\Table;

/** How a sort compares text. */
enum Collation
{
    /** Alphabetically, with upper and lower case together. */
    case CaseInsensitive;

    /** By code point, which puts upper case first. */
    case Binary;
}
