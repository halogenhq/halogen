<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Illuminate\Database\Eloquent\Model;

/**
 * What `assertStoreConforms()` runs a record store through, as the user of the test sees it.
 */
final readonly class StoreFixtures
{
    /**
     * @param  list<string>  $keys  Those of every record that the user sees, three at least.
     * @param  array{string, list<string>}|null  $search  A search, and the keys of the records that it finds.
     * @param  string|null  $sort  A column that two of the records at least hold the same value of, so that the store shows how it orders them.
     * @param  string|null  $outside  The key of a record that the user may not see.
     * @param  Model|null  $create  The record to create.
     * @param  array{string, Closure}|null  $update  The key of a record, and what changes it.
     */
    public function __construct(
        public array $keys,
        public ?array $search = null,
        public ?string $sort = null,
        public ?string $outside = null,
        public ?Model $create = null,
        public ?array $update = null,
    ) {}
}
