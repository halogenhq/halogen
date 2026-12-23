<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Illuminate\Database\Eloquent\Model;

/**
 * What a store needs for a record's pages and actions.
 *
 * @template-covariant TRecord of Model
 */
interface FindsRecords
{
    /**
     * The record as the user may see it, or null for none, which answers 404. The key comes from the URL, so check it before
     * it names a file or a path.
     *
     * @return TRecord|null
     */
    public function find(string $key): ?Model;
}
