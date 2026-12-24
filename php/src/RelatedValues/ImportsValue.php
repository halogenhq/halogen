<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

/**
 * A related value that an import reads from a cell.
 *
 * @template TValue
 */
interface ImportsValue
{
    /**
     * The value of a cell that isn't blank. A `ValidationException` fails the row.
     *
     * @return TValue
     */
    public function import(string $cell, Check $check): mixed;
}
