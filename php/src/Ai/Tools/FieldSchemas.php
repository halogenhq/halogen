<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\RichEditor;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormRules;
use Halogen\Http\ListTable;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\Records\Exposed;
use Halogen\Records\JsonSchemas;
use Halogen\Records\ProgramRecords;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\DateFilter;
use Halogen\Schema\DateRange;
use Halogen\Schema\Filter as ShownFilter;
use Halogen\Schema\Operation;
use Halogen\Schema\QueryFilter;
use Halogen\Schema\SelectFilter;
use Halogen\Schema\TernaryFilter;
use Halogen\Schema\TrashedFilter;
use Halogen\Table\CustomFilter;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Illuminate\Database\Eloquent\Model;

/**
 * What the values of a resource's fields and filters are, as JSON Schema in the user's words.
 *
 * @internal
 *
 * @phpstan-type JsonSchema array<string, mixed>
 */
final readonly class FieldSchemas
{
    // The keyword of JSON Schema for what a component's property bounds.
    private const array BOUNDS = ['maxLength' => 'maxLength', 'minLength' => 'minLength', 'maxValue' => 'maximum', 'minValue' => 'minimum', 'maxItems' => 'maxItems', 'minItems' => 'minItems'];

    private const array FORMATS = ['email' => 'email', 'url' => 'uri'];

    public function __construct(private ResourceAccess $access, private RecordForm $form, private ActionForm $actionForm, private ActionSchema $actions) {}

    /**
     * The fields that the user sees, which a program may read or write.
     *
     * @return array<string, array{Field, JsonSchema}> By name.
     */
    public function fields(Exposed $at): array
    {
        $fields = $this->seen($at->resource);

        return array_map(fn (Field $field): array => [$field, $this->field($field, $this->shown($at->resource, $fields))], $fields);
    }

    /** @return JsonSchema|null Null for a create that needs what only the panel's pages fill. */
    public function input(Exposed $at, Operation $operation): ?array
    {
        if (ProgramRecords::requiredOfPages($at, $operation) !== []) {
            return null;
        }
        if ($at->access->input !== null) {
            return JsonSchemas::ofInput($at->access::inputOf($at->access->input));
        }
        $fields = $this->seen($at->resource);
        $shown = $this->shown($at->resource, $fields);
        $written = array_filter(FormRules::writable(array_values($fields), $operation, $at->resource->resolveForm()->fields), fn (Field $field): bool => ! ProgramRecords::isOfPages($field));

        // An update keeps what it leaves out, unless nothing holds what the record was.
        return $this->object($written, $shown, $operation === Operation::Create || ! $at->resource->hasPages(), $operation);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return JsonSchema Of what the action's modal takes.
     */
    public function action(Resource $resource, BoundAction $action): array
    {
        $fields = array_values(array_filter($this->actionForm->fields($resource, $action), fn (Field $field): bool => ! $field instanceof FileUpload && ! RecordForm::isCurrentPassword($field)));
        $components = $this->actions->one($resource, $action)->schema;

        return $this->object($fields, ShownComponents::in($components, self::names($fields)), true, Operation::Create);
    }

    /**
     * @param  list<Field>  $fields  Those of a relation's join row.
     * @return JsonSchema
     */
    public function joinRow(array $fields): array
    {
        return $this->object($fields, ShownComponents::in(array_map(fn (Field $field) => $field->toSchema(), $fields), self::names($fields)), true, Operation::Create);
    }

    /**
     * @param  (Closure(class-string<Model>): (string|null))|null  $resourceOf  The resource whose records' keys a model's are, where the program reads it.
     * @return JsonSchema Of the list's filters by name.
     */
    public function filters(ListTable $table, ?Closure $resourceOf = null): array
    {
        $schemas = [];
        foreach ($table->filters as $filter) {
            $shown = $filter->toSchema();
            $schema = $this->filter($filter, $shown);
            if ($schema !== null) {
                $related = $shown instanceof SelectFilter && $filter->column instanceof RelatedColumn && $filter->column->keyName() === $filter->column->holder()->getRouteKeyName()
                    ? $resourceOf?->__invoke($filter->column->holder()::class)
                    : null;
                $schemas[$filter->name] = [...$schema, 'title' => $filter->label, ...($related === null ? [] : ['description' => "The key of a `{$related}` record."])];
            }
        }

        return JsonSchemas::object($schemas, []);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, Field> By name.
     */
    private function seen(Resource $resource): array
    {
        $fields = [];
        foreach ($this->form->fields($resource, null) as $field) {
            if (! RecordForm::isCurrentPassword($field) && ! $resource->withholds($field->name(), $field->column)) {
                $fields[$field->name()] = $field;
            }
        }

        return $fields;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, Field>  $fields
     */
    private function shown(Resource $resource, array $fields): ShownComponents
    {
        return ShownComponents::in($resource->resolveForm()->toSchema($this->access->form($resource, array_values($fields), null)), array_keys($fields));
    }

    /**
     * @param  array<Field>  $fields
     * @return JsonSchema
     */
    private function object(array $fields, ShownComponents $shown, bool $tellsRequired, Operation $operation): array
    {
        $properties = $required = [];
        foreach ($fields as $field) {
            $properties[$field->name()] = $this->field($field, $shown, $operation);
            if ($tellsRequired && $field->requiresOn($operation) && $field->defaults() === []) {
                $required[] = $field->name();
            }
        }

        return JsonSchemas::object($properties, $required);
    }

    /** @return JsonSchema */
    private function field(Field $field, ShownComponents $shown, ?Operation $operation = null): array
    {
        $props = $shown->props($field->name());
        $label = $props['label'] ?? null;
        $title = ['title' => is_string($label) && $label !== '' ? $label : $field->resolvedLabel()];
        $schema = $operation === null ? JsonSchemas::ofField($field) : JsonSchemas::ofWritten($field, $operation);
        $helper = $props['helperText'] ?? null;
        $said = array_filter([is_string($helper) ? $helper : null, $field->valueDescription()], is_string(...));
        $about = $said === [] ? [] : ['description' => implode(' ', $said)];
        $options = $shown->options($field->name());
        if ($options !== []) {
            $isList = ($schema['type'] ?? null) === 'array' || ($props['multiple'] ?? false) === true;
            $items = is_array($schema['items'] ?? null) ? $schema['items'] : [];
            $choices = self::choices($options, $isList ? $items : $schema);

            return $isList
                ? [...$title, ...$about, 'type' => 'array', 'items' => ['oneOf' => $choices]]
                : [...$title, ...$about, 'oneOf' => $field->mayWriteNull() ? [...$choices, ['type' => 'null']] : $choices];
        }
        $limits = [];
        // A rich editor's lengths count its text, which the markup makes longer.
        foreach ($field instanceof RichEditor ? [] : self::BOUNDS as $prop => $keyword) {
            if (is_int($props[$prop] ?? null) || is_float($props[$prop] ?? null)) {
                $limits[$keyword] = $props[$prop];
            }
        }
        $format = self::FORMATS[is_string($props['type'] ?? null) ? $props['type'] : ''] ?? null;
        $limits += $format === null ? [] : ['format' => $format];
        if ($field->isTranslatable()) {
            return [...$title, ...$about, ...$schema, ...JsonSchemas::ofLanguages($limits)];
        }
        $schema = [...$schema, ...$limits];

        return [
            ...$title,
            ...$about,
            ...($field->mayWriteNull() ? JsonSchemas::nullable($schema) : $schema),
            ...(isset($props['default']) ? ['default' => $props['default']] : []),
            ...($field->isWriteOnly() ? ['writeOnly' => true] : []),
        ];
    }

    /** @return JsonSchema|null Null for a query builder, whose rules nest. */
    private function filter(Filter $filter, ShownFilter $shown): ?array
    {
        $either = fn (string|Absent $on, string|Absent $off): array => ['oneOf' => [self::choice(true, $on), self::choice(false, $off)]];

        return match (true) {
            $shown instanceof SelectFilter => $this->select($filter, $shown),
            $shown instanceof TernaryFilter => $either($shown->trueLabel, $shown->falseLabel),
            $shown instanceof TrashedFilter => $either('With deleted records', 'Only deleted records'),
            $shown instanceof DateFilter => [
                'anyOf' => [
                    ['type' => 'string', 'enum' => array_column(DateRange::cases(), 'value')],
                    ['type' => 'string', 'pattern' => sprintf('^(?:(?:%1$s)?\.\.(?:%1$s)?)$', '[0-9]{4}-[0-9]{2}-[0-9]{2}'.($shown->time === true ? '(?:T[0-9]{2}:[0-9]{2})?' : ''))],
                ],
                'description' => 'A range that moves with today, or the range `from..until`, inclusive, either end of which may be left out.',
            ],
            $filter instanceof FormFilter => $this->object($filter->shownFields(), ShownComponents::in($shown, array_map(fn (Field $field): string => $field->name(), $filter->shownFields())), true, Operation::Create),
            $filter instanceof CustomFilter => JsonSchemas::ofInput($filter->inputClass()),
            $shown instanceof QueryFilter => ['const' => true],
            default => null,
        };
    }

    /** @return JsonSchema One of the options, or without any a value of the column or a related record's key. */
    private function select(Filter $filter, SelectFilter $shown): array
    {
        $value = $filter->column === null ? ['type' => 'string'] : ['type' => ['string', 'integer']];
        $options = $shown->options instanceof Absent ? [] : $shown->options->entries;
        $choices = [];
        foreach ($options as $option => $label) {
            $choices[] = self::choice((string) $option, $label);
        }
        $empty = $shown->emptyOption === true ? [self::choice('__empty', $shown->emptyOptionLabel instanceof Absent ? 'None' : $shown->emptyOptionLabel)] : [];
        $schema = match (true) {
            $choices !== [] && ! $filter->column instanceof RelatedColumn => ['oneOf' => [...$choices, ...$empty]],
            $empty !== [] => ['anyOf' => [$value, ...$empty]],
            default => $value,
        };

        return $shown->multiple === true ? ['type' => 'array', 'items' => $schema] : $schema;
    }

    /**
     * @param  array<string>  $options  By their value's text.
     * @param  array<mixed>  $schema  Of the field's own type, which the values are of.
     * @return list<JsonSchema>
     */
    private static function choices(array $options, array $schema): array
    {
        $type = $schema['type'] ?? null;
        $values = is_array($schema['enum'] ?? null) ? $schema['enum'] : [];
        $isTyped = array_any(['integer', 'number', 'boolean'], fn (string $one): bool => $type === $one || is_array($type) && in_array($one, $type, true)) || array_any($values, fn (mixed $value): bool => is_int($value));
        $choices = [];
        foreach ($options as $text => $label) {
            $typed = $isTyped ? json_decode((string) $text) : null;
            $choices[] = self::choice(is_scalar($typed) ? $typed : (string) $text, $label);
        }

        return $choices;
    }

    /** @return JsonSchema */
    private static function choice(bool|float|int|string $value, string|Absent $label): array
    {
        return ['const' => $value, ...(is_string($label) && $label !== '' ? ['title' => $label] : [])];
    }

    /**
     * @param  array<Field>  $fields
     * @return array<string>
     */
    private static function names(array $fields): array
    {
        return array_map(fn (Field $field): string => $field->name(), $fields);
    }
}
