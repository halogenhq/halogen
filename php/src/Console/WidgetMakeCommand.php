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
use Illuminate\Support\Str;
use SortDirection;

/** @internal */
final class WidgetMakeCommand extends GeneratorCommand
{
    use NamesModel, WritesComponents;

    protected $signature = 'make:halogen-widget
    {name : The widget, such as PostsOverview}
    {--stats : Show figures side by side, as it does unless you choose another}
    {--chart : Draw a chart}
    {--table : List the records of the resource that --resource names}
    {--element : Write a custom element of your own that draws the widget}
    {--model=* : The model whose records the figures or the chart count, such as Post. The figures count several: repeat it for each}
    {--resource= : The resource of a table, such as PostResource}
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
        $names = $this->isOf('table', 'element') ? [] : array_unique(array_filter((array) $this->option('model'), is_string(...)));
        foreach ($names as $name) {
            $found = $this->modelOf($name);
            if ($found === null) {
                return false;
            }
            $this->models[] = $found;
        }
        if ($this->isOf('chart')) {
            if (count($this->models) > 1) {
                $this->components->error('A chart counts the records of one model.');

                return false;
            }
            if ($this->models !== [] && $this->newest($this->models[0]) === null) {
                $this->components->error('['.$this->models[0]::class.'] keeps no time of creation to chart its records by.');

                return false;
            }
        }
        if ($this->isOf('table')) {
            $this->resource = $this->resourceOf((string) $this->textOption('resource'));
            if ($this->resource === null) {
                return false;
            }
            $this->models = [new ($this->resource->model())];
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
        $placed = $this->isOf('table') || count($this->models) === 1 && ! $this->isOf('chart') ? "{$widget}::make()->columnSpan(1)" : "{$widget}::class";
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
        [$parent, $signature, $imports] = match (true) {
            $this->isOf('chart') => [ChartWidget::class, 'Context $context): Chart', [Chart::class, ...($this->models === [] ? [EmptyState::class] : [Columns::class, Trend::class])]],
            $this->isOf('table') => [TableWidget::class, 'Context $context, WidgetTable $table, Columns $columns): WidgetTable', [Columns::class, SortDirection::class, WidgetTable::class]],
            $this->isOf('element') => [CustomWidget::class, 'Context $context): array', []],
            default => [StatsOverviewWidget::class, 'Context $context): StatsOverview', [StatsOverview::class, $this->models === [] ? EmptyState::class : Stat::class]],
        };
        $imports = [Context::class, $parent, ...$imports, ...($this->resource === null ? [] : [$this->resource::class])];
        $types = [];
        $uses = array_map(fn (string $import): string => "use {$import};", $imports);
        foreach ($this->models as $model) {
            [$types[], $lines] = $this->importing($model, $imports);
            $uses = [...$uses, ...explode("\n", $lines)];
            $imports[] = $model::class;
        }
        $lines = match (true) {
            $this->isOf('chart') => $this->chart($types[0] ?? ''),
            $this->isOf('table') => $this->records(),
            $this->isOf('element') => "return [\n            //\n        ];",
            default => $this->stats($types),
        };
        $method = fn (string $signature, string $lines): string => "    public function {$signature}\n    {\n        {$lines}\n    }";

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => implode("\n", array_unique($uses)),
            '{{ parent }}' => class_basename($parent),
            '{{ generic }}' => $this->resource === null ? '' : "/** @extends TableWidget<{$types[0]}> */\n",
            '{{ body }}' => implode("\n\n", array_filter([
                $this->resource === null ? null : '    protected string $resource = '.class_basename($this->resource).'::class;',
                $this->isOf('chart', 'table') ? $method('heading(Context $context): string', "return __('".(new Name($class))->label()."');") : null,
                $this->isOf('element') ? $method('component(): string', "return '{$class}';") : null,
                $method("content({$signature}", $lines),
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

    /** @param list<string> $types */
    private function stats(array $types): string
    {
        if ($types === []) {
            return "return StatsOverview::make([\n            //\n        ])->emptyState(EmptyState::make(__('No data yet')));";
        }
        $stats = array_map(fn (Model $model, string $type): string => "\n            Stat::count(__('{$this->counted($model)}'), \$context->scope({$type}::query())),", $this->models, $types);

        return 'return StatsOverview::make(['.implode('', $stats)."\n        ]);";
    }

    private function chart(string $type): string
    {
        if ($this->models === []) {
            return "return Chart::line()->emptyState(EmptyState::make(__('No data yet')));";
        }

        return "\$days = Trend::of(\$context->scope({$type}::query()), (new Columns({$type}::class))->{$this->newest($this->models[0])})->last(30)->count();\n\n"
            ."        return Chart::line()->trend(__('{$this->counted($this->models[0])}'), \$days);";
    }

    private function records(): string
    {
        $newest = $this->newest($this->models[0]) ?? $this->models[0]->getKeyName();

        return "return \$table->defaultSort(\$columns->{$newest}, SortDirection::Descending)->withoutSearch()->limit(5);";
    }

    private function newest(Model $model): ?string
    {
        return $model->usesTimestamps() ? $model->getCreatedAtColumn() : null;
    }

    private function counted(Model $model): string
    {
        return Str::ucfirst((new Name(class_basename($model)))->pluralModelLabel());
    }

    /** @return \Halogen\Resource<Model>|null */
    private function resourceOf(string $name): ?Resource
    {
        $class = str_replace('/', '\\', $name);
        $class = class_exists($class) ? ltrim($class, '\\') : $this->inPanel(rtrim($this->rootNamespace(), '\\'), $class);
        if ($name === '' || ! is_a($class, Resource::class, true)) {
            $this->components->error($name === '' ? 'A table lists the records of a resource: name it with --resource.' : "[{$class}] is no resource.");

            return null;
        }

        /** @var \Halogen\Resource<Model> */
        return $this->laravel->make($class);
    }
}
