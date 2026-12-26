<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Attributes\Slug;
use Halogen\Dashboard;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Support\Str;

/** @internal */
final class DashboardMakeCommand extends GeneratorCommand
{
    use NamesPanel, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-dashboard
    {name : The dashboard, such as Sales}
    {--home : Make it the panel\'s home}
    {--panel=admin : The ID of the panel whose directory the dashboard goes to}
    {--f|force : Replace the dashboard if it exists}';

    protected $description = 'Create a dashboard of a panel';

    protected $type = 'Dashboard';

    public function handle(): ?bool
    {
        if (parent::handle() === false) {
            return false;
        }
        $dashboard = $this->qualifyClass($this->getNameInput());
        $this->components->bulletList([
            ...($this->isDiscovered($this->getPath($dashboard)) ? [] : ["Add [{$dashboard}::class] to the panel's pages()."]),
            'Create its widgets with [php artisan make:halogen-widget].',
            "Everyone who may open the panel may open the dashboard. Name a stricter ability in its ability() if they shouldn't.",
        ]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('dashboard');
    }

    protected function getNameInput(): string
    {
        return Str::finish(Str::studly(str_replace('/', '\\', $this->textArgument('name'))), 'Dashboard');
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Dashboards');
    }

    protected function buildClass($name): string
    {
        return strtr(parent::buildClass($name), [
            '{{ ability }}' => $this->panelAbility(),
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", [...($this->option('home') ? [Slug::class] : []), Dashboard::class])),
            '{{ home }}' => $this->option('home') ? "// The panel's home.\n#[Slug('')]\n" : '',
        ]);
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the dashboard be named?'];
    }
}
