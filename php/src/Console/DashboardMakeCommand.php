<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Attributes\Slug;
use Halogen\Dashboard;
use Halogen\Http\PageResource;
use Halogen\PanelResources;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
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
        if ($this->option('home') && ! $this->files->exists($this->getPath($this->stats()))) {
            $counted = $this->counted();
            $this->callSilently('make:halogen-widget', ['name' => class_basename($this->stats()), '--panel' => $this->panelId(), ...($counted === [] ? [] : ['--model' => implode(',', $counted)])]);
            $this->components->info("Widget [{$this->stats()}] created successfully.");
        }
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
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", [...($this->option('home') ? [Slug::class, $this->stats()] : []), Dashboard::class])),
            '{{ widgets }}' => $this->option('home') ? class_basename($this->stats()).'::class,' : '//',
            '{{ home }}' => $this->option('home') ? "// The panel's home.\n#[Slug('')]\n" : '',
        ]);
    }

    // The home isn't blank before the first widget of your own.
    private function stats(): string
    {
        return $this->inPanel(rtrim($this->rootNamespace(), '\\'), 'Widgets').'\\'.Str::chopEnd(class_basename($this->getNameInput()), 'Dashboard').'Stats';
    }

    /** @return list<class-string<Model>> The models that the home counts: those of the panel's first resources, or its users. */
    private function counted(): array
    {
        $panel = $this->panel();
        $models = [];
        foreach ($panel === null ? [] : PanelResources::build($panel, $this->laravel) as $resource) {
            if ($resource->recordStore() === null && ! $resource instanceof PageResource) {
                $models[] = $resource->model();
            }
        }
        $user = $panel?->tenant === null ? $this->user() : null;

        return array_slice(array_values(array_unique($models)), 0, 4) ?: array_filter([$user]);
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the dashboard be named?'];
    }
}
