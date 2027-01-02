<?php

declare(strict_types=1);

namespace Halogen\Http;

use DateTimeInterface;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Files\RecordFiles;
use Halogen\Form\Field;
use Halogen\Form\Link;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\I18n\Translations;
use Halogen\RelatedValues\HeldValue;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\CellState;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\ResourceRecord;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\ImageColumn;
use Halogen\Table\ProgressColumn;
use Halogen\Table\TextColumn;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Date;

/**
 * The values of a record that the browser gets: those of the fields or the columns that its page declares, and no other.
 * An attribute that the model hides, such as a password, stays out even where a field names it.
 *
 * @internal
 */
#[Scoped]
final readonly class RecordValues
{
    public function __construct(private RecordFiles $files, private RelatedItems $items, private RelatedFields $related) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Column>  $columns
     * @param  array<string, CellState>  $links  Those of the cells that lead to a related record.
     * @param  array<string, mixed>  $loaded  The values that one call loaded for all the page's records.
     * @param  list<string>  $carried  The columns that the list's layouts read, beside those that it shows.
     */
    public function row(Resource $resource, Model $record, array $columns, array $links = [], Color|CustomColor|null $color = null, array $carried = [], array $loaded = [], Color|CustomColor|null $layoutColor = null): ResourceRecord
    {
        $sources = $descriptions = [];
        $cells = array_intersect_key($links, array_flip(array_map(fn (Column $column): string => $column->name(), $columns)));
        foreach ($columns as $column) {
            if (! array_key_exists($column->name(), $loaded) && ! $column->isLazy) {
                $sources[$column->name()] = $column->column;
            }
            $descriptions[] = $column->description?->name();
        }
        $values = [...$this->read($record, $sources, [...$carried, ...array_values(array_filter($descriptions, is_string(...)))]), ...$loaded];
        // Before the HTML of a value is made safe, so that a translation's is too.
        [$values, $locales] = $this->translated($record, array_values(array_map(fn (Column $column): string => $column->name(), array_filter($columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable))), $values);
        foreach ($columns as $column) {
            if ($column instanceof TextColumn && $column->rendersHtml() && (! $column->isLazy || array_key_exists($column->name(), $values))) {
                $values[$column->name()] = $column->render($values[$column->name()] ?? null);
            }
            $cell = $column->cell($record);
            if ($cell !== null) {
                $cells[$column->name()] = $cell->over($cells[$column->name()] ?? null);
            }
        }

        $maximums = [];
        foreach ($columns as $column) {
            if ($column instanceof ProgressColumn) {
                $source = $column->maximum;
                $maximums[$column->name()] = $column->maximumOf($record, $source instanceof ModelColumn ? $this->attributes($record, [$source->name()]) : []);
            }
        }

        // The list's images are files of its records, so each row's policy says who sees them.
        foreach ($columns as $column) {
            if ($column instanceof ImageColumn && ! $column->column instanceof Computed) {
                $values[$column->name()] = $this->files->images($resource, $record, $column, $values[$column->name()] ?? null);
            }
        }

        return $this->record($resource, $record, $values, $cells, $color, $locales, array_filter($maximums, fn (int|float|string|null $maximum): bool => $maximum !== null), layoutColor: $layoutColor);
    }

    /**
     * The values with those of the names in the language that the page shows, and the language of each that fell back to
     * another.
     *
     * @param  list<string>  $names
     * @param  array<string, mixed>  $values
     * @return array{array<string, mixed>, array<string, string>}
     */
    public function translated(Model $record, array $names, array $values): array
    {
        $translations = Translations::current();
        $locales = [];
        foreach ($names as $name) {
            $found = $translations->text($record, $name);
            $values[$name] = $found?->value;
            if ($found !== null && $found->locale !== $translations->shown()) {
                $locales[$name] = $found->locale;
            }
        }

        return [$values, $locales];
    }

    /**
     * What the sources hold of the record, by the name that each goes by, after its own attributes of the names.
     *
     * @param  array<string, ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed|RelatedTrend>  $sources
     * @param  list<string>  $names
     * @return array<string, mixed>
     */
    public function read(Model $record, array $sources, array $names = []): array
    {
        $own = array_filter($sources, fn (ModelColumn|RelatedColumn|Aggregate|Computed|RelatedTrend $source): bool => $source instanceof ModelColumn && ! ManagedResource::isOfJoinRow($source));
        $values = $this->attributes($record, [...array_keys($own), ...$names]);
        foreach (array_diff_key($sources, $own) as $name => $source) {
            $values[$name] = $source instanceof ModelColumn ? $this->ofJoinRow($record, $source->name()) : $this->of($record, $source);
        }

        return $values;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<mixed>  $entries  What the form's entries show on the operation's page.
     */
    public function form(Resource $resource, Model $record, array $fields, array $entries = [], Operation $operation = Operation::Edit): ResourceRecord
    {
        $values = $resource->mutateBeforeFill($record, $this->held($record, $fields));

        $rendered = $resource->resolveForm()->rendered($operation, $fields, $entries);

        return $this->record($resource, $record, [...$entries, ...$this->encode($fields, $this->hydrate($record, $fields, $values)), ...$rendered], isForm: true, version: RecordVersion::shown($resource, $record));
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public function fields(Model $record, array $fields): array
    {
        return $this->hydrate($record, $fields, $this->held($record, $fields));
    }

    /**
     * The fields whose value the record has and the form doesn't get, since the model hides it and no hook gives it.
     *
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<TModel>  $resource
     * @param  TModel  $record
     * @param  list<Field>  $fields
     * @return list<string>
     */
    public function withheld(Resource $resource, Model $record, array $fields): array
    {
        $hidden = array_values(array_filter(self::hidden($fields, $record), fn (string $name): bool => ! in_array($record->getAttributes()[$name] ?? null, [null, ''], true)));
        if ($hidden === []) {
            return [];
        }
        $filled = $resource->mutateBeforeFill($record, $this->held($record, $fields));

        return array_values(array_filter($hidden, fn (string $name): bool => in_array($filled[$name] ?? null, [null, []], true)));
    }

    /**
     * The fields of columns that the model hides, but the passwords, which no page gets.
     *
     * @param  array<Field>  $fields
     * @return list<string>
     */
    public static function hidden(array $fields, ?Model $record = null): array
    {
        $fields = array_filter($fields, fn (Field $field): bool => $field->column instanceof ModelColumn && ! $field->isInput() && ! $field->isWriteOnly() && $field->related === null
            && in_array($field->name(), ($record ?? $field->column->holder())->getHidden(), true));

        return array_values(array_map(fn (Field $field): string => $field->name(), $fields));
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public function encoded(Model $record, array $fields): array
    {
        return $this->encode($fields, $this->fields($record, $fields));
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

        // Laravel writes a date in UTC, where the application's midnight may be the day before, or in the cast's own format.
        foreach ($attributes as $name => $value) {
            $cast = ModelCast::of($record, $name);
            $date = $value === null || $cast === null || ! ModelCast::isDate($cast) ? null : $record->getAttribute($name);
            if ($date instanceof DateTimeInterface) {
                $attributes[$name] = ModelCast::isDay($cast) ? $date->format('Y-m-d') : Date::instance($date)->toJSON();
            }
        }

        return array_map(fn (mixed $value): mixed => is_int($value) ? RecordKey::of($value) : $value, $attributes);
    }

    /**
     * What an infolist shows, beside what names the record.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function viewed(Resource $resource, Model $record, EntryStates $states): ResourceRecord
    {
        /** @var array<string, string> $locales */
        $locales = $states->values->entries['$locales'] ?? [];

        return $this->record($resource, $record, [...$this->attributes($record, array_filter([(string) $resource->resolveRecordTitle()?->name()])), ...array_diff_key($states->values->entries, ['$locales' => true])], locales: $locales);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function title(Resource $resource, Model $record): ?string
    {
        $name = $resource->resolveRecordTitle()?->name();
        $title = self::titleUsing($resource, $record) ?? ($name === null || in_array($name, $resource->withheld(), true) ? null : $this->text($record, $name));

        return is_scalar($title) && $title !== '' ? (string) $title : null;
    }

    /** An attribute, such as the one that names the record, in the language that the page shows where it is translated. */
    public function text(Model $record, string $name): mixed
    {
        $translations = Translations::current();

        return $translations->translates($record, $name) ? $translations->text($record, $name)?->value : $this->attributes($record, [$name])[$name] ?? null;
    }

    /**
     * A closure may read a column that the resource withholds.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function titleUsing(Resource $resource, Model $record): ?string
    {
        return $resource->withheld() === [] ? $resource->recordTitleUsing($record) : null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $values
     * @param  array<string, CellState>  $cells
     * @param  array<string, string>  $locales  Of the values that fell back to another language.
     * @param  array<string, int|float|string>  $maximums
     */
    private function record(Resource $resource, Model $record, array $values, array $cells = [], Color|CustomColor|null $color = null, array $locales = [], array $maximums = [], bool $isForm = false, ?string $version = null, Color|CustomColor|null $layoutColor = null): ResourceRecord
    {
        $attributes = [$record->getKeyName() => RecordKey::of($record->getKey()), $record->getRouteKeyName() => RecordKey::of($record->getRouteKey()), ...$values];
        $name = (string) $resource->resolveRecordTitle()?->name();
        $isSent = array_key_exists($name, $attributes);
        // The form of a translated title holds one for each language.
        $isShown = $isSent && ! is_object($attributes[$name]) && ! is_array($attributes[$name]);
        $isTranslated = $isSent && ! $isShown && Translations::current()->translates($record, $name);
        $title = self::titleUsing($resource, $record) ?? match (true) {
            $isShown => null,
            // A hook may have changed the values.
            $isForm && $isTranslated => Translations::current()->textAmong((array) $attributes[$name], $record, $name),
            $isForm && ! $isSent && array_any($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name) => null,
            default => $this->title($resource, $record),
        } ?? ($isTranslated ? '' : null);

        /** @var array<string, mixed> $attributes */
        return new ResourceRecord(
            $attributes,
            title: $title ?? Absent::Property,
            cells: $cells === [] ? Absent::Property : new Map($cells),
            maxValues: $maximums === [] ? Absent::Property : new Map($maximums),
            color: $color ?? Absent::Property,
            layoutColor: $layoutColor ?? Absent::Property,
            locales: $locales === [] ? Absent::Property : new Map($locales),
            version: $version ?? Absent::Property,
        );
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    private function held(Model $record, array $fields): array
    {
        [$links, $lists] = [Links::of($fields), RelatedItems::of($fields)];
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $translated = array_values(array_map(fn (Field $field): string => $field->name(), array_filter($fields, fn (Field $field): bool => $field->isTranslatable())));
        $names = array_diff($names, $translated);

        return [
            ...array_combine($translated, array_map(fn (string $name): array => Translations::current()->all($record, $name), $translated)),
            ...$this->attributes($record, array_values(array_diff($names, array_keys($links), array_keys($lists), array_keys(RelatedFields::of($fields))))),
            ...$this->related($record, $fields),
            ...array_map(fn (Link $link): array => Links::keys($record, $link), $links),
            ...array_map(fn (Repeater|RelatedRecord $list): mixed => $list->withItems($this->items($record, $list)), $lists),
        ];
    }

    /**
     * The values that no column of the record holds, as JSON writes them.
     *
     * @param  array<Field>  $fields
     * @return array<string, mixed>
     */
    public function related(Model $record, array $fields): array
    {
        return Arr::map($this->related->held($record, $fields), fn (HeldValue $held, string $name): mixed => $this->attributes($held, [$name])[$name] ?? null);
    }

    /**
     * The items of related records, whose fields show the values of each.
     *
     * @param  Repeater<*>|RelatedRecord  $list
     * @return list<array<string, mixed>>
     */
    private function items(Model $record, Repeater|RelatedRecord $list): array
    {
        $form = $list->itemForms()[0];
        $names = ListField::namesOfFiles($form->fields);

        return array_map(fn (Model $row): array => [
            ...($form->key === null ? [] : [$form->key => RecordKey::of($row->getAttribute($form->key))]),
            ...$this->attributes($row, $names),
            ...$this->fields($row, $form->fields),
        ], $this->items->rows($record, $list));
    }

    /**
     * What the browser may have of the values, where a hook may have added one for a field that the user doesn't see.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function hydrate(Model $record, array $fields, array $values): array
    {
        $hydrated = [];
        foreach ($fields as $field) {
            if (! $field->isWriteOnly() && array_key_exists($field->name(), $values)) {
                $hydrated[$field->name()] = $field->fill($values[$field->name()], $record);
            }
        }

        return $hydrated;
    }

    private function ofJoinRow(Model $record, string $name): mixed
    {
        $row = $record->relationLoaded('pivot') ? $record->getRelation('pivot') : null;

        return $row instanceof Model ? $this->attributes($row, [$name])[$name] ?? null : null;
    }

    public function computed(mixed $value): mixed
    {
        return match (true) {
            is_int($value) => RecordKey::of($value),
            $value instanceof DateTimeInterface => Date::instance($value)->toJSON(),
            default => $value,
        };
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function encode(array $fields, array $values): array
    {
        foreach ($fields as $field) {
            if (array_key_exists($field->name(), $values)) {
                $values[$field->name()] = $field->encode($values[$field->name()]);
            }
        }

        return $values;
    }

    /** @param RelatedColumn<*, mixed>|Aggregate|Computed|RelatedTrend $source */
    public function of(Model $record, RelatedColumn|Aggregate|Computed|RelatedTrend $source): mixed
    {
        return match (true) {
            $source instanceof RelatedColumn => $this->ofRelated($record, $source),
            $source instanceof Aggregate => $this->ofAggregate($record, $source),
            // What `RelatedTrends` loaded.
            $source instanceof RelatedTrend => $record->getAttribute($source->name()),
            default => $this->computed(($source->state)($record)),
        };
    }

    // The related model's casts read the value that the database picked of its column.
    private function ofAggregate(Model $record, Aggregate $aggregate): mixed
    {
        $column = $aggregate->picked();
        if ($column === null) {
            return $aggregate->read($record);
        }
        $related = $column->holder()->newInstance()->setRawAttributes([$column->name() => $aggregate->read($record)]);

        return $this->attributes($related, [$column->name()])[$column->name()] ?? null;
    }

    /** @param RelatedColumn<*, mixed> $column */
    private function ofRelated(Model $record, RelatedColumn $column): mixed
    {
        $related = $record->getAttribute($column->relation());
        $value = fn (Model $one): mixed => $this->text($one, $column->name());

        return match (true) {
            $related instanceof Model => $value($related),
            $related instanceof Collection => $related->map($value)->whereNotNull()->values()->all(),
            default => null,
        };
    }
}
