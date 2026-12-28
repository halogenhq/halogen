<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Composer;
use Symfony\Component\Console\Output\OutputInterface;

/**
 * What PHPStan needs to check the columns that a resource names, which the installer sets up.
 *
 * @internal
 */
final readonly class Analysis
{
    private const string PACKAGE = 'larastan/larastan';

    private const string EXTENSION = 'vendor/halogen/halogen/extension.neon';

    private Composer $composer;

    public function __construct(private Application $app, private Filesystem $files)
    {
        $this->composer = $app->make('composer');
    }

    public function isInstalled(): bool
    {
        return $this->composer->hasPackage(self::PACKAGE);
    }

    /** Whether Composer installed it, whose output goes to the console. */
    public function install(OutputInterface $output): bool
    {
        return $this->composer->requirePackages([self::PACKAGE], dev: true, output: $output);
    }

    /** Whether PHPStan finds the extensions of the installed packages, Halogen's among them, by itself. */
    public function findsExtensions(): bool
    {
        return $this->composer->hasPackage('phpstan/extension-installer');
    }

    /** @return list<string> The files that PHPStan reads its settings from. */
    public function configurations(): array
    {
        $paths = array_map($this->app->basePath(...), ['phpstan.neon', 'phpstan.neon.dist', 'phpstan.dist.neon']);

        return array_values(array_filter($paths, $this->files->exists(...)));
    }

    /** @return list<string> What an application that runs PHPStan lacks to check a resource's columns with it. */
    public function advice(): array
    {
        return $this->configurations() === [] ? [] : $this->problems();
    }

    /** @return list<string> What keeps PHPStan from checking a resource's columns, each with its fix. */
    public function problems(): array
    {
        if (! $this->isInstalled()) {
            return ["PHPStan checks each column's name and type with Larastan: run `composer require --dev ".self::PACKAGE.'`.'];
        }
        $settings = implode("\n", array_map($this->files->get(...), $this->configurations()));
        $level = preg_match('/^\s*level:\s*(\d+)/m', $settings, $found) === 1 ? (int) $found[1] : null;

        return array_keys(array_filter([
            "PHPStan doesn't know the columns that a resource names: add `".self::EXTENSION.'` to its includes.' => ! $this->findsExtensions() && ! str_contains($settings, self::EXTENSION),
            "PHPStan runs at level {$level}, which doesn't check what a field is given: set `level: 5` or higher." => $level !== null && $level < 5,
            "PHPStan doesn't know a column's type from the model's casts: set `parseModelCastsMethod: true` in its parameters." => ! str_contains($settings, 'parseModelCastsMethod'),
        ]));
    }
}
