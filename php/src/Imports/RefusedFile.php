<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Http\Catalog;
use Illuminate\Validation\ValidationException;

/** @internal */
final class RefusedFile
{
    /** @param array<string, int> $replace */
    public static function because(string $reason, array $replace = []): ValidationException
    {
        return ValidationException::withMessages(['file' => Catalog::current()->message("imports.file.{$reason}", $replace)]);
    }
}
