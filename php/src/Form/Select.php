<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Relationship;
use Halogen\Schema\Select as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class Select extends Field
{
    private bool $isSearchable = false;

    private bool $isPreloaded = false;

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
        return $this->title()->belongsTo()->getForeignKeyName();
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            relationship: new Relationship(titleAttribute: $this->column->name(), preload: $this->isPreloaded ?: Absent::Property),
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    public function rules(): array
    {
        return [];
    }

    /** The user types to search the related records. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Loads the first options with the form rather than when the select opens. */
    public function preload(): self
    {
        $this->isPreloaded = true;

        return $this;
    }

    /**
     * @internal
     *
     * @return RelatedColumn<*, mixed>
     */
    public function title(): RelatedColumn
    {
        assert($this->column instanceof RelatedColumn);

        return $this->column;
    }
}
