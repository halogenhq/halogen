<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Model;

/** A column that an import writes through the form's field of it, which the user maps to one of the file. */
final class ImportColumn
{
    /** @internal */
    public private(set) ?string $label = null;

    /** @internal */
    public private(set) bool $isMappingRequired = false;

    /** @internal */
    public private(set) ?Closure $cast = null;

    /** @internal */
    public private(set) ?string $separator = null;

    /** @internal */
    public private(set) bool $isBlankIgnored = false;

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $guesses = [];

    /** @internal */
    public private(set) bool $isSensitive = false;

    /** @internal */
    public private(set) ?string $fallback = null;

    /** @internal */
    public private(set) ?string $example = null;

    /**
     * @internal
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     * @param  bool  $isSeveral  Whether a cell holds the titles of several related records.
     */
    private function __construct(public readonly ModelColumn|RelatedColumn $column, public readonly bool $isSeveral = false) {}

    /** @param ModelColumn<Model, mixed> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Writes the foreign key of the related record whose title a cell holds, such as `$post->category->name`. The form has
     * a field of the relation, which says which records the user may choose.
     *
     * @param  RelatedColumn<*, mixed>  $title  Through a BelongsTo.
     */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    /**
     * Links the related records whose titles a cell holds between separators, such as `$post->tags->name`, and no others.
     * The form has a field of the relation, such as a `Select::belongsToMany()`.
     *
     * @param  RelatedColumn<*, mixed>  $title  Through a BelongsToMany.
     */
    public static function belongsToMany(RelatedColumn $title): self
    {
        return new self($title, isSeveral: true);
    }

    /** What the dialog calls it, and matches with the file's headers. Its field's label, unless set. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** The file has to hold a column for it. */
    public function requiredMapping(): self
    {
        $this->isMappingRequired = true;

        return $this;
    }

    /**
     * Reads each cell through the closure before the form's field takes it, such as a date that the file writes day first.
     *
     * @template TOptions of Input
     *
     * @param  Closure(string, TOptions): string  $cast  It takes the import's options second.
     */
    public function castUsing(Closure $cast): self
    {
        $this->cast = $cast;

        return $this;
    }

    /**
     * Reads a cell as a list whose values stand between the separators. A column that the model casts to an array and one
     * of several related records split at commas. A value that holds the separator goes in quotes.
     */
    public function separator(string $separator): self
    {
        $this->separator = $separator;

        return $this;
    }

    /** A blank cell keeps the value that the record has. */
    public function ignoreBlankState(): self
    {
        $this->isBlankIgnored = true;

        return $this;
    }

    /** Other headers that files give the column, whatever their case. */
    public function guess(string ...$headers): self
    {
        $this->guesses = array_values($headers);

        return $this;
    }

    /** Leaves the column out of the file of the rows that failed. */
    public function sensitive(): self
    {
        $this->isSensitive = true;

        return $this;
    }

    /** The title of the related record to choose where no record has the cell's. */
    public function fallback(string $title): self
    {
        $this->fallback = $title;

        return $this;
    }

    /** What the example file holds for it. */
    public function example(string $cell): self
    {
        $this->example = $cell;

        return $this;
    }
}
