<?php

declare(strict_types=1);

namespace Halogen\Attributes;

use Illuminate\Support\Traits\ReadsClassAttributes;

/**
 * The attributes of a class, its traits and its parents, the nearest first. A class keeps them for as long as the process
 * runs, so one read serves every request.
 *
 * @internal
 */
final class ClassAttributes
{
    use ReadsClassAttributes;

    /** @var array<string, array{object|null, class-string|null}> */
    private static array $read = [];

    /**
     * @template T of object
     *
     * @param  class-string<T>  $attribute
     * @return T|null
     */
    public static function of(object $target, string $attribute): ?object
    {
        $found = self::read($target, $attribute)[0];

        return $found instanceof $attribute ? $found : null;
    }

    /**
     * The class that has it, itself or through a trait.
     *
     * @param  class-string  $attribute
     * @return class-string|null
     */
    public static function holder(object $target, string $attribute): ?string
    {
        return self::read($target, $attribute)[1];
    }

    /**
     * @param  class-string  $attribute
     * @return array{object|null, class-string|null}
     */
    private static function read(object $target, string $attribute): array
    {
        return self::$read[$target::class.'@'.$attribute] ??= (function () use ($target, $attribute): array {
            $found = (new self)->getAttributeInstance($target, $attribute, $holder);

            return [$found, $holder?->getName()];
        })();
    }
}
