<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Form\CustomField;
use Halogen\Table\CustomColumn;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

final class ComponentMakeCommand extends GeneratorCommand
{
    use WritesComponents;

    protected $signature = 'make:halogen-component
    {name : The component, such as MapPicker}
    {--column : Draw a table\'s cells rather than a form\'s field}
    {--entry : Draw an infolist\'s entry rather than a form\'s field}
    {--element : Write a custom element, which imports no framework, rather than a component of the panel\'s renderer}
    {--panel=admin : The ID of the panel whose directory and renderer the component is for}
    {--f|force : Replace the component if it exists}';

    protected $description = 'Create a field, a column or an entry that a component of your own draws';

    protected $type = 'Component';

    public function handle(): ?bool
    {
        if ($this->option('column') && $this->option('entry')) {
            $this->components->error('A component is a column\'s or an entry\'s: pass one of --column and --entry.');

            return false;
        }
        $name = class_basename($this->qualifyClass($this->getNameInput()));
        if (! $this->findsRenderer() || $this->refusesExisting($this->componentFiles($name)) || parent::handle() === false) {
            return false;
        }
        $kind = $this->kind();
        $this->writeComponent($name, $kind);
        $part = ['field' => 'form()', 'column' => 'table()', 'entry' => 'infolist()'][$kind];
        $this->components->bulletList(["Use it as [{$name}::make(\$record->column)] in a resource's {$part}."]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('component');
    }

    protected function getNameInput(): string
    {
        return Str::studly(str_replace('/', '\\', $this->textArgument('name')));
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Components');
    }

    protected function buildClass($name): string
    {
        [$builder, $holder, $imports] = match ($this->kind()) {
            'column' => [CustomColumn::class, 'Model', [Model::class]],
            'entry' => [CustomEntry::class, 'Model', [Model::class]],
            default => [CustomField::class, 'Model|Input', [Input::class, Model::class]],
        };

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => implode("\n", array_map(fn (string $import): string => "use {$import};", [Column::class, $builder, ...$imports])),
            '{{ builder }}' => class_basename($builder),
            '{{ holder }}' => $holder,
        ]);
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the component be named?'];
    }

    private function kind(): string
    {
        return $this->option('column') ? 'column' : ($this->option('entry') ? 'entry' : 'field');
    }
}
