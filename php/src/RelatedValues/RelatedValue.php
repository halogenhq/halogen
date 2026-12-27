<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\Types\Type;

/**
 * A field's value that a table of its own keeps, or another service, rather than a column of the record. A plugin's tags
 * and photos are such values. `CustomField::related()` and `CheckboxList::related()` take one. What else it does is said by
 * the interfaces that it implements: `SearchesOptions`, `OffersOptions` and `ImportsValue`.
 *
 * The field's rules, conditions and abilities decide what reaches it, as they do for a column.
 *
 * @template TModel of Model
 * @template TValue
 */
abstract class RelatedValue
{
    /** What the value is, as a model casts it: `integer`, `array` or an enum's class. */
    abstract public function cast(): string;

    /**
     * The value of each record, by the record's key. One without a value may be left out.
     *
     * @param  Collection<int, TModel>  $records
     * @return iterable<array-key, TValue|null>
     */
    abstract public function load(Collection $records): iterable;

    /**
     * Writes the value once the record is saved, in the same transaction.
     *
     * @param  TModel  $record
     * @param  TValue  $value
     * @return Change|null What the activity log shows, or null where nothing changed.
     */
    abstract public function save(Model $record, mixed $value, Save $save): ?Change;

    /**
     * Refuses a value with a `ValidationException`, before anything is written. An error of an item is at `tags.2`.
     *
     * @param  TModel|null  $record  Null for a new one.
     * @param  TValue  $value
     */
    public function check(?Model $record, mixed $value, Check $check): void {}

    /**
     * What tells this value from another where two that look different mean the same, or where each read gives another,
     * such as a signed URL.
     *
     * @param  TValue  $value
     */
    public function version(mixed $value): mixed
    {
        return $value;
    }

    /**
     * Gives a copy of the record the value. A copy goes without one, unless this says otherwise.
     *
     * @param  TModel  $source
     * @param  TModel  $copy
     */
    public function replicate(Model $source, Model $copy, Save $save): void {}

    /** What the HTTP API and the MCP server say of the value, where the cast says too little, as of an array. */
    public function schema(JsonSchema $schema): ?Type
    {
        return null;
    }

    /**
     * The abilities that the value asks `Check::allows()` for, each with its model, which the panel lists among its own.
     *
     * @return list<array{string, class-string<Model>}>
     */
    public function abilities(): array
    {
        return [];
    }

    /** @return list<string> What is wrong with the value's settings, which stops the application as it starts. */
    public function problems(): array
    {
        return [];
    }
}
