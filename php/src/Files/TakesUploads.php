<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;

/**
 * A field whose files the browser uploads ahead of the save.
 *
 * @internal
 */
interface TakesUploads
{
    /** Whether the user may add one. */
    public function takesFiles(): bool;

    /**
     * The rules of each file, by its content.
     *
     * @return list<string|Closure>
     */
    public function fileRules(): array;
}
