<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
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
    use NamesModel, NamesPanel, ReadsText, ResolvesStubs;

    protected $signature = 'make:halogen-action
    {name : The action, such as Publish}
    {--m|model= : The model that it runs on, such as Post}
    {--page : Run on no record, from a page\'s header or the user menu}
    {--bulk : Run on each record that a user selects in the table}
    {--input : Ask for a value in the action\'s modal}
    {--test : Write a test that runs it on a record of the model\'s factory}
    {--panel=admin : The ID of the panel whose directory the action goes to}
    {--f|force : Replace the action if it exists}';

    protected $description = 'Create an action of a resource\'s records or of a page';

    protected $type = 'Action';

    /** Null for a page's action. */
    private ?Model $on = null;

    public function handle(): ?bool
    {
        $isOfPage = (bool) $this->option('page');
        if ($isOfPage && ($this->option('bulk') || $this->option('model') || $this->option('test'))) {
            $this->components->error('A page\'s action runs on no record: leave out --bulk, --model and --test.');

            return false;
        }
        $this->on = $isOfPage ? null : $this->model();
        if (! $isOfPage && $this->on === null) {
            return false;
        }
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
        if ($this->option('test') && $this->on !== null) {
            $this->writeTest($action, $this->on);
        }
        $setter = $this->option('bulk') ? 'toolbarActions' : 'recordActions';
        $this->components->bulletList([$this->on === null
            ? "Add [{$action}::class] to the headerActions() of a page. Everyone who may open the panel may run it. Name a stricter ability in its ability() if they shouldn't."
            : "Add [{$action}::class] to the {$setter}() of the resource's table. The policy's update() says who may run it."]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath($this->option('page') ? 'action-page' : 'action');
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Actions');
    }

    protected function buildClass($name): string
    {
        if ($this->on === null) {
            return $this->buildPageAction($name);
        }
        $isBulk = (bool) $this->option('bulk');
        $asks = (bool) $this->option('input');
        $parent = $isBulk ? BulkAction::class : Action::class;
        [$type, $uses] = $this->importing($name, $this->on, [$parent, Definition::class, ...($isBulk ? [] : [ActionResult::class]), ...($asks ? [Columns::class, Textarea::class] : [])]);
        $input = class_basename($name).'Input';

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ parent }}' => class_basename($parent),
            '{{ types }}' => $asks ? "{$type}, {$input}" : $type,
            '{{ parameters }}' => "{$type} \$".Str::camel(class_basename($this->on)).($asks ? ", {$input} \$input" : ''),
            '{{ definition }}' => $this->definition($input),
            '{{ result }}' => $isBulk ? 'void' : 'ActionResult',
            '{{ handle }}' => $isBulk ? '//' : "return ActionResult::success('Done');",
        ]);
    }

    private function model(): ?Model
    {
        $name = $this->textOption('model');
        if ($name === null && ! $this->input->isInteractive()) {
            $this->components->error('Name the model that the action runs on with --model.');

            return null;
        }

        return $this->modelOf($name ?? suggest('Which model does the action run on?', $this->possibleModels(), required: true));
    }

    private function buildPageAction(string $name): string
    {
        $input = class_basename($name).'Input';
        $imports = [PageAction::class, ActionResult::class, Definition::class, ...($this->option('input') ? [Columns::class, Textarea::class] : [])];

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", $imports)),
            '{{ extends }}' => $this->option('input') ? "\n/** @extends PageAction<{$input}> */" : '',
            '{{ ability }}' => $this->panelAbility(),
            '{{ parameters }}' => $this->option('input') ? "{$input} \$input" : '',
            '{{ definition }}' => $this->definition($input),
        ]);
    }

    private function definition(string $input): string
    {
        return $this->option('input') ? <<<PHP
            ->schema({$input}::class, fn (Columns \$input): array => [
                        Textarea::make(\$input->note),
                    ])
            PHP : '->requiresConfirmation()';
    }

    private function writeTest(string $action, Model $on): void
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
        $resource = Str::beforeLast(Str::beforeLast($action, '\\'), '\\').'\\'.class_basename($on).'Resource';
        $record = Str::camel(class_basename($on));
        $records = $isBulk ? Str::plural($record) : $record;
        $uses = array_unique([$action, $resource, $user, $on::class, InteractsWithPanels::class, RefreshDatabase::class, 'Tests\\TestCase']);
        $this->makeDirectory($path);
        $this->files->put($path, $this->sortImports(strtr($this->files->get($this->stubPath('action-test')), [
            '{{ namespace }}' => 'Tests\\Feature\\'.Str::beforeLast($below, '\\'),
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", $uses)),
            '{{ class }}' => class_basename($action).'Test',
            '{{ subject }}' => $isBulk ? 'the_selected_records' : 'a_record',
            '{{ records }}' => $records,
            '{{ model }}' => class_basename($on),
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
