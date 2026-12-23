<?php

declare(strict_types=1);

namespace Halogen\Form;

/**
 * A field that may choose related records.
 *
 * @internal
 */
interface ChoosesRecords
{
    /**
     * The records that the field offers, or null where it chooses none.
     *
     * @param  ?string  $type  The morph name that the form holds, for the record of a polymorphic relation.
     */
    public function relatedRecords(?string $type = null): ?OfferedRecords;

    /** The many-to-many relation whose links the field holds, or null where a column holds its value. */
    public function link(): ?Link;
}
