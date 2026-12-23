<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\FormPage;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;

/** A panel saved a page's form. */
final readonly class PageSaved implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<FormPage<*>>  $page
     * @param  list<string>  $changed  The names of the fields whose values changed, without the values.
     */
    public function __construct(
        public string $panel,
        public string $page,
        public int|string|null $actor,
        public array $changed,
    ) {}
}
