<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Columns;
use Halogen\Resource;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;
use Halogen\Widgets\Dataset;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\Trend;
use Halogen\Widgets\WidgetTable;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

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
    {--model= : The model whose records the figures or the chart count, such as Post}
    {--resource= : The resource of a table, such as PostResource}
    {--panel=admin : The ID of the panel whose directory the widget goes to}
    {--f|force : Replace the widget if it exists}';

    protected $description = 'Create a widget for a dashboard or a resource\'s page';

    protected $type = 'Widget';

    private ?Model $model = null;

    /** @var \Halogen\Resource<Model>|null */
    private ?Resource $resource = null;

    public function handle(): ?bool
    {
        $kinds = array_filter(['stats', 'chart', 'table', 'element'], fn (string $kind): bool => $this->isOf($kind));
        if (count($kinds) > 1) {
            $this->components->error('A widget is of one kind: pass one of --'.implode(' and --', $kinds).'.');

            return false;
        }
        $model = $this->textOption('model');
        if ($model !== null && ! $this->isOf('table', 'element')) {
            $this->model = $this->modelOf($model);
            if ($this->model === null) {
                return false;
            }
        }
        if ($this->isOf('table')) {
            $this->resource = $this->resourceOf((string) $this->textOption('resource'));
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
        $this->components->bulletList(["Add [{$widget}::class] to the widgets() of a dashboard, or to the headerWidgets() or the footerWidgets() of a resource or a page."]);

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
        [$parent, $signature, $lines, $imports] = match (true) {
            $this->isOf('chart') => [ChartWidget::class, 'Context $context): Chart', $this->chart(Str::headline($class)), [Chart::class, ...($this->model === null ? [Dataset::class] : [Columns::class, Trend::class])]],
            $this->isOf('table') => [TableWidget::class, 'Context $context, WidgetTable $table, Columns $columns): WidgetTable', 'return $table->limit(5);', [Columns::class, WidgetTable::class]],
            $this->isOf('element') => [CustomWidget::class, 'Context $context): array', "return [\n            //\n        ];", []],
            default => [StatsOverviewWidget::class, 'Context $context): StatsOverview', $this->stats(Str::headline($class)), [Stat::class, StatsOverview::class]],
        };
        $imports = [Context::class, $parent, ...$imports, ...($this->resource === null ? [] : [$this->resource::class])];
        $subject = $this->model ?? $this->resource?->model();
        $subject = is_string($subject) ? new $subject : $subject;
        [$type, $uses] = $subject === null ? ['', implode("\n", array_map(fn (string $import): string => "use {$import};", $imports))] : $this->importing($subject, $imports);
        $method = fn (string $signature, string $lines): string => "    public function {$signature}\n    {\n        {$lines}\n    }";

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ parent }}' => class_basename($parent),
            '{{ generic }}' => $this->resource === null ? '' : "/** @extends TableWidget<{$type}> */\n",
            '{{ body }}' => strtr(implode("\n\n", array_filter([
                $this->resource === null ? null : '    protected string $resource = '.class_basename($this->resource).'::class;',
                $this->isOf('chart') ? $method('heading(Context $context): string', "return __('".Str::headline($class)."');") : null,
                $this->isOf('element') ? $method('component(): string', "return '{$class}';") : null,
                $method("content({$signature}", $lines),
            ])), ['{{ model }}' => $type]),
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

    private function stats(string $label): string
    {
        $stat = $this->model === null
            ? "Stat::make(__('{$label}'), 0)"
            : "Stat::count(__('".Str::headline(Str::plural(class_basename($this->model)))."'), \$context->scope({{ model }}::query()))";

        return "return StatsOverview::make([\n            {$stat},\n        ]);";
    }

    private function chart(string $label): string
    {
        $created = $this->model?->getCreatedAtColumn();
        if ($this->model === null || $created === null) {
            return "return Chart::line()->labels(['Mon', 'Tue', 'Wed'])->dataset(Dataset::make(__('{$label}'), [1, 3, 2]));";
        }

        return "\$days = Trend::of(\$context->scope({{ model }}::query()), (new Columns({{ model }}::class))->{$created})->last(30)->count();\n\n"
            ."        return Chart::line()->trend(__('".Str::headline(Str::plural(class_basename($this->model)))."'), \$days);";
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
