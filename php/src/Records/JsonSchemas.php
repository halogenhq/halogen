<?php

declare(strict_types=1);

namespace Halogen\Records;

use BackedEnum;
use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\TextEntry;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\ListField;
use Halogen\Http\FormRules;
use Halogen\Http\Links;
use Halogen\I18n\Translations;
use Halogen\RelatedValues\HeldValue;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\RelatedValue;
use Halogen\Schema\Operation;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\TextColumn;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\JsonSchemaTypeFactory;
use JsonSerializable;
use ReflectionClass;
use ReflectionNamedType;
use ReflectionProperty;
use stdClass;

/**
 * What programs read and write, as JSON Schema 2020-12. It is one for every user, so it names what only some of them see.
 *
 * @internal
 *
 * @phpstan-type JsonSchema array<string, mixed>
 */
final class JsonSchemas
{
    // In the language that the page shows, or the one that it falls back to.
    private const array SHOWN_TRANSLATION = ['type' => ['string', 'null']];

    /** @return JsonSchema Of a row of the list. */
    public static function row(Exposed $at): array
    {
        $of = $at->represented();
        if ($of !== null) {
            return self::ofClass($of);
        }
        $columns = array_values(array_filter($at->resource->resolveTable()->columns, fn (Column $column): bool => $at->tellsColumn($column) && ! $at->resource->withholds($column->name(), $column->column)));

        return self::attributes($at, array_combine(
            array_map(fn (Column $column): string => $column->name(), $columns),
            array_map(fn (Column $column): array => $column instanceof TextColumn && $column->isTranslatable ? self::SHOWN_TRANSLATION : self::ofSource($at->resource->model(), $column->column), $columns),
        ));
    }

    /** @return JsonSchema Of a record that a program reads or wrote. */
    public static function record(Exposed $at): array
    {
        $of = $at->represented();
        if ($of !== null) {
            return self::ofClass($of);
        }
        $infolist = $at->resource->resolveInfolist();
        $values = [];
        foreach ($infolist === null ? [] : $infolist->entries as $entry) {
            if ($at->tellsEntry($entry) && ! $at->resource->withholds($entry->name(), $entry->column)) {
                $values[$entry->name()] = $entry instanceof TextEntry && $entry->isTranslatable ? self::SHOWN_TRANSLATION : self::ofSource($at->resource->model(), $entry->column);
            }
        }
        foreach ($infolist === null ? $at->resource->resolveForm()->fields : [] as $field) {
            if (! $field->isWriteOnly() && ! $field->isInput() && ! ($field instanceof FileUpload && ! $field->storage()->isPublic()) && ! $at->resource->withholds($field->name(), $field->column)) {
                $values[$field->name()] = $field->isTranslatable() ? self::ofField($field) : self::nullable(self::ofField($field));
            }
        }

        return self::attributes($at, $values);
    }

    /** @return JsonSchema Of what creates or updates a record. */
    public static function input(Exposed $at, Operation $operation): array
    {
        if ($at->access->input !== null) {
            return self::ofInput($at->access::inputOf($at->access->input));
        }
        $all = $at->resource->resolveForm()->fields;
        $seen = array_filter($all, fn (Field $field): bool => ! ProgramRecords::isOfPages($field) && ! $at->resource->withholds($field->name(), $field->column));

        // An update keeps what it leaves out, unless nothing holds what the record was.
        return self::ofFields(FormRules::writable($seen, $operation, $all), $operation === Operation::Create || ! $at->resource->hasPages(), $operation);
    }

    /**
     * @param  array<Field>  $fields
     * @return JsonSchema
     */
    public static function ofFields(array $fields, bool $tellsRequired = true, Operation $operation = Operation::Create): array
    {
        $properties = $required = [];
        foreach ($fields as $field) {
            $isRequired = $field->requiresOn($operation);
            $schema = self::ofWritten($field, $operation);
            $said = $field->valueDescription();
            if ($field instanceof FileUpload && ! $field->storage()->isPublic()) {
                $schema = ['type' => ['string', 'array'], 'maxItems' => 0];
                $said = 'A read gives a private file as `null`, and `[]` removes it';
            }
            $properties[$field->name()] = ['description' => $field->resolvedLabel().($said === null ? '' : ". {$said}"), ...($isRequired || $field->isTranslatable() ? $schema : self::nullable($schema))];
            if ($isRequired && $field->defaults() === []) {
                $required[] = $field->name();
            }
        }

        return self::object($properties, $tellsRequired ? $required : []);
    }

    /**
     * @param  class-string<Input>  $input
     * @return JsonSchema
     */
    public static function ofInput(string $input): array
    {
        $optional = InputClass::optional($input);
        $properties = array_map(self::ofType(...), InputClass::types($input));
        foreach (array_keys(array_filter($optional)) as $name) {
            $properties[$name] = self::nullable($properties[$name]);
        }

        return self::object($properties, array_keys(array_filter($optional, fn (bool $isOptional): bool => ! $isOptional)));
    }

    /**
     * The public properties of an object that `json_encode()` writes. One that writes itself tells nothing.
     *
     * @param  class-string  $class
     * @return JsonSchema
     */
    public static function ofClass(string $class): array
    {
        if (is_a($class, JsonSerializable::class, true) || is_a($class, Arrayable::class, true)) {
            return ['type' => 'object'];
        }
        $properties = [];
        foreach ((new ReflectionClass($class))->getProperties(ReflectionProperty::IS_PUBLIC) as $property) {
            if (! $property->isStatic()) {
                $type = $property->getType();
                $schema = self::ofType($type instanceof ReflectionNamedType ? $type->getName() : null);
                $properties[$property->getName()] = $type?->allowsNull() ? self::nullable($schema) : $schema;
            }
        }

        return self::object($properties, array_keys($properties));
    }

    /**
     * @param  array<string, JsonSchema>  $values
     * @return JsonSchema
     */
    private static function attributes(Exposed $at, array $values): array
    {
        $model = new ($at->resource->model());
        $names = array_diff(array_filter([$model->getKeyName(), $model->getRouteKeyName(), $at->resource->resolveRecordTitle()?->name()]), $at->access->withheld);
        $keys = array_combine($names, array_map(fn (string $name): array => Translations::current()->translates($model, $name) ? self::SHOWN_TRANSLATION : self::ofColumn($model, $name), $names));

        return ['type' => 'object', 'properties' => (object) [...$keys, ...$values]];
    }

    /**
     * @param  class-string<Model>  $model
     * @param  ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed|RelatedTrend  $source
     * @return JsonSchema
     */
    private static function ofSource(string $model, ModelColumn|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $source): array
    {
        return match (true) {
            $source instanceof ModelColumn => self::nullable(self::ofColumn(new $model, $source->name())),
            $source instanceof RelatedColumn => Translations::current()->translates($source->holder(), $source->name()) ? self::SHOWN_TRANSLATION : self::nullable(self::ofColumn($source->holder(), $source->name())),
            $source instanceof Aggregate && $source->picked() !== null => self::nullable(self::ofColumn($source->picked()->holder(), $source->picked()->name())),
            $source instanceof Aggregate => ['type' => ['number', 'string', 'null']],
            $source instanceof RelatedTrend => ['type' => ['array', 'null'], 'items' => ['type' => 'number']],
            default => [],
        };
    }

    /** @return JsonSchema With the languages that a write needs of a translatable field. */
    public static function ofWritten(Field $field, Operation $operation): array
    {
        $schema = self::ofField($field);
        $needed = $field->isTranslatable() ? $field->neededLocales() : [];
        if ($needed === [] && $field->isTranslatable() && $field->requiresOn($operation)) {
            $needed = array_filter([Translations::current()->first()]);
        }

        return $needed === [] ? $schema : [...$schema, 'required' => $needed];
    }

    /**
     * @param  JsonSchema  $limits  Those of each text.
     * @return JsonSchema
     */
    public static function ofLanguages(array $limits = []): array
    {
        return ['type' => 'object', 'properties' => (object) array_fill_keys(Translations::current()->locales(), ['type' => ['string', 'null'], ...$limits])];
    }

    /** @return JsonSchema */
    public static function ofField(Field $field): array
    {
        if ($field->related !== null) {
            return self::ofRelated($field->name(), $field->related);
        }
        if ($field->isTranslatable()) {
            return self::ofLanguages();
        }
        if ($field instanceof ListField) {
            $forms = array_map(fn ($form): array => $form->block === null
                ? self::ofFields($form->form->fields)
                : self::object(['type' => ['const' => $form->block], 'data' => self::ofFields($form->form->fields)], ['type', 'data']), $field->itemForms());

            return ['type' => 'array', 'items' => count($forms) === 1 ? $forms[0] : ['oneOf' => $forms]];
        }
        if (Links::of([$field]) !== []) {
            return ['type' => 'array', 'items' => ['type' => ['string', 'integer']]];
        }
        if ($field->column instanceof ModelColumn && $field->column->isInput) {
            return [];
        }
        $holder = $field->column->model();

        return is_a($holder, Input::class, true)
            ? self::ofType(InputClass::types($holder)[$field->name()] ?? null)
            : (is_a($holder, Model::class, true) ? self::ofColumn(new $holder, $field->column->name()) : []);
    }

    /**
     * @param  RelatedValue<Model, mixed>  $value
     * @return JsonSchema
     */
    private static function ofRelated(string $name, RelatedValue $value): array
    {
        $said = $value->schema(new JsonSchemaTypeFactory)?->toArray();

        return $said ?? ($value instanceof OffersOptions
            ? ['type' => 'array', 'items' => ['type' => 'string']]
            : self::ofColumn(HeldValue::of($name, $value->cast()), $name));
    }

    /** @return JsonSchema */
    private static function ofColumn(Model $model, string $name): array
    {
        if ($name === $model->getKeyName()) {
            return ['type' => $model->getKeyType() === 'int' ? 'integer' : 'string'];
        }
        $cast = ModelCast::of($model, $name);
        $enum = ModelCast::enum($cast);
        if ($cast === null) {
            return [];
        }
        if ($enum !== null) {
            return $enum === $cast ? self::ofType($enum) : ['type' => 'array', 'items' => self::ofType($enum)];
        }

        return match (ValueKind::ofCast($cast)) {
            ValueKind::Text => ['type' => 'string'],
            ValueKind::Number => match (true) {
                ModelCast::isInteger($cast) => ['type' => 'integer'],
                str_starts_with(strtolower($cast), 'decimal') => ['type' => ['string', 'number']],
                default => ['type' => 'number'],
            },
            ValueKind::Boolean => ['type' => 'boolean'],
            ValueKind::Date => ['type' => 'string', 'format' => ModelCast::isDay($cast) ? 'date' : 'date-time'],
            default => [],
        };
    }

    /** @return JsonSchema */
    private static function ofType(?string $type): array
    {
        return match (true) {
            $type === null => [],
            is_a($type, BackedEnum::class, true) => ['enum' => array_map(fn (BackedEnum $case): int|string => $case->value, $type::cases())],
            is_a($type, DateTimeInterface::class, true) => ['type' => 'string', 'format' => 'date-time'],
            is_a($type, Input::class, true) => self::ofInput($type),
            $type !== stdClass::class && class_exists($type) => self::ofClass($type),
            default => match ($type) {
                'int' => ['type' => 'integer'],
                'float' => ['type' => 'number'],
                'bool' => ['type' => 'boolean'],
                'string' => ['type' => 'string'],
                default => [],
            },
        };
    }

    /**
     * @param  JsonSchema  $schema
     * @return JsonSchema
     */
    public static function nullable(array $schema): array
    {
        return match (true) {
            is_string($schema['type'] ?? null) && ! isset($schema['properties']) => [...$schema, 'type' => [$schema['type'], 'null']],
            is_array($schema['type'] ?? null) => [...$schema, 'type' => in_array('null', $schema['type'], true) ? $schema['type'] : [...$schema['type'], 'null']],
            isset($schema['enum']) && is_array($schema['enum']) => [...$schema, 'enum' => [...$schema['enum'], null]],
            $schema === [] => [],
            default => ['oneOf' => [$schema, ['type' => 'null']]],
        };
    }

    /**
     * @param  array<string, JsonSchema>  $properties
     * @param  list<string>  $required
     * @return JsonSchema
     */
    public static function object(array $properties, array $required): array
    {
        $properties = array_map(fn (array $schema): array|object => $schema === [] ? new stdClass : $schema, $properties);

        return ['type' => 'object', 'properties' => (object) $properties, ...($required === [] ? [] : ['required' => $required]), 'additionalProperties' => false];
    }
}
