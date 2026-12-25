<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Console\Command;
use Illuminate\Contracts\Console\PromptsForMissingInput;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;

final class IconSetMakeCommand extends Command implements PromptsForMissingInput
{
    use WritesPackages;

    protected $signature = 'make:halogen-icon-set
    {name : The icon set, such as Phosphor}
    {--vendor= : Who publishes it, such as acme. Halogen\'s own has none}
    {--repository= : The URL of its repository}
    {--panel=admin : The ID of the panel whose renderer the tests draw with}';

    protected $description = 'Create an icon set to publish';

    public function __construct(private readonly Filesystem $files)
    {
        parent::__construct();
    }

    public function handle(): int
    {
        $given = $this->textArgument('name');
        $class = Str::finish(Str::studly($given), 'Icons');
        if (preg_match('/^[A-Z][A-Za-z0-9]*Icons$/D', $class) !== 1 || $class === 'Icons') {
            $this->components->error("[{$given}] is no name for an icon set: give one such as Phosphor.");

            return self::FAILURE;
        }
        $name = $this->packageName($class);
        $repository = $name === null ? null : $this->repositoryUrl($name);
        $panel = $repository === null ? null : $this->packagePanel();
        if ($name === null || $repository === null || $panel === null) {
            return self::FAILURE;
        }
        $files = [
            ...$this->packageFiles(),
            "php/src/{$class}.php" => 'package/icon-set',
            "php/tests/{$class}Test.php" => 'package/icon-set-test',
            'php/icons.json' => 'plugin/icons.json',
        ];
        if ($this->refusesExisting(array_map(fn (string $path): string => "packages/{$name->repository}/{$path}", array_keys($files)))) {
            return self::FAILURE;
        }
        $this->writePackage($name, $files, $this->withParts([
            ...$this->packageValues($name, 'icon set', Str::headline(Str::beforeLast($class, 'Icons')), "iconSet({$class}::make())", $panel, $repository),
            ...$this->testCaseValues([]),
        ], [
            'readme_part' => ['package/readme.icon-set.md'],
            'contributing_tests' => ['package/contributing.md'],
            'frontend' => ['plugin/contributing.icon-set.md'],
            'contributing_release' => ['package/contributing.release.md'],
            'contributing_first_release' => ['package/contributing.first-release.md'],
            'test_job' => ['package/ci.test.yml'],
            'dependabot_languages' => ['package/dependabot.yml'],
            'release_checks' => ['package/release.check.yml'],
            'release_jobs' => ['package/release.yml'],
        ]));
        $this->components->bulletList(["Draw each icon of [packages/{$name->repository}/php/icons.json], a square until you do."]);

        return self::SUCCESS;
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the icon set be named?'];
    }
}
