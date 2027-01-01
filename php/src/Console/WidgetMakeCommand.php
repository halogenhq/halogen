<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Columns;
use Halogen\Resource;
use Halogen\Support\Name;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\Trend;
use Halogen\Widgets\WidgetTable;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;
use SortDirection;

/** @internal */
final class WidgetMakeCommand extends GeneratorCommand
{
    use NamesModel, NamesResources, WritesComponents;

    protected $signature = 'make:halogen-widget
    {name : The widget, such as PostsOverview}
    {--stats : Show figures side by side, as it does unless you choose another}
    {--chart : Draw a chart}
    {--table : List the records of the model}
    {--element : Write a custom element of your own that draws the widget}
    {--model=* : The model whose records the widget counts or lists, such as Post. The figures count several: repeat it for each}
    {--resource= : The resource of a table, such as PostResource, where the model has several}
    {--panel=admin : The ID of the panel whose directory the widget goes to}
    {--f|force : Replace the widget if it exists}';

    protected $description = 'Create a widget for a dashboard or a resource\'s page';

    protected $type = 'Widget';

    /** @var list<Model> */
    private array $models = [];

    /** @var \Halogen\Resource<Model>|null */
    private ?Resource $resource = null;

    public function handle(): ?bool
    {
        $kinds = array_filter(['stats', 'chart', 'table', 'element'], fn (string $kind): bool => $this->isOf($kind));
        if (count($kinds) > 1) {
            $this->components->error('A widget is of one kind: pass one of --'.implode(' and --', $kinds).'.');

            return false;
        }
        // Artisan keeps the command for its next call.
        [$this->models, $this->resource] = [[], null];
        $names = $this->isOf('element') ? [] : array_unique(array_filter((array) $this->option('model'), is_string(...)));
        foreach ($names as $name) {
            $found = $this->modelOf($name);
            if ($found === null) {
                return false;
            }
            $this->models[] = $found;
        }
        if ($this->isOf('chart', 'table') && count($this->models) > 1) {
            $this->components->error('A chart and a table read the records of one model.');

            return false;
        }
        if ($this->isOf('chart') && $this->models !== [] && $this->newest($this->models[0]) === null) {
            $this->components->error('['.$this->models[0]::class.'] keeps no time of creation to chart its records by.');

            return false;
        }
        if ($this->isOf('table')) {
            if ($this->models === []) {
                $this->components->error('A table lists the records of a model: name it with --model.');

                return false;
            }
            $this->resource = $this->resourceOf($this->models[0]);
            if ($this->resource === null) {
                return false;
            }
        }
        $name = class_basename($this->qualifyClass($this->getNameInput()));
        if ($this->isOf('element') && $this->refusesExisting($this->componentFiles($name)) || parent::handle() === false) {
            return false;
        }
        if ($this->isOf('element')) {
            $this->writeComponent($name, 'widget');
        }
        $widget = $this->qualifyClass($this->getNameInput());
        // A table and an overview take the whole row, which one figure and five records leave mostly blank.
        $placed = match (true) {
            $this->isOf('chart') && $this->models !== [] && $this->isListed($this->models[0]) => "{$widget}::make()->visibleFor('viewAny', ".$this->models[0]::class.'::class)',
            $this->isOf('table') || count($this->models) === 1 && ! $this->isOf('chart') => "{$widget}::make()->columnSpan(1)",
            default => "{$widget}::class",
        };
        $this->components->bulletList(["Add [{$placed}] to the widgets() of a dashboard, or to the headerWidgets() or the footerWidgets() of a resource or a page."]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('widget');
    }

    protected function getNameInput(): string
    {
        return Str::studly(str_replace('/', '\\', $this->textArgument('name')));
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Widgets');
    }

    protected function buildClass($name): string
    {
        $class = class_basename($name);
        [$parent, $content, $imports] = match (true) {
            $this->isOf('chart') => [ChartWidget::class, $this->named(Chart::class), [Chart::class, ...($this->models === [] ? [EmptyState::class] : [Columns::class, Trend::class])]],
            $this->isOf('table') => [TableWidget::class, $this->named(WidgetTable::class), [Columns::class, WidgetTable::class, ...($this->newest($this->models[0]) === null ? [] : [SortDirection::class])]],
            $this->isOf('element') => [CustomWidget::class, 'array', []],
            default => [StatsOverviewWidget::class, $this->named(StatsOverview::class), [StatsOverview::class, $this->models === [] ? EmptyState::class : Stat::class, ...(array_any($this->models, $this->isListed(...)) ? [Gate::class] : [])]],
        };
        $parameters = "{$this->named(Context::class)} \$context".($this->isOf('table') ? ", {$content} \$table, {$this->named(Columns::class)} \$columns" : '');
        $imports = [Context::class, $parent, ...$imports, ...($this->resource === null ? [] : [$this->resource::class])];
        $types = [];
        foreach ($this->models as $model) {
            [$type] = $this->importing($class, $model, $imports);
            $types[] = $type;
            if (! str_starts_with($type, '\\')) {
                $imports[] = $model::class;
            }
        }
        $lines = match (true) {
            $this->isOf('chart') => $this->chart($types[0] ?? ''),
            $this->isOf('table') => $this->records(),
            $this->isOf('element') => "return [\n            //\n        ];",
            default => $this->stats($types),
        };
        $method = fn (string $signature, string $lines): string => "    public function {$signature}\n    {\n        {$lines}\n    }";

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", array_filter($imports, fn (string $import): bool => ! str_starts_with($this->named($import), '\\')))),
            '{{ parent }}' => $this->named($parent),
            '{{ generic }}' => $this->resource === null ? '' : "/** @extends {$this->named(TableWidget::class)}<{$types[0]}> */\n",
            '{{ body }}' => implode("\n\n", array_filter([
                $this->resource === null ? null : '    protected string $resource = '.$this->named($this->resource::class).'::class;',
                $this->isOf('chart', 'table') ? $method("heading({$this->named(Context::class)} \$context): string", "return __('{$this->heading($class)}');") : null,
                $this->isOf('element') ? $method('component(): string', "return '{$class}';") : null,
                $method("content({$parameters}): {$content}", $lines),
            ])),
        ]);
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the widget be named?'];
    }

    private function isOf(string ...$kinds): bool
    {
        return array_any($kinds, fn (string $kind): bool => (bool) $this->option($kind));
    }

    /** What the widget calls a class that it uses: the full name of one that shares the widget's own. */
    private function named(string $class): string
    {
        return strcasecmp(class_basename($class), class_basename($this->getNameInput())) === 0 ? "\\{$class}" : class_basename($class);
    }

    private function blank(): string
    {
        return "->emptyState({$this->named(EmptyState::class)}::make(__('No data yet')))";
    }

    /** @param list<string> $types */
    private function stats(array $types): string
    {
        $overview = $this->named(StatsOverview::class);
        if ($types === []) {
            return "return {$overview}::make([\n            //\n        ]){$this->blank()};";
        }
        $stats = array_map(function (Model $model, string $type): string {
            $stat = "{$this->named(Stat::class)}::count(__('{$this->counted($model)}'), \$context->scope({$type}::query()))";

            return "\n            ".($this->isListed($model) ? "...({$this->named(Gate::class)}::allows('viewAny', {$type}::class) ? [{$stat}] : [])," : "{$stat},");
        }, $this->models, $types);

        return "return {$overview}::make([".implode('', $stats)."\n        ]);";
    }

    private function chart(string $type): string
    {
        if ($this->models === []) {
            return "return {$this->named(Chart::class)}::line(){$this->blank()};";
        }

        return "\$columns = new {$this->named(Columns::class)}({$type}::class);\n"
            ."        \$days = {$this->named(Trend::class)}::of(\$context->scope({$type}::query()), {$this->newest($this->models[0])})->last(30)->count();\n\n"
            ."        return {$this->named(Chart::class)}::line()->trend(__('{$this->counted($this->models[0])}'), \$days);";
    }

    private function records(): string
    {
        $newest = $this->newest($this->models[0]);

        return 'return $table'.($newest === null ? '' : "->defaultSort({$newest}, {$this->named(SortDirection::class)}::Descending)").'->withoutSearch()->limit(5);';
    }

    private function heading(string $class): string
    {
        return match (true) {
            ! $this->isOf('table') => (new Name($class))->label(),
            $this->newest($this->models[0]) === null => $this->counted($this->models[0]),
            default => 'Latest '.$this->plural($this->models[0]),
        };
    }

    /** The time of creation, as the written code reads it from its `$columns`. */
    private function newest(Model $model): ?string
    {
        $column = $model->usesTimestamps() ? $model->getCreatedAtColumn() : null;

        return $column === null ? null : ResourceBody::property('columns', $column);
    }

    /** Whether a resource of the panel says who may list the records. */
    private function isListed(Model $model): bool
    {
        return in_array($model::class, $this->listed(), true);
    }

    private function plural(Model $model): string
    {
        return (new Name(class_basename($model)))->pluralModelLabel();
    }

    private function counted(Model $model): string
    {
        return Str::ucfirst($this->plural($model));
    }

    /** @return \Halogen\Resource<Model>|null The panel's resource of the model, or the one of --resource. */
    private function resourceOf(Model $model): ?Resource
    {
        $resources = $this->resourcesOf($model);
        $name = $this->textOption('resource');
        if ($name !== null) {
            $resources = array_values(array_filter($resources, fn (Resource $resource): bool => in_array($name, [$resource::class, class_basename($resource)], true)));
        }
        if (count($resources) === 1) {
            return $resources[0];
        }
        $of = '['.$model::class.']';
        $this->components->error(match (true) {
            $resources !== [] => "{$of} has several resources: name one with --resource, ".implode(' or ', array_map(fn (Resource $resource): string => '['.class_basename($resource).']', $resources)).'.',
            $name !== null => "The panel has no resource [{$name}] of {$of}.",
            default => "The panel has no resource of {$of}. {$this->listing($model)} first.",
        });

        return null;
    }
}
