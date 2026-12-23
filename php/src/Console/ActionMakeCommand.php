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
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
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
