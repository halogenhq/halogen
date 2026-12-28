<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Halogen\Tenancy\ReservedSlug;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Pivot;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;
use Opis\JsonSchema\Validator;
use ReflectionClass;

use function Laravel\Prompts\select;
use function Laravel\Prompts\suggest;

final class ResourceMakeCommand extends GeneratorCommand
{
    use NamesModel, NamesRelations, NamesResources, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-resource
    {model? : The model, such as Post}
    {--record-title-attribute= : The column that labels a record, rather than its name or its title}
    {--view : Give the View page the policy\'s own view(), rather than update()}
    {--simple : Create and edit the records in modals on the list, rather than on pages}
    {--all : Create a resource for each model of the application that has none}
    {--panel=admin : The ID of the panel whose directory the resource goes to}
    {--f|force : Replace the resource and its test if they exist}';

    protected $description = 'Create a resource with the fields, the columns and the filters of its model\'s table';

    protected $type = 'Resource';

    private bool $isOpen = false;

    public function handle(): ?bool
    {
        if ($this->option('all')) {
            return $this->makeAll();
        }
        if ($this->argument('model') === null) {
            if (! $this->input->isInteractive()) {
                $this->components->error('Name a model, or pass --all.');

                return false;
            }
            $this->input->setArgument('model', suggest('Which model does the resource manage?', $this->possibleModels(), required: true));
        }
        $model = $this->modelOf($this->textArgument('model'));
        if ($model === null) {
            return false;
        }
        if (! $this->hasTable($model)) {
            $this->components->error("The database has no [{$model->getTable()}] table: run the migrations first.");

            return false;
        }
        $title = $this->textOption('record-title-attribute');
        if ($title !== null && ! $model->getConnection()->getSchemaBuilder()->hasColumn($model->getTable(), $title)) {
            $this->components->error("The [{$model->getTable()}] table has no [{$title}] column to label its records.");

            return false;
        }
        $lacksPolicy = Gate::getPolicyFor($model) === null;
        if (parent::handle() === false) {
            return false;
        }
        if ($lacksPolicy) {
            $this->isOpen = $this->asksWho(Str::lower(Str::headline(Str::plural(class_basename($model)))));
        }
        $this->finish($model);
        $this->writeManagers($model);
        $this->nameValidator();

        return null;
    }

    private function makeAll(): ?bool
    {
        if ($this->argument('model') !== null || $this->option('record-title-attribute') !== null) {
            $this->components->error('--all creates a resource for every model: name no model and no --record-title-attribute.');

            return false;
        }
        $models = $this->withoutResource();
        if ($models === []) {
            $this->components->info('Every model has a resource already.');

            return null;
        }
        if (array_any($models, fn (Model $model): bool => Gate::getPolicyFor($model) === null)) {
            $this->isOpen = $this->asksWho('the records');
        }
        $this->adding = array_map(fn (Model $model): string => $model::class, array_values($models));
        foreach ($models as $name => $model) {
            $this->input->setArgument('model', $name);
            if (parent::handle() !== false) {
                $this->finish($model);
            }
        }
        // Once each resource is there, since a relation manager needs the one of its related model.
        $this->adding = [];
        array_map($this->writeManagers(...), $models);
        $this->nameValidator();

        return null;
    }

    private function nameValidator(): void
    {
        if (! class_exists(Validator::class)) {
            $this->components->bulletList(['Run [composer require --dev opis/json-schema], with which the tests check each page against Halogen\'s contract']);
        }
    }

    /** @return array<string, Model> By the name that the argument would give. */
    private function withoutResource(): array
    {
        $models = [];
        $listed = $this->listed();
        foreach ($this->possibleModels() as $name) {
            $class = $this->qualifyModel($name);
            if (! is_a($class, Model::class, true) || is_a($class, Pivot::class, true) || (new ReflectionClass($class))->isAbstract()) {
                continue;
            }
            $model = new $class;
            if (in_array($class, $listed, true) || $this->files->exists($this->getPath($this->resourceClass($model)))) {
                continue;
            }
            $slug = (new Name($name))->slug();
            if (ReservedSlug::isReserved($slug)) {
                $this->components->warn("No resource for [{$class}]: its slug, [{$slug}], is one of the panel's own paths.");
            } elseif (! $this->hasTable($model)) {
                $this->components->warn("No resource for [{$class}]: the database has no [{$model->getTable()}] table. Run the migrations first.");
            } else {
                $models[$name] = $model;
            }
        }

        return $models;
    }

    private function hasTable(Model $model): bool
    {
        return $model->getConnection()->getSchemaBuilder()->hasTable($model->getTable());
    }

    /** What the written resource needs beside it. */
    private function finish(Model $model): void
    {
        $resource = $this->qualifyClass($this->getNameInput());
        if (! $this->isDiscovered($this->getPath($resource))) {
            $this->components->bulletList(["Add [{$resource}::class] to the panel's resources()."]);
        }
        $policy = Gate::getPolicyFor($model);
        if ($policy === null) {
            $this->writePolicy($model);
        } elseif ($this->option('view') && is_object($policy) && ! method_exists($policy, 'view')) {
            $this->components->bulletList(['Add view() to ['.$policy::class.'], which says who opens the View page.']);
        }
        $this->writeTest($model, $resource, isClosed: $policy === null && ! $this->isOpen);
    }

    /** Whether everyone who may open the panel manages the records, rather than nobody, as without an answer. */
    private function asksWho(string $records): bool
    {
        return $this->input->isInteractive() && select(
            "Who may view, create, update and delete {$records}?",
            ['nobody' => 'Nobody, until you write the policy', 'panel' => 'Everyone who may open the panel'],
            default: 'nobody',
        ) === 'panel';
    }

    private function writePolicy(Model $model): void
    {
        $policy = class_basename($model).'Policy';
        $class = "{$this->rootNamespace()}Policies\\{$policy}";
        $path = $this->getPath($class);
        if ($this->files->exists($path)) {
            $this->components->warn("[{$this->shown($path)}] exists, and stays as it is.");

            return;
        }
        $user = $this->user() ?? Authenticatable::class;
        $isOfUsers = $model::class === $user;
        $type = ! $isOfUsers && class_basename($model) === class_basename($user) ? '\\'.$model::class : class_basename($model);
        $variable = $isOfUsers ? 'model' : Str::camel(class_basename($model));
        $answer = $this->isOpen ? "Gate::forUser(\$user)->allows('{$this->panelAbility()}')" : 'false';
        $imports = array_unique([$user, ...(str_starts_with($type, '\\') ? [] : [$model::class]), ...($this->isOpen ? [Gate::class] : [])]);
        $view = <<<PHP

                public function view({{ user }} \$user, {{ model }} \${$variable}): bool
                {
                    return {$answer};
                }

            PHP;
        $this->makeDirectory($path);
        $this->files->put($path, $this->sortImports(strtr(strtr($this->files->get($this->stubPath('policy')), ['{{ view }}' => $this->option('view') ? $view : '']), [
            '{{ namespace }}' => $this->getNamespace($class),
            '{{ class }}' => $policy,
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", $imports)),
            '{{ user }}' => class_basename($user),
            '{{ model }}' => $type,
            '{{ modelVariable }}' => $variable,
            '{{ answer }}' => $answer,
        ])));
        $this->components->info("Policy [{$this->shown($path)}] created successfully.");
        $this->components->warn($this->isOpen
            ? "{$policy} lets everyone who may open the panel do everything. Narrow it before you deploy."
            : "{$policy} denies everything until you say who may view, create, update and delete.");
    }

    /** @param bool $isClosed Whether the policy denies everyone, so that no user passes the test. */
    private function writeTest(Model $model, string $resource, bool $isClosed): void
    {
        $class = 'Tests\\Feature\\'.Str::after($resource, $this->rootNamespace()).'Test';
        $path = $this->laravel->basePath('tests/'.str_replace('\\', '/', Str::after($class, 'Tests\\')).'.php');
        if ($this->files->exists($path) && ! $this->option('force')) {
            $this->components->warn("[{$this->shown($path)}] exists, and stays as it is.");

            return;
        }
        $user = $this->user() ?? $this->rootNamespace().'Models\\User';
        $guard = $this->panel()->guard ?? null;
        $name = new Name(class_basename($model));
        /** @var list<class-string> $imports */
        $imports = [$resource, InteractsWithPanels::class, RefreshDatabase::class, 'Tests\\TestCase', ...($model::class === $user ? [] : [$user])];
        [$type, $uses] = $this->importing($class, $model, $imports);
        $this->makeDirectory($path);
        $this->files->put($path, $this->sortImports(strtr($this->files->get($this->stubPath('resource-test')), [
            '{{ namespace }}' => $this->getNamespace($class),
            '{{ imports }}' => $uses,
            '{{ class }}' => class_basename($class),
            '{{ words }}' => str_replace('-', '_', $name->slug()),
            '{{ skip }}' => $isClosed ? '        $this->markTestSkipped(\''.class_basename($model)."Policy denies everyone: write it, then remove this line.');\n\n" : '',
            '{{ user }}' => class_basename($user),
            '{{ guard }}' => $guard === null || $guard === config('auth.defaults.guard') ? '' : ", '{$guard}'",
            '{{ panel }}' => $this->panelId(),
            '{{ resource }}' => class_basename($resource),
            '{{ model }}' => $type,
            '{{ slug }}' => $name->slug(),
            '{{ snapshot }}' => $this->panelId() === 'admin' ? 'user' : "{$this->panelId()}-user",
        ])));
        $this->components->info("Test [{$this->shown($path)}] created successfully.");
        foreach (array_unique([$user, $model::class]) as $needed) {
            if (! method_exists($needed, 'factory')) {
                $this->components->warn("The test makes its records with [{$needed}::factory()]: give the model a factory before you run it.");
            }
        }
    }

    /** The relation managers of what the model has many of, other than of a model that the panel has no resource of. */
    private function writeManagers(Model $model): void
    {
        foreach ($this->manyRelations($model) as $name => $relation) {
            $related = $relation->getRelated();
            $owner = MissingResource::name($model::class);
            if ($this->hasResourceOf($related)) {
                $this->call('make:halogen-relation-manager', ['model' => $owner, 'relation' => $name, '--panel' => $this->panelId()]);

                continue;
            }
            $panel = $this->panelId() === 'admin' ? '' : " --panel={$this->panelId()}";
            $this->components->warn('No relation manager for ['.class_basename($model)."::{$name}()]: the panel has no resource of [".$related::class."]. {$this->listing($related)}, then run [php artisan make:halogen-relation-manager {$owner} {$name}{$panel}].");
        }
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
        $body = new ResourceBody($model, $variable, fn (Model $related): bool => $related::class === $model::class || $this->hasResourceOf($related), title: $this->textOption('record-title-attribute'));
        $this->report($body);
        $title = $body->title === null ? '' : ResourceBody::property($variable, $body->title);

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
                    return {$title};
                }

            PHP,
            '{{ globalSearch }}' => ! $body->isTitleSearchable ? '' : <<<PHP

                public function globalSearch(Columns \${$variable}): GlobalSearch
                {
                    return GlobalSearch::make([{$title}]);
                }

            PHP,
            '{{ isSimple }}' => ! $this->option('simple') ? '' : <<<'PHP'

                public function isSimple(): bool
                {
                    return true;
                }

            PHP,
        ]);
    }
}
