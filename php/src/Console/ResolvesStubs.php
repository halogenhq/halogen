<?php

declare(strict_types=1);

namespace Halogen\Console;

/** @internal */
trait ResolvesStubs
{
    /** The application's own copy, which `vendor:publish --tag=halogen-stubs` writes, or the package's. */
    private function stubPath(string $name): string
    {
        $published = $this->laravel->basePath("stubs/halogen/{$name}.stub");

        return is_file($published) ? $published : dirname(__DIR__, 2)."/stubs/{$name}.stub";
    }
}
