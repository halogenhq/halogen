<?php

declare(strict_types=1);

namespace Halogen\Action;

use BackedEnum;
use DateTimeInterface;
use Illuminate\Support\Facades\Date;
use ReflectionClass;
use ReflectionNamedType;
use ReflectionParameter;

/**
 * An input whose values a query string writes, each as text.
 *
 * @internal
 */
final class InputText
{
    /**
     * Those that the input takes.
     *
     * @param  class-string<Input>  $input
     * @param  array<mixed>  $asked
     * @return array<string, mixed>
     */
    public static function known(string $input, array $asked): array
    {
        $known = [];
        foreach (self::parameters($input) as $name => $parameter) {
            $value = $asked[$name] ?? null;
            $type = self::typeOf($parameter);
            if (is_array($value) && is_a($type, Input::class, true)) {
                $value = self::known($type, $value);
            }
            if ($value !== null && $value !== []) {
                $known[$name] = $value;
            }
        }

        return $known;
    }

    /**
     * Null where a value isn't of its parameter's type, or where one is missing that the input needs.
     *
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  array<mixed>  $values
     * @return TInput|null
     */
    public static function decode(string $input, array $values): ?Input
    {
        $arguments = [];
        foreach (self::parameters($input) as $name => $parameter) {
            $value = $values[$name] ?? null;
            if ($value === null) {
                if (! $parameter->isDefaultValueAvailable() && ! $parameter->allowsNull()) {
                    return null;
                }
                $arguments[$name] = $parameter->isDefaultValueAvailable() ? $parameter->getDefaultValue() : null;

                continue;
            }
            $arguments[$name] = self::read($value, self::typeOf($parameter));
            if ($arguments[$name] === null) {
                return null;
            }
        }

        return new $input(...$arguments);
    }

    /**
     * The texts, with those of a nested input as a form's JSON sends them. One that isn't of its type stays for the
     * field's rule to refuse.
     *
     * @param  class-string<Input>  $input
     * @param  array<mixed>  $texts
     * @return array<mixed>
     */
    public static function typed(string $input, array $texts): array
    {
        foreach (self::parameters($input) as $name => $parameter) {
            $type = self::typeOf($parameter);
            if (is_a($type, Input::class, true) && is_array($texts[$name] ?? null)) {
                $held = self::decode($type, $texts[$name]);
                $texts[$name] = $held === null ? $texts[$name] : InputClass::values($held);
            }
        }

        return $texts;
    }

    /** @param class-string<Input> $input */
    public static function fills(string $input): bool
    {
        return array_all(self::parameters($input), function (ReflectionParameter $parameter) use ($input): bool {
            $type = self::typeOf($parameter);

            return is_a($type, Input::class, true) ? $type !== $input && self::fills($type)
                : in_array($type, ['string', 'int', 'float', 'bool', 'array'], true) || is_a($type, DateTimeInterface::class, true) || is_a($type, BackedEnum::class, true);
        });
    }

    private static function read(mixed $value, string $type): mixed
    {
        if (is_array($value)) {
            return match (true) {
                is_a($type, Input::class, true) => self::decode($type, $value),
                $type === 'array' && array_is_list($value) && array_all($value, fn (mixed $one): bool => is_string($one)) => $value,
                default => null,
            };
        }
        if (! is_string($value)) {
            return null;
        }

        return match (true) {
            $type === 'string' => $value,
            $type === 'int' => filter_var($value, FILTER_VALIDATE_INT, FILTER_NULL_ON_FAILURE),
            $type === 'float' => is_numeric($value) && is_finite((float) $value) ? (float) $value : null,
            $type === 'bool' => filter_var($value, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE),
            $type === 'array' => [$value],
            is_a($type, BackedEnum::class, true) => array_find($type::cases(), fn (BackedEnum $case): bool => (string) $case->value === $value),
            is_a($type, DateTimeInterface::class, true) => self::date($value, $type),
            default => null,
        };
    }

    /** @param class-string<DateTimeInterface> $type */
    private static function date(string $value, string $type): ?DateTimeInterface
    {
        if (preg_match('/^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}(:\d{2}(\.\d+)?)?(Z|[+-]\d{2}:\d{2})?)?$/D', $value) !== 1 || strtotime($value) === false) {
            return null;
        }
        $date = InputClass::cast(Date::parse($value), $type);

        return $date instanceof DateTimeInterface ? $date : null;
    }

    /**
     * @param  class-string<Input>  $input
     * @return array<string, ReflectionParameter>
     */
    private static function parameters(string $input): array
    {
        $parameters = (new ReflectionClass($input))->getConstructor()?->getParameters() ?? [];

        return array_combine(array_map(fn (ReflectionParameter $parameter): string => $parameter->getName(), $parameters), $parameters);
    }

    private static function typeOf(ReflectionParameter $parameter): string
    {
        $type = $parameter->getType();

        return $type instanceof ReflectionNamedType ? $type->getName() : '';
    }
}
