<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * How much of its form a page or a modal sends. A program, a cell and an import send the values that they name alone.
 *
 * @internal
 */
enum SentForm
{
    /** Every field, so that a required one that it leaves out is missing. */
    case Whole;

    /** A section of the edit page, which saves alone. */
    case Section;
}
