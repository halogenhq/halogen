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

    /** @param class-string $class */
    private static function import(string $source, string $class): string
    {
        return str_contains($source, "use {$class};") ? $source : (string) preg_replace('/^use /m', "use {$class};\nuse ", $source, 1);
    }

    /** @param string $stub */
    protected function sortImports($stub): string
    {
        // Laravel's own sorts capitals first, which its Pint preset then changes.
        return (string) preg_replace_callback('/(?:^use [^;{]+;\n)+/m', function (array $found): string {
            $imports = explode("\n", trim($found[0]));
            usort($imports, strcasecmp(...));

            return implode("\n", $imports)."\n";
        }, $stub);
    }
}
