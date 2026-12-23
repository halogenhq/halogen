<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Textarea;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Str;

use function Laravel\Prompts\suggest;

final class ActionMakeCommand extends GeneratorCommand
{
    use NamesModel, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-action
    {name : The action, such as Publish}
    {--m|model= : The model that it runs on, such as Post}
    {--bulk : Run on each record that a user selects in the table}
    {--input : Ask for a value in the action\'s modal}
    {--test : Write a test that runs it on a record of the model\'s factory}
    {--panel=admin : The ID of the panel whose directory the action goes to}
    {--f|force : Replace the action if it exists}';

    protected $description = 'Create an action of a resource\'s records';

    protected $type = 'Action';

    private Model $on;

    public function handle(): ?bool
    {
        $name = $this->textOption('model');
        if ($name === null && ! $this->input->isInteractive()) {
            $this->components->error('Name the model that the action runs on with --model.');

            return false;
        }
        $model = $this->modelOf($name ?? suggest('Which model does the action run on?', $this->possibleModels(), required: true));
        if ($model === null) {
            return false;
        }
        $this->on = $model;
        $action = $this->qualifyClass($this->getNameInput());
        if ($this->option('input') && ! $this->option('force') && $this->files->exists($this->getPath("{$action}Input"))) {
            $this->components->error("[{$action}Input] already exists.");

            return false;
        }
        if (parent::handle() === false) {
            return false;
        }
        if ($this->option('input')) {
            $this->files->put($this->getPath("{$action}Input"), $this->fromStub('action-input', "{$action}Input"));
        }
        if ($this->option('test')) {
            $this->writeTest($action);
        }
        $setter = $this->option('bulk') ? 'toolbarActions' : 'recordActions';
        $this->components->bulletList(["Add [{$action}::class] to the {$setter}() of the resource's table. The policy's update() says who may run it."]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('action');
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $rootNamespace.'\\'.Str::studly($this->textOption('panel') ?? 'admin').'\\Actions';
    }

    protected function buildClass($name): string
    {
        $isBulk = (bool) $this->option('bulk');
        $asks = (bool) $this->option('input');
        $parent = $isBulk ? BulkAction::class : Action::class;
        [$type, $uses] = $this->importing($this->on, [$parent, Definition::class, Input::class, Model::class, ...($isBulk ? [] : [ActionResult::class]), ...($asks ? [Columns::class, Textarea::class] : [])]);
        $input = class_basename($name).'Input';

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ parent }}' => class_basename($parent),
            '{{ types }}' => $asks ? "{$type}, {$input}" : $type,
            '{{ model }}' => $type,
            '{{ definition }}' => $asks ? <<<PHP
                ->schema({$input}::class, fn (Columns \$input): array => [
                            Textarea::make(\$input->note),
                        ])
                PHP : '->requiresConfirmation()',
            '{{ result }}' => $isBulk ? 'void' : 'ActionResult',
            '{{ handle }}' => $isBulk ? '//' : "return ActionResult::success('Done.');",
        ]);
    }

    private function writeTest(string $action): void
    {
        $isBulk = (bool) $this->option('bulk');
        $below = Str::after($action, $this->rootNamespace()).'Test';
        $path = $this->laravel->basePath('tests/Feature/'.str_replace('\\', '/', $below).'.php');
        if ($this->files->exists($path) && ! $this->option('force')) {
            $this->components->warn("[{$path}] exists, and stays as it is.");

            return;
        }
        $user = config('auth.providers.users.model');
        $user = is_string($user) ? $user : 'App\\Models\\User';
        $resource = Str::beforeLast(Str::beforeLast($action, '\\'), '\\').'\\'.class_basename($this->on).'Resource';
        $record = Str::camel(class_basename($this->on));
        $records = $isBulk ? Str::plural($record) : $record;
        $uses = array_unique([$action, $resource, $user, $this->on::class, InteractsWithPanels::class, RefreshDatabase::class, 'Tests\\TestCase']);
        $this->makeDirectory($path);
        $this->files->put($path, $this->sortImports(strtr($this->files->get($this->stubPath('action-test')), [
            '{{ namespace }}' => 'Tests\\Feature\\'.Str::beforeLast($below, '\\'),
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", $uses)),
            '{{ class }}' => class_basename($action).'Test',
            '{{ subject }}' => $isBulk ? 'the_selected_records' : 'a_record',
            '{{ records }}' => $records,
            '{{ model }}' => class_basename($this->on),
            '{{ count }}' => $isBulk ? '->count(2)' : '',
            '{{ user }}' => class_basename($user),
            '{{ panel }}' => $this->textOption('panel') ?? 'admin',
            '{{ resource }}' => class_basename($resource),
            '{{ call }}' => $isBulk ? 'callBulkAction' : 'callAction',
            '{{ action }}' => class_basename($action),
            '{{ selected }}' => $isBulk ? "\${$records}->all()" : "\${$records}",
        ])));
        $this->components->info("Test [{$path}] created successfully.");
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the action be named?'];
    }

    private function fromStub(string $stub, string $class): string
    {
        $contents = $this->files->get($this->stubPath($stub));

        return $this->replaceNamespace($contents, $class)->replaceClass($contents, $class);
    }
}
