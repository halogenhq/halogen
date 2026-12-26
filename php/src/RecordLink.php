<?php

declare(strict_types=1);

namespace Halogen;

/** A record of another resource as the panel names it to its user, which `RecordLinks` gives. */
final readonly class RecordLink
{
    /**
     * @param  string  $title  The record's title, or its route key without one.
     * @param  string  $modelLabel  The name of one record of its resource, as in "blog post".
     * @param  string|null  $url  Of its edit page, or else of its View page, where the user may open one.
     */
    public function __construct(public string $title, public string $modelLabel, public ?string $url) {}
}
