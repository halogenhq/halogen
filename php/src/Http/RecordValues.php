<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ResourceRecord;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * The values of a record that the browser gets: those of the fields or the columns that its page declares, and no other.
 * An attribute that the model hides, such as a password, stays out even where a field names it.
 *
 * @internal
 */
final readonly class RecordValues
{
    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Column>  $columns
     */
    public function row(Resource $resource, Model $record, array $columns): ResourceRecord
    {
        $values = $this->attributes($record, array_map(
            fn (Column $column): string => $column->column->name(),
            array_values(array_filter($columns, fn (Column $column): bool => ! $column->column instanceof RelatedColumn)),
        ));
        foreach ($columns as $column) {
            if ($column->column instanceof RelatedColumn) {
                $values[$column->name()] = $this->related($record, $column->column);
            }
        }

        return $this->record($resource, $record, $values);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     */
    public function form(Resource $resource, Model $record, array $fields): ResourceRecord
    {
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        // What the hook adds for a field that the user doesn't see stays out too.
        $values = array_intersect_key($resource->mutateBeforeFill($record, $this->attributes($record, $names)), array_flip($names));

        return $this->record($resource, $record, [...$values, 'version' => RecordVersion::of($resource, $record)]);
    }

    /**
     * @param  list<string>  $names
     * @return array<string, mixed>
     */
    public function attributes(Model $record, array $names): array
    {
        $shown = (clone $record)->setVisible($names)->setAppends([])->unsetRelations();

        /** @var array<string, mixed> $attributes */
        $attributes = $names === [] ? [] : $shown->attributesToArray();

        return array_map(fn (mixed $value): mixed => is_int($value) ? RecordKey::of($value) : $value, $attributes);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function title(Resource $resource, Model $record): ?string
    {
        $name = $resource->resolveRecordTitle()?->name();
        $title = $name === null ? null : ($this->attributes($record, [$name])[$name] ?? null);

        return is_scalar($title) && $title !== '' ? (string) $title : null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    private function record(Resource $resource, Model $record, array $values): ResourceRecord
    {
        return new ResourceRecord(
            [$record->getKeyName() => RecordKey::of($record->getKey()), $record->getRouteKeyName() => RecordKey::of($record->getRouteKey()), ...$values],
            title: $this->title($resource, $record) ?? Absent::Property,
        );
    }

    /** @param RelatedColumn<*, mixed> $column */
    private function related(Model $record, RelatedColumn $column): mixed
    {
        $related = $record->getAttribute($column->relation());
        $value = fn (Model $one): mixed => $this->attributes($one, [$column->name()])[$column->name()] ?? null;

        return match (true) {
            $related instanceof Model => $value($related),
            $related instanceof Collection => $related->map($value)->all(),
            default => null,
        };
    }
}
