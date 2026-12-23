<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Action\InputClass;
use Halogen\Assistant\Fields;
use Halogen\Assistant\OfferedWidget;
use Halogen\Records\JsonSchemas;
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
     * As the model writes it, which names the widgets that it may show.
     *
     * @param  list<OfferedWidget<*>>  $widgets
     * @return JsonSchema
     */
    public static function input(array $widgets): array
    {
        $schema = self::schema();
        $definitions = Fields::of($schema['$defs'])->values;
        if ($widgets === []) {
            unset($definitions['ScreenWidget']);
            $definitions['ScreenPart'] = ['oneOf' => array_values(array_filter(Fields::of($definitions['ScreenPart'])->list('oneOf'), fn (mixed $part): bool => $part !== ['$ref' => '#/$defs/ScreenWidget']))];
        } else {
            $widget = Fields::of($definitions['ScreenWidget'])->values;
            $filters = array_map(fn (OfferedWidget $offered): string => "`{$offered->name()}` takes ".json_encode(JsonSchemas::ofInput($offered->filters), JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), array_filter($widgets, fn (OfferedWidget $offered): bool => InputClass::types($offered->filters) !== []));
            $definitions['ScreenWidget'] = [...$widget, 'properties' => [
                ...Fields::of($widget)->map('properties'),
                'widget' => ['type' => 'string', 'enum' => array_map(fn (OfferedWidget $offered): string => $offered->name(), $widgets), 'description' => 'The widget\'s name.'],
                'filters' => ['type' => 'object', 'description' => 'The values of its filters, by name.'.($filters === [] ? '' : ' '.implode(' ', $filters).'.')],
            ]];
        }

        return [...$schema, '$defs' => $definitions];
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
