<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Action\InputClass;
use Halogen\Assistant\Fields;
use Halogen\Assistant\OfferedWidget;
use Halogen\Records\JsonSchemas;
use Halogen\Schema\ScreenAggregate;
use Halogen\Schema\ScreenChartType;
use Halogen\Schema\ScreenInterval;
use Halogen\Schema\ScreenPartWidth;
use LogicException;

/**
 * The contract's `Screen`, which the model writes and a saved screen keeps.
 *
 * @internal
 *
 * @phpstan-type JsonSchema array<string, mixed>
 */
final class ScreenSchema
{
    private const array DEFINITIONS = ['ScreenPart', 'ScreenTable', 'ScreenPartWidth', 'ScreenStats', 'ScreenStat', 'ScreenAggregate', 'ScreenChart', 'ScreenChartType', 'ScreenInterval', 'ScreenRecord', 'ScreenWidget', 'ScreenText'];

    private const array CARD = ['table', 'stats', 'record'];

    /** @var JsonSchema|null */
    private static ?array $schema = null;

    /**
     * With each definition that it names, and nothing left to fetch.
     *
     * @return JsonSchema
     */
    public static function schema(): array
    {
        if (self::$schema === null) {
            $screens = self::definitions('screens');
            $definitions = array_intersect_key($screens, array_flip(self::DEFINITIONS)) + ['RecordKey' => self::definitions('records')['RecordKey']];
            $written = str_replace('./records.schema.json#', '#', json_encode($definitions, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES));
            self::$schema = [...Fields::of($screens)->map('Screen'), '$defs' => json_decode($written, associative: true, flags: JSON_THROW_ON_ERROR)];
        }

        return self::$schema;
    }

    /**
     * As the model writes it: the members of every part side by side, in few of its tokens. The contract's own schema refuses
     * a member of another part.
     *
     * @param  list<OfferedWidget<*>>  $widgets
     * @return JsonSchema
     */
    public static function input(array $widgets): array
    {
        $object = fn (array $required, array $properties): array => ['type' => 'object', 'required' => $required, 'additionalProperties' => false, 'properties' => $properties];
        [$text, $key, $count] = [['type' => 'string'], ['type' => ['string', 'integer']], ['type' => 'integer', 'minimum' => 1, 'maximum' => 366]];
        $words = fn (int $most, int $least = 0): array => ['type' => 'string', ...($least === 0 ? [] : ['minLength' => $least]), 'maxLength' => $most];
        $list = fn (array $items, ?int $most = null): array => ['type' => 'array', 'minItems' => 1, ...($most === null ? [] : ['maxItems' => $most]), 'items' => $items];
        $query = ['resource' => $text, 'parent' => $key, 'tab' => $text, 'lens' => $text, 'search' => $words(1000), 'filters' => ['type' => 'object']];
        $aggregate = ['enum' => array_column(ScreenAggregate::cases(), 'value')];

        return $object(['title', 'parts'], [
            'title' => $words(120, 1),
            'description' => $words(500),
            'parts' => $list($object(['type'], [
                'type' => ['enum' => ['table', 'stats', 'chart', 'record', 'text', ...($widgets === [] ? [] : ['widget'])]],
                'width' => ['enum' => array_column(ScreenPartWidth::cases(), 'value')],
                'heading' => $words(120),
                ...$query,
                'sort' => $text,
                'group' => $text,
                'columns' => $list($text),
                'per_page' => ['type' => 'integer', 'minimum' => 1, 'maximum' => 50],
                'stats' => $list($object(['label', 'resource', 'aggregate'], ['label' => $words(120, 1), ...$query, 'aggregate' => $aggregate, 'column' => $text, 'date' => $text, 'days' => $count]), 6),
                'chart' => ['enum' => array_column(ScreenChartType::cases(), 'value')],
                'aggregate' => $aggregate,
                'column' => $text,
                'date' => $text,
                'interval' => ['enum' => array_column(ScreenInterval::cases(), 'value')],
                'last' => $count,
                'by' => $text,
                'key' => $key,
                'text' => $words(5000, 1),
                ...($widgets === [] ? [] : ['widget' => self::widget($widgets)]),
            ]), 12),
        ]);
    }

    /**
     * What an AI client's card takes of a screen: some tables, figures and records.
     *
     * @param  list<string>  $slugs
     * @return JsonSchema
     */
    public static function ofCard(int $parts, int $rows, array $slugs): array
    {
        $input = self::input([]);
        $listed = Fields::of(Fields::of($input['properties'])->map('parts'));
        $part = Fields::of($listed->map('items'));
        $resource = ['type' => 'string', 'enum' => $slugs];
        $figures = Fields::of($part->map('properties'))->map('stats');
        $figure = Fields::of(Fields::of($figures)->map('items'));

        return [...$input, 'properties' => [...Fields::of($input)->map('properties'), 'parts' => [...$listed->values, 'maxItems' => $parts, 'items' => [...$part->values, 'properties' => [
            ...array_diff_key($part->map('properties'), array_flip(['width', 'chart', 'aggregate', 'column', 'date', 'interval', 'last', 'by', 'text'])),
            'type' => ['enum' => self::CARD],
            'resource' => $resource,
            'per_page' => ['type' => 'integer', 'minimum' => 1, 'maximum' => $rows],
            'stats' => [...$figures, 'items' => [...$figure->values, 'properties' => [...$figure->map('properties'), 'resource' => $resource]]],
        ]]]]];
    }

    /**
     * @param  array<mixed>  $screen
     * @return list<Fault>
     */
    public static function faultsOfCard(array $screen, int $parts, int $rows): array
    {
        $faults = self::faults($screen);
        $sent = Fields::of($screen)->each('parts');
        if (count($sent) > $parts) {
            $faults[] = new Fault('parts', "A card has at most {$parts} parts.");
        }
        foreach ($sent as $at => $part) {
            if (! in_array($part->text('type'), self::CARD, true)) {
                $faults[] = new Fault("parts[{$at}].type", 'A part of a card is a table, stats or a record.');
            }
            if ($part->number('per_page') > $rows) {
                $faults[] = new Fault("parts[{$at}].per_page", "A card has at most {$rows} records.");
            }
        }

        return $faults;
    }

    /**
     * @param  non-empty-list<OfferedWidget<*>>  $widgets
     * @return JsonSchema
     */
    private static function widget(array $widgets): array
    {
        $filtered = array_filter($widgets, fn (OfferedWidget $offered): bool => InputClass::types($offered->filters) !== []);
        $filters = array_map(fn (OfferedWidget $offered): string => "`{$offered->name()}` takes ".json_encode(JsonSchemas::ofInput($offered->filters), JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES).' in `filters`.', $filtered);

        return ['enum' => array_map(fn (OfferedWidget $offered): string => $offered->name(), $widgets), ...($filters === [] ? [] : ['description' => implode(' ', $filters)])];
    }

    /** @return list<Fault> Each value past what a screen holds. */
    public static function faults(mixed $screen): array
    {
        return self::check(Fields::of(self::schema()), $screen, '');
    }

    /** @return list<Fault> */
    private static function check(Fields $schema, mixed $value, string $path): array
    {
        $reference = $schema->textOr('$ref');
        if ($reference !== null) {
            return self::check(self::definition($reference), $value, $path);
        }
        if (isset($schema->values['oneOf'])) {
            return self::checkOne($schema->each('oneOf'), $value, $path);
        }
        if (isset($schema->values['anyOf'])) {
            $tried = array_map(fn (Fields $branch): array => self::check($branch, $value, $path), $schema->each('anyOf'));

            return in_array([], $tried, true) ? [] : [self::fault($path, 'This takes a text or a whole number.')];
        }

        return match ($schema->textOr('type')) {
            'object' => self::checkObject($schema, $value, $path),
            'array' => is_array($value) && array_is_list($value)
                ? [...self::bounds($schema, count($value), $path, 'Items', 'item'), ...array_merge([], ...array_map(fn (mixed $item, int $at): array => self::check(Fields::of($schema->map('items')), $item, "{$path}[{$at}]"), $value, array_keys($value)))]
                : [self::fault($path, 'This takes a list.')],
            'string' => is_string($value) ? self::bounds($schema, mb_strlen($value), $path, 'Length', 'character') : [self::fault($path, 'This takes a text.')],
            'integer' => is_int($value) ? self::range($schema, $value, $path) : [self::fault($path, 'This takes a whole number.')],
            default => [],
        };
    }

    /**
     * One of some words, or a part, whose `type` says which faults are its own.
     *
     * @param  list<Fields>  $branches
     * @return list<Fault>
     */
    private static function checkOne(array $branches, mixed $value, string $path): array
    {
        if (! isset($branches[0]->values['$ref'])) {
            $words = array_map(fn (Fields $branch): string => $branch->text('const'), $branches);

            return in_array($value, $words, true) ? [] : [self::fault($path, 'This takes one of `'.implode('`, `', $words).'`.')];
        }
        foreach ($branches as $branch) {
            $schema = self::definition($branch->text('$ref'));
            $type = Fields::of(Fields::of($schema->map('properties'))->map('type'))->text('const');
            if (is_array($value) && ($value['type'] ?? null) === $type) {
                return self::check($schema, $value, $path);
            }
        }

        return [self::fault("{$path}.type", 'A part is a table, stats, a chart, a record, a widget or a text.')];
    }

    /** @return list<Fault> */
    private static function checkObject(Fields $schema, mixed $value, string $path): array
    {
        if (! is_array($value) || $value !== [] && array_is_list($value)) {
            return [self::fault($path, 'This takes an object.')];
        }
        $at = fn (string $name): string => $path === '' ? $name : "{$path}.{$name}";
        $faults = [];
        foreach (array_diff($schema->texts('required'), array_keys($value)) as $name) {
            $faults[] = new Fault($at($name), 'This is required.');
        }
        if (isset($schema->values['properties'])) {
            $properties = $schema->map('properties');
            foreach ($value as $name => $held) {
                $faults = [...$faults, ...(isset($properties[$name]) ? self::check(Fields::of($properties[$name]), $held, $at((string) $name)) : [new Fault($at((string) $name), 'No such part of a screen.')])];
            }
        }

        return $faults;
    }

    /** @return list<Fault> */
    private static function bounds(Fields $schema, int $count, string $path, string $of, string $one): array
    {
        [$least, $most] = [$schema->number("min{$of}"), $schema->number("max{$of}")];
        $counted = fn (int $limit): string => $limit === 1 ? "1 {$one}" : "{$limit} {$one}s";

        return match (true) {
            $count < $least => [self::fault($path, "At least {$counted($least)}.")],
            $most > 0 && $count > $most => [self::fault($path, "At most {$counted($most)}.")],
            default => [],
        };
    }

    /** @return list<Fault> */
    private static function range(Fields $schema, int $value, string $path): array
    {
        [$least, $most] = [$schema->values['minimum'] ?? null, $schema->values['maximum'] ?? null];

        return match (true) {
            is_int($least) && $value < $least => [self::fault($path, "At least {$least}.")],
            is_int($most) && $value > $most => [self::fault($path, "At most {$most}.")],
            default => [],
        };
    }

    private static function fault(string $path, string $message): Fault
    {
        return new Fault($path === '' ? 'screen' : $path, $message);
    }

    private static function definition(string $reference): Fields
    {
        return Fields::of(Fields::of(self::schema()['$defs'])->map(substr($reference, strlen('#/$defs/'))));
    }

    /** @return array<string, mixed> */
    private static function definitions(string $area): array
    {
        $json = file_get_contents(dirname(__DIR__, 2)."/resources/contract/v1/{$area}.schema.json");

        return Fields::of(json_decode($json === false ? throw new LogicException("The contract's {$area} are missing.") : $json, associative: true, flags: JSON_THROW_ON_ERROR))->map('$defs');
    }
}
