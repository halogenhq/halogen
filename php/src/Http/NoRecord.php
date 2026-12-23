<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Database\Eloquent\Model;

/**
 * Stands for the model of what runs over none, such as a page.
 *
 * @internal
 */
final class NoRecord extends Model
{
    /**
     * What a page mounted, to what reads the files of a record.
     *
     * @param  array<string, mixed>  $values
     */
    public static function holding(array $values): self
    {
        $record = new self;
        $record->setRawAttributes($values);
        $record->exists = true;

        return $record;
    }
}
