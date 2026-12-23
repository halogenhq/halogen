<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\BuiltinAction;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Column;
use Halogen\RelationManager;
use Halogen\Schema\AiScope;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use ReflectionFunction;
use ReflectionNamedType;

/**
 * What a resource opens to programs. Each call still runs as the user of its token, under the policy and the form's rules.
 *
 * @phpstan-type AnyBulkAction class-string<BulkAction<*, *>|BulkCollectionAction<*, *>|BuiltinAction>
 */
abstract class ProgramAccess
{
    /** @var array<string, true> The operations that it opens, by `ProgramOperation`. */
    private array $operations = [];

    /** @internal */
    public private(set) ?string $description = null;

    /**
     * @internal
     *
     * @var list<class-string>
     */
    public private(set) array $actions = [];

    /**
     * @internal
     *
     * @var list<class-string<RelationManager<*, *>>>
     */
    public private(set) array $relationManagers = [];

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $withheld = [];

    /** @internal */
    public private(set) ?Closure $representation = null;

    /** @internal */
    public private(set) ?Closure $input = null;

    final private function __construct() {}

    /** Opens nothing until a setter does. */
    final public static function none(): static
    {
        return new static;
    }

    /** Opens the list and each record that the user may view. */
    final public static function read(): static
    {
        return (new static)->open(ProgramOperation::ViewAny, ProgramOperation::View);
    }

    final public function create(): static
    {
        return $this->open(ProgramOperation::Create);
    }

    final public function update(): static
    {
        return $this->open(ProgramOperation::Update);
    }

    /** The rows or a page of a record need a delete action, which this runs. */
    final public function delete(): static
    {
        return $this->open(ProgramOperation::Delete);
    }

    /**
     * Opens an action of a record or of the list, which the resource places somewhere.
     *
     * @param  class-string<Action<*, *>|ResourceAction<*, *>>  $action
     */
    final public function action(string $action): static
    {
        $this->actions[] = $action;

        return $this;
    }

    /**
     * Opens an action of the list's selection.
     *
     * @param  AnyBulkAction  $action
     */
    final public function bulkAction(string $action): static
    {
        $this->actions[] = $action;

        return $this;
    }

    /**
     * Lets a program link the related records to a record that the user may update, and unlink them.
     *
     * @param  class-string<RelationManager<*, *>>  $manager
     */
    final public function relationManager(string $manager): static
    {
        $this->relationManagers[] = $manager;

        return $this;
    }

    /**
     * Keeps columns from programs, whoever the user is: from what they read and write, and from what they search, sort and
     * filter by.
     *
     * @param  list<Column<Model, mixed>>  $columns
     */
    final public function withoutFields(array $columns): static
    {
        $this->withheld = array_values(array_unique([...$this->withheld, ...array_map(fn (Column $column): string => $column->name(), $columns)]));

        return $this;
    }

    /** What the records are, in words, for whoever writes the program or for a model. */
    final public function description(string $description): static
    {
        $this->description = $description;

        return $this;
    }

    /**
     * What a program reads of a record in place of the list's columns and the View page's entries: an object whose public
     * properties are the answer. The closure declares its class, as `fn (Product $product): Feed => new Feed(...)` does.
     */
    final public function representation(Closure $of): static
    {
        self::classReturnedBy($of);
        $this->representation = $of;

        return $this;
    }

    /**
     * What a program writes in place of the form's fields. The closure takes the `Input` that it declares, and answers
     * with the form's values by field, whose rules check them.
     */
    final public function input(Closure $values): static
    {
        self::inputOf($values);
        $this->input = $values;

        return $this;
    }

    /** @internal */
    final public function opens(ProgramOperation $operation): bool
    {
        return match ($operation) {
            ProgramOperation::Run => $this->actions !== [],
            ProgramOperation::Relate => $this->relationManagers !== [],
            default => isset($this->operations[$operation->value]),
        };
    }

    /** @internal */
    final public function isOpen(): bool
    {
        return array_any(ProgramOperation::cases(), $this->opens(...));
    }

    /**
     * @internal
     *
     * @return list<AiScope> Those of what it opens.
     */
    final public function scopes(): array
    {
        return array_values(array_filter(AiScope::cases(), fn (AiScope $scope): bool => array_any(
            ProgramOperation::cases(),
            fn (ProgramOperation $operation): bool => $operation->scope() === $scope && $this->opens($operation),
        )));
    }

    /**
     * @internal
     *
     * @return class-string
     */
    final public static function classReturnedBy(Closure $closure): string
    {
        $type = (new ReflectionFunction($closure))->getReturnType();
        $class = $type instanceof ReflectionNamedType ? $type->getName() : '';

        return class_exists($class) ? $class : throw new LogicException('A representation declares the class that it answers with, as `fn (Product $product): Feed => new Feed(...)` does.');
    }

    /**
     * @internal
     *
     * @return class-string<Input>
     */
    final public static function inputOf(Closure $closure): string
    {
        $type = ((new ReflectionFunction($closure))->getParameters()[0] ?? null)?->getType();
        $class = $type instanceof ReflectionNamedType ? $type->getName() : '';

        return is_a($class, Input::class, true) ? $class : throw new LogicException('An input\'s closure declares the '.Input::class.' that it takes, as `fn (Price $price): array => [...]` does.');
    }

    private function open(ProgramOperation ...$operations): static
    {
        foreach ($operations as $operation) {
            $this->operations[$operation->value] = true;
        }

        return $this;
    }
}
