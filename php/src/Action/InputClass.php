<?php

declare(strict_types=1);

namespace Halogen\Action;

use BackedEnum;
use DateTime;
use DateTimeImmutable;
use DateTimeInterface;
use Halogen\Eloquent\Column;
use Halogen\Form\Field;
use Illuminate\Support\Facades\Date;
use LogicException;
use ReflectionClass;
use ReflectionNamedType;
use ReflectionParameter;
use ReflectionProperty;
use stdClass;

/**
 * What an action's input holds, which types the fields of its modal: its constructor's parameters, or its public properties
 * where the constructor needs nothing.
 *
 * @internal
 */
final class InputClass
{
    /**
     * The cast that a model would give a property of the type, or null where the type doesn't tell.
     *
     * @param  class-string<Input>  $input
     */
    public static function castOf(string $input, string $name): ?string
    {
        $type = self::typeOf(self::parameters($input)[$name] ?? null);

        return match (true) {
            $type === null => null,
            is_a($type, DateTimeInterface::class, true) => 'datetime',
            is_a($type, BackedEnum::class, true) => $type,
            is_a($type, Input::class, true) => 'array',
            default => ['string' => 'string', 'int' => 'integer', 'float' => 'float', 'bool' => 'boolean', 'array' => 'array'][$type] ?? null,
        };
    }

    /**
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  array<string, mixed>  $values
     * @return TInput
     */
    public static function make(string $input, array $values): Input
    {
        $arguments = [];
        foreach (self::parameters($input) as $name => $parameter) {
            $value = $values[$name] ?? null;
            if ($value === null && $parameter instanceof ReflectionParameter && self::hasDefault($parameter)) {
                continue;
            }
            if ($value === null && ! self::allowsNull($parameter) && self::hasDefault($parameter)) {
                $value = $parameter->getDefaultValue();
            }
            if ($value === null && ! self::allowsNull($parameter)) {
                $value = self::typeOf($parameter) === 'string' ? '' : throw new LogicException("{$input} takes a \${$name}, and its modal gave none. Let it be null, or give it a default.");
            }
            $arguments[$name] = $value === null ? null : self::cast($value, self::typeOf($parameter));
        }

        return self::fill($input, $arguments);
    }

    /**
     * The input that stored values fill, or null where one of them isn't of its parameter's type.
     *
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  array<array-key, mixed>  $values
     * @return TInput|null
     */
    public static function decode(string $input, array $values): ?Input
    {
        $arguments = [];
        foreach (self::parameters($input) as $name => $parameter) {
            $value = $values[$name] ?? null;
            $type = self::typeOf($parameter);
            if ($value === null) {
                if (! self::isOptional($parameter)) {
                    return null;
                }
                $arguments[$name] = self::hasDefault($parameter) ? $parameter->getDefaultValue() : null;

                continue;
            }
            if (! self::isOfType($value, $type)) {
                return null;
            }
            $arguments[$name] = self::cast($value, $type);
        }

        return self::fill($input, $arguments);
    }

    /**
     * What a modal starts from, by field.
     *
     * @return array<string, mixed>
     */
    public static function values(Input $input): array
    {
        $values = [];
        foreach (array_keys(self::parameters($input::class)) as $name) {
            $values[$name] = self::wire($input->{$name});
        }

        return $values;
    }

    public static function wire(mixed $value): mixed
    {
        return match (true) {
            $value instanceof BackedEnum => $value->value,
            $value instanceof DateTimeInterface => Date::instance($value)->toJSON(),
            $value instanceof Input => self::values($value),
            default => $value,
        };
    }

    /**
     * A field's value as the input's parameter of its name holds it.
     *
     * @param  class-string<Input>  $input
     */
    public static function held(string $input, string $name, mixed $value): mixed
    {
        return $value === null ? null : self::cast($value, self::typeOf(self::parameters($input)[$name] ?? null));
    }

    /**
     * What keeps the fields from filling the input.
     *
     * @param  class-string<Input>  $input
     * @param  list<Field>  $fields
     * @param  string|null  $selected  The parameter that takes the ticked rows.
     * @param  bool  $isMounted  Whether a page gives what its form leaves out.
     * @return list<string>
     */
    public static function problems(string $input, array $fields, ?string $selected = null, bool $isMounted = false): array
    {
        $parameters = self::parameters($input);
        // What `input()` names is for the modal's own rules, and the action has no part of it.
        $fields = array_values(array_filter($fields, fn (Field $field): bool => ! $field->column instanceof Column || ! $field->column->isInput));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $problems = array_map(
            fn (string $name): string => self::isFilledAfterwards(new ReflectionClass($input)) && $parameters !== [] ? "[{$name}] is no public property of {$input} that a form may set." : "[{$name}] has no parameter of the constructor of {$input}.",
            array_values(array_diff($names, array_keys($parameters))),
        );
        if ($selected !== null && self::typeOf($parameters[$selected] ?? null) !== 'array') {
            $problems[] = "{$input} takes the ticked rows as \${$selected}, which needs to be an array.";
        }
        if (in_array($selected, $names, true)) {
            $problems[] = "[{$selected}] takes the ticked rows: remove its field from the modal.";
        }
        foreach ($parameters as $name => $parameter) {
            $field = array_find($fields, fn (Field $field): bool => $field->name() === $name);
            if ($parameter instanceof ReflectionParameter && (! $parameter->isPromoted() || ! $parameter->getDeclaringClass()?->getProperty($name)->isPublic())) {
                $problems[] = "{$input} takes \${$name}, which is no public property that the constructor promotes.";
            } elseif ($field === null && ! $isMounted && $name !== $selected && ! self::isOptional($parameter)) {
                $problems[] = "{$input} takes a \${$name}, and the form has no field of it. Let it be null, or give it a default.";
            } elseif ($field !== null && ! self::isOptional($parameter) && self::typeOf($parameter) !== 'string' && $field->mayBeMissing()) {
                $problems[] = "[{$name}] may have no value, and {$input} takes no null for it. Let it be null, give it a default, or make the field `required()`.";
            }
        }

        return $problems;
    }

    /**
     * @param  class-string<Input>  $input
     * @return array<string, ReflectionParameter|ReflectionProperty>
     */
    private static function parameters(string $input): array
    {
        $class = new ReflectionClass($input);
        $parameters = $class->getConstructor()?->getParameters() ?? [];
        if (self::isFilledAfterwards($class)) {
            $parameters = array_filter($class->getProperties(ReflectionProperty::IS_PUBLIC), fn (ReflectionProperty $property): bool => ! $property->isStatic() && ! $property->isReadOnly());
        }

        return array_combine(array_map(fn (ReflectionParameter|ReflectionProperty $parameter): string => $parameter->getName(), $parameters), $parameters);
    }

    /** @param ReflectionClass<covariant Input> $class */
    private static function isFilledAfterwards(ReflectionClass $class): bool
    {
        $constructor = $class->getConstructor();

        return $constructor === null
            || $constructor->getNumberOfRequiredParameters() === 0 && ! array_any($constructor->getParameters(), fn (ReflectionParameter $parameter): bool => $parameter->isPromoted());
    }

    /**
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  array<string, mixed>  $values
     * @return TInput
     */
    private static function fill(string $input, array $values): Input
    {
        if (! self::isFilledAfterwards(new ReflectionClass($input))) {
            return new $input(...$values);
        }
        $filled = new $input;
        foreach ($values as $name => $value) {
            $filled->{$name} = $value;
        }

        return $filled;
    }

    /** Whether JSON's value is what a parameter of the type takes. */
    private static function isOfType(mixed $value, ?string $type): bool
    {
        return match (true) {
            $type === null, $type === 'mixed' => true,
            is_a($type, DateTimeInterface::class, true) => is_string($value) && strtotime($value) !== false,
            is_a($type, Input::class, true) => is_array($value) && self::decode($type, $value) !== null,
            is_a($type, BackedEnum::class, true) => is_scalar($value) && array_any($type::cases(), fn (BackedEnum $case): bool => $case->value === $value),
            default => match ($type) {
                'int' => is_int($value),
                'float' => is_int($value) || is_float($value),
                'bool' => is_bool($value),
                'string' => is_string($value),
                'array' => is_array($value),
                default => false,
            },
        };
    }

    /**
     * What a program sent that the input doesn't take, by parameter.
     *
     * @param  class-string<Input>  $input
     * @param  array<string, mixed>  $sent
     * @return array<string, string>
     */
    public static function refusals(string $input, array $sent): array
    {
        $refused = array_map(fn (): string => 'This isn\'t a field that this takes.', array_diff_key($sent, $parameters = self::parameters($input)));
        foreach ($parameters as $name => $parameter) {
            $value = $sent[$name] ?? null;
            if ($value === null) {
                if (! self::isOptional($parameter)) {
                    $refused[$name] = 'This value is required.';
                }
            } elseif (! self::isOfType($value, self::typeOf($parameter))) {
                $refused[$name] = 'This isn\'t of the type that the field takes.';
            }
        }

        return $refused;
    }

    /**
     * Whether a value may be left out, by parameter.
     *
     * @param  class-string<Input>  $input
     * @return array<string, bool>
     */
    public static function optional(string $input): array
    {
        return array_map(self::isOptional(...), self::parameters($input));
    }

    /**
     * The type of each parameter, as `string` or a class.
     *
     * @param  class-string<Input>  $input
     * @return array<string, string|null>
     */
    public static function types(string $input): array
    {
        return array_map(self::typeOf(...), self::parameters($input));
    }

    private static function isOptional(ReflectionParameter|ReflectionProperty $parameter): bool
    {
        return self::allowsNull($parameter) || self::hasDefault($parameter);
    }

    private static function hasDefault(ReflectionParameter|ReflectionProperty $parameter): bool
    {
        // PHP gives a property without a type the default null.
        return $parameter instanceof ReflectionProperty ? $parameter->hasDefaultValue() : $parameter->isDefaultValueAvailable();
    }

    private static function allowsNull(ReflectionParameter|ReflectionProperty $parameter): bool
    {
        return $parameter instanceof ReflectionProperty ? $parameter->getType()?->allowsNull() ?? true : $parameter->allowsNull();
    }

    private static function typeOf(ReflectionParameter|ReflectionProperty|null $parameter): ?string
    {
        $type = $parameter?->getType();

        return $type instanceof ReflectionNamedType ? $type->getName() : null;
    }

    public static function cast(mixed $value, ?string $type): mixed
    {
        if ($type !== null && is_a($type, Input::class, true) && is_array($value)) {
            /** @var array<string, mixed> $value */
            return self::make($type, $value);
        }
        if ($type !== null && is_a($type, DateTimeInterface::class, true) && ($value instanceof DateTimeInterface || is_string($value))) {
            $date = $value instanceof DateTimeInterface ? $value : Date::parse($value);

            return match (true) {
                is_a($date, $type) => $date,
                is_a($type, DateTime::class, true), is_a($type, DateTimeImmutable::class, true) => $type::createFromInterface($date),
                default => $date,
            };
        }
        if ($type !== null && is_a($type, BackedEnum::class, true) && (is_int($value) || is_string($value))) {
            return $type::from($value);
        }

        return match (true) {
            // The pairs of a KeyValue.
            $value instanceof stdClass && $type === 'array' => get_object_vars($value),
            ! is_scalar($value) => $value,
            $type === 'int' => (int) $value,
            $type === 'float' => (float) $value,
            $type === 'bool' => (bool) $value,
            $type === 'string' => (string) $value,
            default => $value,
        };
    }
}
