<?php

declare(strict_types=1);

namespace Halogen\Export;

/** A column of the file that a format writes. */
final readonly class ExportedColumn
{
    /**
     * @param  string  $name  The same in every language, as `title` or `tags__name`.
     * @param  string  $label  In the user's language.
     */
    public function __construct(public string $name, public string $label) {}
}
