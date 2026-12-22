<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Relationship;
use Halogen\Schema\Select as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class Select extends Field
{
    /** @param RelatedColumn<BelongsTo<covariant Model, covariant Model>, string> $title */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** The foreign key. */
    public function name(): string
    {
        return $this->belongsTo()->getForeignKeyName();
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base(), relationship: new Relationship(titleAttribute: $this->column->name()));
    }

    public function rules(): array
    {
        return [];
    }

    /** @internal */
    public function relation(): string
    {
        assert($this->column instanceof RelatedColumn);

        return $this->column->relation();
    }

    /**
     * @internal
     *
     * @return BelongsTo<Model, Model>
     */
    public function belongsTo(): BelongsTo
    {
        $relation = (new ($this->column->model()))->{$this->relation()}();
        assert($relation instanceof BelongsTo);

        return $relation;
    }
}
