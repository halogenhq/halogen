<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Action\AttachAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Database\Eloquent\Relations\HasOneOrMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\MorphOneOrMany;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use Illuminate\Support\Str;
use ReflectionMethod;
use ReflectionNamedType;

use function Laravel\Prompts\suggest;

final class RelationManagerMakeCommand extends GeneratorCommand
{
    use NamesModel, NamesResources, ReadsText, ResolvesStubs;

    private const array KINDS = [HasMany::class, MorphMany::class, BelongsToMany::class, HasManyThrough::class];

    protected $signature = 'make:halogen-relation-manager
    {model : The model that has the relation, such as User}
    {relation : The relation, such as posts}
    {--panel=admin : The ID of the panel whose directory the relation manager goes to}
    {--f|force : Replace the relation manager if it exists}';

    protected $description = 'Create a relation manager with the fields, the columns and the filters of the related model\'s table';

    protected $type = 'Relation manager';

    private Model $owner;

    /** @var EloquentRelation<Model, Model, *> */
    private EloquentRelation $relation;

    public function handle(): ?bool
    {
        $owner = $this->modelOf($this->textArgument('model'));
        $relation = $owner === null ? null : $this->relationOf($owner, $this->textArgument('relation'));
        if ($owner === null || $relation === null) {
            return false;
        }
        [$this->owner, $this->relation] = [$owner, $relation];
        $table = $relation->getRelated()->getTable();
        if (! $relation->getRelated()->getConnection()->getSchemaBuilder()->hasTable($table)) {
            $this->components->error("The database has no [{$table}] table: run the migrations first.");

            return false;
        }
        if (! $this->hasResourceOf($relation->getRelated())) {
            $this->components->error('The panel has no resource of ['.$relation->getRelated()::class.'], whose query() and policy say what the user reaches. '.$this->listing($relation->getRelated()).' first.');

            return false;
        }
        if (parent::handle() === false) {
            return false;
        }
        $manager = $this->qualifyClass($this->getNameInput());
        $this->components->bulletList(["Add [{$manager}::class] to the relationManagers() of ".class_basename($owner).'Resource.']);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath('relation-manager');
    }

    protected function getNameInput(): string
    {
        return class_basename($this->owner).Str::studly($this->textArgument('relation'));
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'RelationManagers');
    }

    protected function buildClass($name): string
    {
        $related = $this->relation->getRelated();
        $variable = Str::camel(class_basename($related));
        $body = new ResourceBody($related, $variable, $this->hasResourceOf(...), $this->filled());
        $this->report($body);
        $joins = $this->relation instanceof BelongsToMany;

        $imports = [Columns::class, Form::class, Relation::class, RelationManager::class, Table::class, ...$body->imports(),
            ...($joins ? [AttachAction::class, CreateAction::class, DetachAction::class, DetachBulkAction::class, EditAction::class] : [])];
        [$type, $uses] = $this->importing($name, $related, $imports);
        [$owner, $all] = $related::class === $this->owner::class ? [$type, $uses] : $this->importing($name, $this->owner, $imports);
        $uses = implode("\n", array_unique([...explode("\n", $all), ...explode("\n", $uses)]));
        $lines = fn (string ...$calls): string => $calls === [] ? '            //' : implode("\n", array_map(fn (string $call): string => "            {$call},", $calls));

        return strtr(parent::buildClass($name), [
            '{{ imports }}' => $uses,
            '{{ owner }}' => $owner,
            '{{ ownerVariable }}' => Str::camel(class_basename($this->owner)),
            '{{ relation }}' => $this->textArgument('relation'),
            '{{ model }}' => $type,
            '{{ modelVariable }}' => $variable,
            '{{ fields }}' => $lines(...$body->fields),
            '{{ columns }}' => $lines(...$body->columns),
            '{{ filters }}' => $body->filters === [] ? '' : "->filters([\n{$lines(...$body->filters)}\n        ])",
            '{{ actions }}' => $joins ? '->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([DetachBulkAction::make()])' : '',
            '{{ headerActions }}' => $joins ? <<<PHP

                public function headerActions(Columns \${$variable}): array
                {
                    return [CreateAction::make(), AttachAction::make()];
                }

            PHP : '',
        ]);
    }

    /** @return array<string, string|callable(): string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return [
            'model' => fn (): string => suggest('Which model has the relation?', $this->possibleModels(), required: true),
            'relation' => 'Which relation, such as posts?',
        ];
    }

    /** @return EloquentRelation<Model, Model, *>|null */
    private function relationOf(Model $owner, string $name): ?EloquentRelation
    {
        // By its declared type, since calling a method that isn't a relation could do anything.
        $type = method_exists($owner, $name) ? (new ReflectionMethod($owner, $name))->getReturnType() : null;
        $isRelated = $type instanceof ReflectionNamedType && array_any(self::KINDS, fn (string $kind): bool => is_a($type->getName(), $kind, true));
        $relation = $isRelated ? $owner->{$name}() : null;
        if ($relation instanceof EloquentRelation) {
            return $relation;
        }
        $this->components->error('['.$owner::class."::{$name}()] doesn't return a HasMany, a MorphMany, a BelongsToMany, a MorphToMany or a HasManyThrough.");

        return null;
    }

    /** @return list<string> The columns that the relation fills in. */
    private function filled(): array
    {
        return $this->relation instanceof HasOneOrMany
            ? [$this->relation->getForeignKeyName(), ...($this->relation instanceof MorphOneOrMany ? [$this->relation->getMorphType()] : [])]
            : [];
    }
}
