<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Console\Command;
use Illuminate\Filesystem\Filesystem;

final class ThemeMakeCommand extends Command
{
    use NamesPanel, ReadsText, ResolvesStubs, WritesScripts;

    protected $signature = 'make:halogen-theme
    {--panel=admin : The ID of the panel whose renderer the theme is for}';

    protected $description = "Create the panel's theme";

    private const string ENTRY = 'resources/css/halogen/theme.css';

    public function __construct(private readonly Filesystem $files)
    {
        parent::__construct();
    }

    public function handle(): int
    {
        $renderer = $this->panel()?->renderer;
        if ($renderer === null) {
            $this->components->error("No panel has the ID [{$this->panelId()}] and pages: name one with --panel, whose stylesheet the theme compiles.");

            return self::FAILURE;
        }
        if ($this->refusesExisting([self::ENTRY])) {
            return self::FAILURE;
        }
        $this->put(self::ENTRY, strtr($this->files->get($this->rendererStub($renderer, 'theme.css')), ['{{ stylesheet }}' => "{$renderer->package}/app.css", '{{ build }}' => 'npm run build:halogen-theme']));
        $build = 'tailwindcss -i '.self::ENTRY.' -o public/build/halogen/theme.css';
        $this->writeScripts(['build:halogen-theme' => "{$build} --minify", 'watch:halogen-theme' => "{$build} --watch"], 'build:halogen-theme', ['tailwindcss', '@tailwindcss/cli', $renderer->package]);
        $this->components->bulletList(["Load it with [->theme('/build/halogen/theme.css')] on the panel."]);

        return self::SUCCESS;
    }
}
