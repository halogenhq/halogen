<?php

declare(strict_types=1);

namespace Halogen\Stores;

/**
 * A store that tells a record that is gone from one that the user may not see, for which `find()` answers the same. The
 * activity log shows the entries of a deleted record only where the store does.
 */
interface ChecksExistence
{
    /** Whether the store holds the record, whoever may see it. */
    public function exists(string $key): bool;
}
