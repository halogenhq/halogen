<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Relation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Str;

/** Copies a record through the resource's create, for the users whom the policy's `view` and `create` allow, and its `replicate` where it has one. */
final class ReplicateAction extends BuiltinAction
{
    /** @var list<string> */
    public private(set) array $excluded = [];

    /** @var list<string> The repeaters whose items come along, by the name of their field. */
    public private(set) array $copied = [];

    public private(set) ?Closure $mutate = null;

    /**
     * Leaves values out of the copy, which takes the create form's defaults for them.
     *
     * @param  list<Column<Model, mixed>>  $columns
     */
    public function excludedAttributes(array $columns): self
    {
        $this->excluded = array_map(fn (Column $column): string => $column->name(), $columns);

        return $this;
    }

    /**
     * Copies the items of the create form's repeaters over these relations too, which otherwise stay with the original:
     *
     *     ReplicateAction::make()->copiedItems([$invoice->lines])
     *
     * The user creates each item of a HasMany by its own policy. The toast names the ones that they may not create.
     *
     * @param  list<Relation<HasMany<covariant Model, covariant Model>>|Relation<BelongsToMany<covariant Model, covariant Model, *, *>>>  $relations
     */
    public function copiedItems(array $relations): self
    {
        $this->copied = array_map(fn (Relation $relation): string => Str::snake($relation->name()), $relations);

        return $this;
    }

    /**
     * Changes the values of the create form that the copy starts from, before the create validates them.
     *
     * @template TModel of Model
     *
     * @param  Closure(array<string, mixed>, TModel): array<string, mixed>  $mutate
     */
    public function mutateRecordDataUsing(Closure $mutate): self
    {
        $this->mutate = $mutate;

        return $this;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'replicate';
    }
}
