<?php

declare(strict_types=1);

namespace Halogen\Testing;

use InvalidArgumentException;
use stdClass;

/**
 * Compares an answer with what a conformance case expects, whose `$any`, `$absent`, `$etc`, `$contains` and `$capture`
 * `conformance/http/case.schema.json` describes.
 *
 * @internal
 */
final class CaseMatcher
{
    /** @var array<string, string|int|float> */
    public array $captured = [];

    /** @return list<string> */
    public function problems(mixed $want, mixed $actual, string $at): array
    {
        $problems = $this->differences($want, $actual, $at);
        $this->capture($want, $actual);

        return $problems;
    }

    /** The text with each captured value in place of its name, as in `Bearer {token}`. */
    public function filled(string $template): string
    {
        foreach ($this->captured as $name => $value) {
            $template = str_replace("{{$name}}", (string) $value, $template);
        }

        return $template;
    }

    /** A text that is a name alone becomes the captured value, which keeps a number one. */
    public function filledJson(mixed $value): mixed
    {
        return match (true) {
            is_string($value) => preg_match('/^\{(\w+)\}$/', $value, $name) === 1 ? $this->captured[$name[1]] ?? $value : $this->filled($value),
            is_array($value) => array_map($this->filledJson(...), $value),
            $value instanceof stdClass => (object) array_map($this->filledJson(...), (array) $value),
            default => $value,
        };
    }

    /** Puts a value at a JSON pointer of the expected response, where a language differs on purpose. */
    public static function replace(stdClass $in, string $pointer, mixed $with): void
    {
        $keys = array_map(fn (string $key): string => strtr($key, ['~1' => '/', '~0' => '~']), explode('/', substr($pointer, 1)));
        $last = array_pop($keys);
        $node = &$in;
        foreach ($keys as $key) {
            if ($node instanceof stdClass && property_exists($node, $key)) {
                $node = &$node->{$key};
            } elseif (is_array($node) && array_key_exists($key, $node)) {
                $node = &$node[$key];
            } else {
                throw new InvalidArgumentException("The expected response has nothing at {$pointer}.");
            }
        }
        if ($node instanceof stdClass) {
            $node->{$last} = $with;
        } elseif (is_array($node) && array_key_exists($last, $node)) {
            $node[$last] = $with;
        } else {
            throw new InvalidArgumentException("The expected response has nothing at {$pointer}.");
        }
    }

    /** @return list<string> */
    private function differences(mixed $want, mixed $actual, string $at): array
    {
        if ($want === '$any') {
            return [];
        }
        if ($want instanceof stdClass) {
            return $this->object($want, $actual, $at);
        }
        if (is_array($want) && is_array($actual) && count($want) === count($actual)) {
            return array_merge(...array_map(
                fn (mixed $item, mixed $held, int $index): array => $this->differences($item, $held, "{$at}[{$index}]"),
                $want,
                $actual,
                array_keys($want),
            ));
        }
        // JSON has one kind of number.
        $isSame = $want === $actual || (is_int($want) || is_float($want)) && (is_int($actual) || is_float($actual)) && $want == $actual;

        return $isSame ? [] : ["{$at} is ".self::json($actual).', not '.self::json($want)];
    }

    /** @return list<string> */
    private function object(stdClass $want, mixed $actual, string $at): array
    {
        if (isset($want->{'$capture'})) {
            return is_string($actual) || is_int($actual) || is_float($actual) ? [] : ["{$at} is ".self::json($actual).', which no case captures'];
        }
        if (is_array($want->{'$contains'} ?? null)) {
            $missing = array_filter($want->{'$contains'}, fn (mixed $item): bool => ! is_array($actual) || $this->find($item, $actual) === null);

            return array_values(array_map(fn (mixed $item): string => "{$at} holds no ".self::json($item), $missing));
        }
        if (! $actual instanceof stdClass) {
            return ["{$at} is ".self::json($actual).', not '.self::json($want)];
        }
        $problems = [];
        foreach ((array) $want as $key => $value) {
            $key = (string) $key;
            if ($key === '$etc') {
                continue;
            }
            $isHeld = property_exists($actual, $key);
            $problems = [...$problems, ...match (true) {
                $value === '$absent' => $isHeld ? ["{$at}.{$key} is ".self::json($actual->{$key}).', not absent'] : [],
                ! $isHeld => ["{$at}.{$key} is missing"],
                default => $this->differences($value, $actual->{$key}, "{$at}.{$key}"),
            }];
        }
        if (($want->{'$etc'} ?? false) !== true) {
            foreach (array_diff_key((array) $actual, (array) $want) as $key => $value) {
                $problems[] = "{$at}.{$key} is unexpected: ".self::json($value);
            }
        }

        return $problems;
    }

    private function capture(mixed $want, mixed $actual): void
    {
        if ($want instanceof stdClass && is_string($want->{'$capture'} ?? null)) {
            if (is_string($actual) || is_int($actual) || is_float($actual)) {
                $this->captured[$want->{'$capture'}] = $actual;
            }
        } elseif ($want instanceof stdClass && is_array($want->{'$contains'} ?? null)) {
            foreach ($want->{'$contains'} as $item) {
                $this->capture($item, is_array($actual) ? $this->find($item, $actual) : null);
            }
        } elseif ($want instanceof stdClass && $actual instanceof stdClass || is_array($want) && is_array($actual)) {
            $held = (array) $actual;
            foreach ((array) $want as $key => $value) {
                $this->capture($value, $held[$key] ?? null);
            }
        }
    }

    /** @param array<mixed> $list */
    private function find(mixed $item, array $list): mixed
    {
        return array_find($list, fn (mixed $held): bool => $this->differences($item, $held, '') === []);
    }

    private static function json(mixed $value): string
    {
        return (string) json_encode($value, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    }
}
