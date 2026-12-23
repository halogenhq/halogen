<?php

declare(strict_types=1);

namespace Halogen\Export;

/**
 * What the dialog of an export sends.
 *
 * @internal
 */
final readonly class Selection
{
    /**
     * @param  string  $query  The query string of the page that shows the list.
     * @param  list<string>|null  $columns  Null for those that the dialog starts with.
     * @param  list<string>|null  $keys  The route keys of the ticked records, or null for all that the list's query matches.
     * @param  list<string>  $except  Of those, the ones that the user unticked.
     * @param  array<string, mixed>  $options
     */
    public function __construct(
        public string $query,
        public ?array $columns,
        public ?string $format,
        public ?array $keys,
        public array $except,
        public array $options,
    ) {}
}
