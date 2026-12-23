<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;

use function Laravel\Prompts\suggest;

final class ResourceMakeCommand extends GeneratorCommand
{
    use NamesModel, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-resource
    {model : The model, such as Post}
    {--panel=admin : The ID of the panel whose directory the resource goes to}
    {--f|force : Replace the resource if it exists}';

    protected $description = 'Create a resource with the fields, the columns and the filters of its model\'s table';

    protected $type = 'Resource';

    public function handle(): ?bool
    {
        $model = $this->modelOf($this->textArgument('model'));
        if ($model === null) {
            return false;
        }
        if (! $model->getConnection()->getSchemaBuilder()->hasTable($model->getTable())) {
            $this->components->error("The database has no [{$model->getTable()}] table: run the migrations first.");

            return false;
        }
        if (parent::handle() === false) {
            return false;
        }

        $resource = $this->qualifyClass($this->getNameInput());
        $this->components->bulletList(["Add [{$resource}::class] to the panel's resources()."]);
        if (Gate::getPolicyFor($model) === null) {
            $policy = class_basename($model).'Policy';
            $this->call('make:policy', ['name' => $policy, '--model' => '\\'.$model::class]);
            $this->components->warn("{$policy} denies everything until you say who may view, create, update and delete.");
        }

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('resource');
    }

    protected function getNameInput(): string
    {
        return class_basename(str_replace('/', '\\', $this->textArgument('model'))).'Resource';
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $rootNamespace.'\\'.Str::studly($this->textOption('panel') ?? 'admin');
    }

    protected function buildClass($name): string
    {
        $model = $this->modelOf($this->textArgument('model'));
        assert($model !== null);
        $variable = Str::camel(class_basename($model));
        $body = new ResourceBody($model, $variable);
        array_map($this->components->warn(...), $body->skipped);

        $imports = [Columns::class, Form::class, Resource::class, Table::class, ...($body->title === null ? [] : [Column::class]), ...$body->imports()];
        [$type, $uses] = $this->importing($model, $imports);
        $lines = fn (string ...$calls): string => $calls === [] ? '            //' : implode("\n", array_map(fn (string $call): string => "            {$call},", $calls));

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ model }}' => $type,
            '{{ modelVariable }}' => $variable,
            '{{ fields }}' => $lines(...$body->fields),
            '{{ columns }}' => $lines(...$body->columns),
            '{{ filters }}' => $body->filters === [] ? '' : "->filters([\n{$lines(...$body->filters)}\n        ])",
            '{{ recordTitle }}' => $body->title === null ? '' : <<<PHP

                public function recordTitle(Columns \${$variable}): Column
                {
                    return \${$variable}->{$body->title};
                }

            PHP,
        ]);
    }

    /** @return array<string, callable(): string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return [
            'model' => fn (): string => suggest('Which model does the resource manage?', $this->possibleModels(), required: true),
        ];
    }
}
