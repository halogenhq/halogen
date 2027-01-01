<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\ImportsValue;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\Types\Type;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * @extends RelatedValue<Article, list<string>>
 *
 * @implements ImportsValue<list<string>>
 */
final class Stickers extends RelatedValue implements ImportsValue, SearchesOptions
{
    /** @var list<string> */
    public static array $problems = [];

    /** How many times the values of a page were read. */
    public static int $loads = 0;

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        self::$loads++;

        return Extra::of($records, 'sticker');
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        foreach ($value as $index => $sticker) {
            if ($sticker === 'burnt') {
                throw ValidationException::withMessages(["{$check->field}.{$index}" => 'It burnt.']);
            }
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $old = Extra::of(new Collection([$record]), 'sticker')[$record->id] ?? [];
        if ($old === $value) {
            return null;
        }
        Extra::put($record, 'sticker', $value);

        return new Change($old, $value);
    }

    public function version(mixed $value): mixed
    {
        return collect($value)->sort()->values()->all();
    }

    public function replicate(Model $source, Model $copy, Save $save): void
    {
        Extra::put($copy, 'sticker', Extra::of(new Collection([$source]), 'sticker')[$source->id] ?? []);
    }

    public function import(string $cell, Check $check): array
    {
        return array_map(trim(...), explode('|', $cell));
    }

    public function search(string $search): array
    {
        return array_filter(
            ['star' => Option::make('star', 'Star')->description('Of gold.')->image('/star.svg')->props(['points' => 5]), 'moon' => 'Moon', '7' => 'Seven'],
            fn (string|Option $option): bool => Str::contains(is_string($option) ? $option : $option->label, $search, true),
        );
    }

    public function labels(array $values): array
    {
        return array_intersect_key(['star' => 'Star', 'moon' => 'Moon', '7' => 'Seven'], array_flip($values));
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->string())->description('What is stuck on the page.');
    }

    public function problems(): array
    {
        return self::$problems;
    }
}
