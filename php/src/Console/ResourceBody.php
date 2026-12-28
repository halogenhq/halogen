<?php

declare(strict_types=1);

namespace Halogen\Console;

use BackedEnum;
use Closure;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Checkbox;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Schema\Operation;
use Halogen\Table\IconColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Support\Str;
use ReflectionClass;
use ReflectionMethod;
use ReflectionNamedType;

/**
 * The fields, the columns and the filters that a model's table gives its resource.
 *
 * @internal
 *
 * @phpstan-type TableColumn array{name: string, type: string, type_name: string, nullable: bool, default: mixed, auto_increment: bool, generation: array{type: string, expression: string|null}|null}
 */
final class ResourceBody
{
    // The database or the framework writes them.
    private const array UNWRITTEN = ['created_at', 'updated_at', 'deleted_at', 'remember_token', 'email_verified_at', 'two_factor_confirmed_at'];

    private const array NAMED = [
        Checkbox::class, DateTimePicker::class, IconColumn::class, Operation::class, Select::class, SelectFilter::class, TernaryFilter::class, Textarea::class, TextColumn::class, TextInput::class, TimePicker::class,
    ];

    private const array TITLES = ['name', 'title'];

    /** @var list<string> */
    public private(set) array $fields = [];

    /** @var list<string> */
    public private(set) array $columns = [];

    /** @var list<string> */
    public private(set) array $filters = [];

    /** @var list<string> What the resource leaves out, and why. */
    public private(set) array $skipped = [];

    /** @var array<string, array{Model, string}> The related model of each key that no select writes, for want of its resource, and the select's argument. */
    public private(set) array $unlisted = [];

    public readonly ?string $title;

    /** Whether the database holds the title as the text that the user reads. */
    public readonly bool $isTitleSearchable;

    /** @var array<string, BelongsTo<Model, Model>> By foreign key. */
    private readonly array $relations;

    /** @var array<string, string> The relation of each column that a polymorphic one keeps. */
    private readonly array $morphs;

    /** @var list<string> */
    private readonly array $unique;

    /**
     * @param  Closure(Model): bool  $isListed  Whether the panel has a resource of the model.
     * @param  list<string>  $filled  Columns that the form and the table have no need of, since a relation fills them in.
     * @param  string|null  $title  The column that labels a record, rather than the one that its name gives away.
     */
    public function __construct(private readonly Model $model, private readonly string $variable, private readonly Closure $isListed, array $filled = [], ?string $title = null)
    {
        $schema = $model->getConnection()->getSchemaBuilder();
        $columns = $schema->getColumns($model->getTable());
        $this->title = $title ?? self::titleOf($model);
        $this->isTitleSearchable = $this->title !== null && in_array(ModelCast::of($model, $this->title), [null, 'string'], true)
            && array_any($columns, fn (array $column): bool => $column['name'] === $this->title && ValueKind::ofColumn($column) === ValueKind::Text);
        $this->unique = array_merge([], ...array_map(
            fn (array $index): array => $index['unique'] && ! $index['primary'] && count($index['columns']) === 1 ? $index['columns'] : [],
            $schema->getIndexes($model->getTable()),
        ));
        [$this->relations, $this->morphs] = $this->relations();
        foreach (array_filter($columns, fn (array $column): bool => ! in_array($column['name'], $filled, true)) as $column) {
            $this->add($column);
        }
    }

    /** @return list<class-string> */
    public function imports(): array
    {
        $code = implode("\n", [...$this->fields, ...$this->columns, ...$this->filters]);

        return array_values(array_filter(self::NAMED, fn (string $class): bool => preg_match('/\b'.class_basename($class).'::/', $code) === 1));
    }

    public static function property(string $variable, string $column): string
    {
        return preg_match('/^[A-Za-z_\x80-\xff][\w\x80-\xff]*$/D', $column) === 1
            ? "\${$variable}->{$column}"
            : "\${$variable}->{".var_export($column, true).'}';
    }

    /** @param TableColumn $column */
    private function add(array $column): void
    {
        $name = $column['name'];
        $cast = ModelCast::of($this->model, $name);
        $at = self::property($this->variable, $name);
        $isUnwritten = in_array($name, self::UNWRITTEN, true);

        if ($name === $this->model->getKeyName() && ($column['auto_increment'] || $this->model->usesUniqueIds())) {
            $this->columns[] = $this->call(TextColumn::class, $at)."->label('ID')->sortable()";

            return;
        }
        if ($name === 'password' || $cast === 'hashed') {
            $this->password($name, $at, $cast);

            return;
        }
        if (in_array($name, $this->model->getHidden(), true)) {
            if (! $isUnwritten) {
                $this->skip($name, 'the model hides it');
            }

            return;
        }
        if (isset($this->morphs[$name])) {
            $this->skip($name, "the polymorphic relation {$this->morphs[$name]}() keeps it");

            return;
        }
        if (method_exists($this->model, $name) && ! isset($this->relations[$name])) {
            $this->skip($name, "the model has a method of its name, which hides the column from \${$this->variable}->{$name}");

            return;
        }

        [$field, $shown] = isset($this->relations[$name])
            ? $this->related($this->relations[$name], $column, $at)
            : $this->attribute($column, $cast, $at);
        if ($field === null && $shown === null) {
            return;
        }
        if ($isUnwritten || $column['generation'] !== null) {
            $this->columns[] = $shown.($isUnwritten ? '->toggleableHiddenByDefault()' : '');

            return;
        }
        if ($field !== null) {
            $this->fields[] = $field
                .($this->isRequired($column, $cast) ? '->required()' : '')
                .(in_array($name, $this->unique, true) ? '->unique()' : '');
        }
        if ($shown !== null) {
            $this->columns[] = $shown;
        }
    }

    private function password(string $name, string $at, ?string $cast): void
    {
        if ($cast !== 'hashed') {
            $this->skip($name, "the form would store it as the user types it. Cast it to 'hashed' in the model");

            return;
        }
        $this->fields[] = $this->call(TextInput::class, $at).'->password()->requiredOn(Operation::Create)';
    }

    /**
     * @param  BelongsTo<Model, Model>  $relation
     * @param  TableColumn  $column
     * @return array{string, string}
     */
    private function related(BelongsTo $relation, array $column, string $at): array
    {
        $name = $column['name'];
        $nullable = $column['nullable'] ? '->nullable()' : '';
        $title = self::titleOf($relation->getRelated());
        $isText = ModelCast::of($this->model, $name) === null && $relation->getRelated()->getKeyType() === 'string';
        $key = $this->call(TextInput::class, $at).($isText || ModelCast::of($this->model, $name) !== null ? '' : '->integer()').$nullable;
        if ($title === null) {
            return [$key, $this->call(TextColumn::class, $at).'->sortable()'];
        }
        $at = self::property($this->variable, $relation->getRelationName())."->{$title}";
        $shown = $this->call(TextColumn::class, $at, 'relationship');
        if (! ($this->isListed)($relation->getRelated())) {
            $this->unlisted[$name] = [$relation->getRelated(), $at];

            return [$key, $shown];
        }

        $this->filters[] = $this->call(SelectFilter::class, $at, 'relationship');

        return [$this->call(Select::class, $at, 'relationship').$nullable, $shown];
    }

    /**
     * @param  TableColumn  $column
     * @return array{string|null, string|null}
     */
    private function attribute(array $column, ?string $cast, string $at): array
    {
        $name = $column['name'];
        if ($cast !== null && is_a($cast, BackedEnum::class, true)) {
            $this->filters[] = $this->call(SelectFilter::class, $at, 'enum');

            return [$this->call(Select::class, $at, 'enum').($column['nullable'] ? '->nullable()' : ''), $this->call(TextColumn::class, $at, 'enum').'->badge()->sortable()'];
        }
        if ($cast !== null && Str::startsWith($cast, 'encrypted')) {
            $this->skip($name, 'the model encrypts it');

            return [null, null];
        }
        $kind = $cast === null ? ValueKind::ofColumn($column) : ValueKind::ofCast($cast);
        if ($cast === null && strtolower($column['type_name']) === 'time') {
            return [$this->call(TimePicker::class, $at), $this->call(TextColumn::class, $at).'->sortable()'];
        }
        // Uncast, the driver gives a time as text and a boolean as a number.
        if ($cast === null && ($kind === ValueKind::Boolean || $kind === ValueKind::Date)) {
            $needed = match (true) {
                $kind === ValueKind::Boolean => 'boolean',
                $column['type_name'] === 'date' => 'date',
                default => 'datetime',
            };
            $this->skip($name, "cast it to '{$needed}' in the model");

            return [null, null];
        }
        if ($kind === ValueKind::Date && ! ModelCast::isDate($cast)) {
            $this->skip($name, "no field edits a value of its cast. Cast it to 'datetime' in the model");

            return [null, null];
        }

        // A filter of yes and no would leave out the records without a value.
        if ($kind === ValueKind::Boolean && ! $column['nullable']) {
            $this->filters[] = $this->call(TernaryFilter::class, $at);
        }

        return match ($kind) {
            ValueKind::Boolean => [
                $this->call(Checkbox::class, $at).(preg_match("/^'?(1|t|true)\b/i", $this->default($column)) === 1 ? '->default(true)' : ''),
                $this->call(IconColumn::class, $at, 'boolean').'->sortable()',
            ],
            ValueKind::Date => [
                $this->call(DateTimePicker::class, $at),
                $this->call(TextColumn::class, $at).(ModelCast::isDay($cast) ? '->date()' : '->dateTime()').'->sortable()',
            ],
            ValueKind::Number => $this->number($column, $cast, $at),
            ValueKind::Text => $this->text($column, $at),
            default => $this->unedited($name, $cast ?? $column['type']),
        };
    }

    /**
     * @param  TableColumn  $column
     * @return array{string, string}
     */
    private function number(array $column, ?string $cast, string $at): array
    {
        $isInteger = Str::contains($cast ?? $column['type_name'], 'int', ignoreCase: true);

        return [
            $this->call(TextInput::class, $at).($cast === null ? ($isInteger ? '->integer()' : '->numeric()') : ''),
            $this->call(TextColumn::class, $at).($isInteger ? '->numeric(0)' : '->numeric()').'->sortable()',
        ];
    }

    /**
     * @param  TableColumn  $column
     * @return array{string, string|null}
     */
    private function text(array $column, string $at): array
    {
        $nullable = $column['nullable'] ? '->nullable()' : '';
        if (Str::endsWith(strtolower($column['type_name']), 'text') && strtolower($column['type_name']) !== 'citext') {
            return [$this->call(Textarea::class, $at).$nullable, null];
        }
        $input = $this->call(TextInput::class, $at).($column['name'] === 'email' ? '->email()' : '').$nullable;
        if (preg_match('/char[a-z ]*\((\d+)\)/i', $column['type'], $length) === 1) {
            $input .= "->maxLength({$length[1]})";
        }

        return [$input, $this->call(TextColumn::class, $at).'->searchable()->sortable()'];
    }

    /** @return array{null, null} */
    private function unedited(string $name, string $type): array
    {
        $this->skip($name, "no field edits its type, {$type}");

        return [null, null];
    }

    /** @param TableColumn $column */
    private function isRequired(array $column, ?string $cast): bool
    {
        if ($column['nullable']) {
            return false;
        }
        $kind = $cast === null ? ValueKind::ofColumn($column) : ValueKind::ofCast($cast);
        // A blank text is the empty default.
        $isEmptyText = $kind === ValueKind::Text && $column['default'] !== null && preg_match("/^('')?(::.*)?$/D", $this->default($column)) === 1;

        return $kind !== ValueKind::Boolean && ! $isEmptyText;
    }

    /** @param TableColumn $column */
    private function default(array $column): string
    {
        return is_scalar($column['default']) ? (string) $column['default'] : '';
    }

    private function skip(string $name, string $reason): void
    {
        $this->skipped[] = "[{$name}] is left out: {$reason}.";
    }

    /** @param class-string $builder */
    private function call(string $builder, string $at, string $constructor = 'make'): string
    {
        return class_basename($builder)."::{$constructor}({$at})";
    }

    private static function titleOf(Model $model): ?string
    {
        $columns = $model->getConnection()->getSchemaBuilder()->getColumnListing($model->getTable());

        return array_find(self::TITLES, fn (string $title): bool => in_array($title, $columns, true)
            && ! in_array($title, $model->getHidden(), true)
            && ! method_exists($model, $title));
    }

    /** @return array{array<string, BelongsTo<Model, Model>>, array<string, string>} */
    private function relations(): array
    {
        $relations = $morphs = [];
        // The declared return type, since calling a method that isn't a relation could do anything.
        foreach ((new ReflectionClass($this->model))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
            $type = $method->getReturnType();
            if ($method->isStatic() || $method->getNumberOfParameters() > 0 || ! $type instanceof ReflectionNamedType || ! is_a($type->getName(), BelongsTo::class, true)) {
                continue;
            }
            $relation = $method->invoke($this->model);
            if ($relation instanceof MorphTo) {
                $morphs[$relation->getMorphType()] = $morphs[$relation->getForeignKeyName()] = $method->getName();
            } elseif ($relation instanceof BelongsTo) {
                $relations[$relation->getForeignKeyName()] ??= $relation;
            }
        }

        return [$relations, $morphs];
    }
}
