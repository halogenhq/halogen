<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Illuminate\Database\Eloquent\Model;

/**
 * A related value that a checkbox list chooses from. A save refuses what is no option, and a disabled one that the record
 * doesn't hold.
 *
 * @template TModel of Model
 */
interface OffersOptions
{
    /** @param TModel|null $record Null for a new one. */
    public function options(?Model $record): Options;
}
