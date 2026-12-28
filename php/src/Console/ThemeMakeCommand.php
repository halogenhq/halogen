<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Theme;
use Illuminate\Console\Command;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;

final class ThemeMakeCommand extends Command
{
    use WritesPackages, WritesScripts;

    protected $signature = 'make:halogen-theme
    {name? : With --package, the theme, such as Soft}
    {--package : Make it a repository under packages/ for other applications to install, with its package in php/, its npm package in ui/ and its workflows}
    {--vendor= : With --package, who publishes it, such as acme. Halogen\'s own has none}
    {--repository= : With --package, the URL of its repository}
    {--panel=admin : The ID of the panel whose renderer the theme is for}';

    protected $description = "Create the panel's own theme, or one to publish";

    private const string ENTRY = 'resources/css/halogen/theme.css';

    public function __construct(private readonly Filesystem $files)
    {
        parent::__construct();
    }

    public function handle(): int
    {
        $name = $this->textArgument('name');
        $isPackage = (bool) $this->option('package');
        if ($isPackage !== ($name !== '')) {
            $this->components->error('A theme to publish takes a name and --package, as in `make:halogen-theme Soft --package`. The panel\'s own takes neither.');

            return self::FAILURE;
        }
        if (! $isPackage && ($this->option('vendor') || $this->option('repository'))) {
            $this->components->error('--vendor and --repository are a package\'s: pass --package too.');

            return self::FAILURE;
        }
        $panel = $this->packagePanel();
        if ($panel === null) {
            return self::FAILURE;
        }

        return ($isPackage ? $this->makePackage($name, $panel) : $this->makeInApplication($panel)) ? self::SUCCESS : self::FAILURE;
    }

    private function makeInApplication(DrawnPanel $panel): bool
    {
        if ($this->refusesExisting([self::ENTRY])) {
            return false;
        }
        $package = $panel->renderer->package;
        $this->put(self::ENTRY, strtr($this->files->get($this->rendererStub($panel->renderer, 'theme.css')), ['{{ stylesheet }}' => "{$package}/app.css", '{{ build }}' => 'npm run build:halogen-theme']));
        $build = 'tailwindcss -i '.self::ENTRY.' -o public/build/halogen/theme.css';
        $this->writeScripts(['build:halogen-theme' => "{$build} --minify", 'watch:halogen-theme' => "{$build} --watch"], 'build:halogen-theme', ['tailwindcss', '@tailwindcss/cli', $package]);
        $this->components->bulletList(["Load it with [->theme('/build/halogen/theme.css')] on the panel."]);

        return true;
    }

    private function makePackage(string $given, DrawnPanel $panel): bool
    {
        $class = Str::finish(Str::studly($given), 'Theme');
        if (preg_match('/^[A-Z][A-Za-z0-9]*Theme$/D', $class) !== 1 || $class === 'Theme') {
            $this->components->error("[{$given}] is no name for a theme: give one such as Soft.");

            return false;
        }
        $name = $this->packageName($class);
        $repository = $name === null ? null : $this->repositoryUrl($name);
        if ($name === null || $repository === null) {
            return false;
        }
        $files = [
            ...$this->packageFiles(),
            ...$this->uiFiles(),
            '.github/workflows/ui.yml' => 'plugin/theme.ui.yml',
            "php/src/{$class}.php" => 'package/theme',
            "php/tests/{$class}Test.php" => 'package/theme-test',
            'php/dist/theme.css' => 'plugin/theme.css',
            'ui/package.json' => 'plugin/theme.package.json',
            'ui/README.md' => 'plugin/theme.package.readme.md',
            'ui/src/theme.css' => 'plugin/theme.css',
        ];
        if ($this->refusesExisting(array_map(fn (string $path): string => "packages/{$name->repository}/{$path}", array_keys($files)))) {
            return false;
        }
        $this->writePackage($name, $files, $this->withParts([
            ...$this->packageValues($name, 'theme', Str::headline(Str::beforeLast($class, 'Theme')), "themePreset({$class}::make())", $panel, $repository),
            ...$this->testCaseValues([]),
            'contract' => (string) Theme::CONTRACT,
            'stylesheet' => "{$panel->renderer->package}/app.css",
            'repository_json' => "\n    \"repository\": \"{$repository}\",",
        ], [
            'readme_part' => ['package/readme.theme.md'],
            'contributing_tests' => ['package/contributing.md'],
            'frontend' => ['plugin/contributing.theme.md'],
            'contributing_release' => ['package/contributing.release.md', 'plugin/theme.contributing.release.md'],
            'contributing_first_release' => ['package/contributing.first-release.md', 'plugin/theme.contributing.first-release.md'],
            'copies' => ['plugin/theme.package.copy.json'],
            'test_job' => ['package/ci.test.yml'],
            'dependabot_languages' => ['package/dependabot.yml', 'plugin/dependabot.ui.yml'],
            'release_checks' => ['package/release.check.yml', 'plugin/theme.release.check.yml'],
            'release_jobs' => ['package/release.yml', 'plugin/theme.release.yml'],
        ]));

        return true;
    }
}
