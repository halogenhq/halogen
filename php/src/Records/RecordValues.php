<?php

declare(strict_types=1);

namespace Halogen\Records;

/** A record as the panel shows it to one user. */
final readonly class RecordValues
{
    /**
     * @internal
     *
     * @param  string  $key  Its route key.
     * @param  array<string, mixed>  $attributes  By name: the list's columns, or the View page's entries and else the form's fields.
     * @param  int|string|null  $version  What a write carries so that it never overwrites another's. Null where the resource checks none.
     */
    public function __construct(public string $key, public string $title, public array $attributes, public int|string|null $version) {}
}
