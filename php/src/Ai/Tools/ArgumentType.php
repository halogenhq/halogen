<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;
use Halogen\Records\Selection;
use Illuminate\Validation\ValidationException;

/** @internal */
enum ArgumentType
{
    case Text;
    /** A record's key or its version. */
    case Key;
    case Keys;
    /** Values by name. */
    case Map;
    case Flag;
    case PageSize;
    case Selection;

    private const array KEY = ['type' => ['string', 'integer']];

    // As the panel's own search takes.
    private const int LONGEST_SEARCH = 1000;

    private const int LARGEST_PAGE = 50;

    /** @return array<string, mixed> */
    public function schema(): array
    {
        return match ($this) {
            self::Text => ['type' => 'string'],
            self::Key => self::KEY,
            self::Keys => ['type' => 'array', 'items' => self::KEY],
            self::Map => ['type' => 'object', 'additionalProperties' => true],
            self::Flag => ['type' => 'boolean'],
            self::PageSize => ['type' => 'integer', 'minimum' => 1, 'maximum' => self::LARGEST_PAGE],
            self::Selection => ['type' => 'object', 'properties' => [
                'keys' => ['type' => 'array', 'items' => self::KEY],
                'all' => ['type' => 'boolean'],
                'tab' => ['type' => 'string', 'description' => 'A tab from describe-resources, by name.'],
                'lens' => ['type' => 'string', 'description' => 'A lens from describe-resources, by name, in place of a tab.'],
                'search' => ['type' => 'string', 'maxLength' => self::LONGEST_SEARCH, 'description' => 'Words that each record matches.'],
                'filters' => ['type' => 'object', 'additionalProperties' => true, 'description' => 'Values by filter name, following the schemas in describe-resources.'],
                'except' => ['type' => 'array', 'items' => self::KEY],
            ], 'additionalProperties' => false],
        };
    }

    /** @return list<string|Closure(string, mixed, Closure(string): mixed): void> */
    public function rules(): array
    {
        $takes = fn (Closure $isOne, string $message): Closure => function (string $attribute, mixed $value, Closure $fail) use ($isOne, $message): void {
            if (! $isOne($value)) {
                $fail("`{$attribute}` {$message}");
            }
        };
        $isKey = fn (mixed $value): bool => is_int($value) || is_string($value);

        return match ($this) {
            self::Text => [$takes(is_string(...), 'is text.')],
            self::Key => [$takes($isKey, 'is text or an integer.')],
            self::Keys => [$takes(fn (mixed $value): bool => is_array($value) && array_is_list($value) && count($value) <= Selection::MOST_KEYS && array_all($value, $isKey), 'is a list of keys, each text or an integer.')],
            self::Map => [$takes(fn (mixed $value): bool => is_array($value) && ($value === [] || ! array_is_list($value)), 'is an object of values by name.')],
            self::Flag => [$takes(is_bool(...), 'is true or false.')],
            self::PageSize => ['integer:strict', 'min:1', 'max:'.self::LARGEST_PAGE],
            self::Selection => [function (string $attribute, mixed $value, Closure $fail): void {
                try {
                    Selection::of($value);
                } catch (ValidationException $invalid) {
                    $fail($invalid->validator->errors()->first());
                }
            }],
        };
    }
}
