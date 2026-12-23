<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;
use Halogen\Http\Catalog;
use Illuminate\Http\File;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Str;

/**
 * MIME types such as `image/*`, or extensions such as `pdf`, that a file's content must be of.
 *
 * @internal
 */
final readonly class AcceptedTypes
{
    /** @param list<string> $types */
    public function __construct(private array $types) {}

    public function __invoke(string $attribute, mixed $file, Closure $fail): void
    {
        assert($file instanceof File || $file instanceof UploadedFile);
        [$type, $extension] = [(string) $file->getMimeType(), $file->guessExtension() === 'jpeg' ? 'jpg' : $file->guessExtension()];
        $accepts = fn (string $accepted): bool => str_contains($accepted, '/')
            ? Str::is(strtolower($accepted), $type)
            : str_replace('jpeg', 'jpg', strtolower(ltrim($accepted, '.'))) === $extension;
        if (! array_any($this->types, $accepts)) {
            $fail(Catalog::current()->message('validation.mimes', ['values' => implode(', ', $this->types)]));
        }
    }
}
