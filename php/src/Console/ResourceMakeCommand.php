<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;

use function Laravel\Prompts\select;
use function Laravel\Prompts\suggest;

final class ResourceMakeCommand extends GeneratorCommand
{
    use NamesModel, NamesResources, ReadsText, ResolvesStubs;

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
        if (! $this->isDiscovered($this->getPath($resource))) {
            $this->components->bulletList(["Add [{$resource}::class] to the panel's resources()."]);
        }
        if (Gate::getPolicyFor($model) === null) {
            $this->writePolicy($model);
        }

        return null;
    }

    private function writePolicy(Model $model): void
    {
        $policy = class_basename($model).'Policy';
        $class = "{$this->rootNamespace()}Policies\\{$policy}";
        $user = $this->user();
        $isOpen = $user !== null && ! $this->files->exists($this->getPath($class)) && $this->input->isInteractive() && select(
            'Who may view, create, update and delete '.Str::lower(Str::headline(Str::plural(class_basename($model)))).'?',
            ['nobody' => 'Nobody, until you write the policy', 'panel' => 'Everyone who may open the panel'],
            default: 'nobody',
        ) === 'panel';
        if (! $isOpen) {
            $this->call('make:policy', ['name' => $policy, '--model' => '\\'.$model::class]);
            $this->components->warn("{$policy} denies everything until you say who may view, create, update and delete.");

            return;
        }
        $isOfUsers = $model::class === $user;
        $type = ! $isOfUsers && class_basename($model) === class_basename($user) ? '\\'.$model::class : class_basename($model);
        $this->makeDirectory($this->getPath($class));
        $this->files->put($this->getPath($class), $this->sortImports(strtr($this->files->get($this->stubPath('policy')), [
            '{{ namespace }}' => $this->getNamespace($class),
            '{{ class }}' => $policy,
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", array_unique([$user, ...(str_starts_with($type, '\\') ? [] : [$model::class])]))),
            '{{ user }}' => class_basename($user),
            '{{ model }}' => $type,
            '{{ modelVariable }}' => $isOfUsers ? 'model' : Str::camel(class_basename($model)),
            '{{ ability }}' => $this->panelAbility(),
        ])));
        $this->components->info("Policy [{$this->shown($this->getPath($class))}] created successfully.");
        $this->components->warn("{$policy} lets everyone who may open the panel do everything. Narrow it before you deploy.");
    }

    private function shown(string $path): string
    {
        return Str::after($path, $this->laravel->basePath().DIRECTORY_SEPARATOR);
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
        return $rootNamespace.'\\'.Str::studly($this->panelId());
    }

    protected function buildClass($name): string
    {
        $model = $this->modelOf($this->textArgument('model'));
        assert($model !== null);
        $variable = Str::camel(class_basename($model));
        // A resource may relate to its own records.
        $body = new ResourceBody($model, $variable, fn (Model $related): bool => $related::class === $model::class || $this->hasResourceOf($related));
        $this->report($body);

        $imports = [Columns::class, Form::class, Resource::class, Table::class, ...($body->title === null ? [] : [Column::class]), ...($body->isTitleSearchable ? [GlobalSearch::class] : []), ...$body->imports()];
        [$type, $uses] = $this->importing($name, $model, $imports);
        $lines = fn (string ...$calls): string => $calls === [] ? '            //' : implode("\n", array_map(fn (string $call): string => "            {$call},", $calls));

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ model }}' => $type,
            '{{ declaredModel }}' => $model::class === "{$this->rootNamespace()}Models\\".class_basename($model) ? '' : "    protected string \$model = {$type}::class;\n\n",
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
            '{{ globalSearch }}' => ! $body->isTitleSearchable ? '' : <<<PHP

                public function globalSearch(Columns \${$variable}): GlobalSearch
                {
                    return GlobalSearch::make([\${$variable}->{$body->title}]);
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
