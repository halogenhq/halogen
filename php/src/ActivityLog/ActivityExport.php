<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Generator;
use Halogen\Export\Cell;
use Halogen\Export\Csv;
use Halogen\Export\ExportColumn;
use Halogen\Export\Sheet;
use Halogen\Export\SheetColumn;
use Halogen\Http\Catalog;
use Halogen\Schema\ActivityEntry;
use Halogen\Schema\Exporter;
use Halogen\Schema\ResourceRecord;
use Illuminate\Support\Facades\Date;
use stdClass;

/**
 * The file of the Activity page: a row for each field that an entry changed, and one for an entry without any.
 *
 * @internal
 */
final class ActivityExport
{
    private const array COLUMNS = ['time', 'actor', 'event', 'resource', 'record', 'record_key', 'field', 'before', 'after'];

    private const array OF_CHANGES = ['field', 'before', 'after'];

    public static function toSchema(): Exporter
    {
        return new Exporter(self::sheet()->toSchema(), [(new Csv)->id()]);
    }

    public static function sheet(): Sheet
    {
        return new Sheet(array_map(fn (string $name): SheetColumn => new SheetColumn(
            null,
            ExportColumn::computed($name, fn (): null => null)->label(Catalog::current()->message("activity.column.{$name}")),
            isSelected: true,
        ), self::COLUMNS));
    }

    /**
     * @param  iterable<ResourceRecord>  $entries
     * @param  array<int|string, string>  $places  The labels of the resources and the pages, by their paths.
     * @return Generator<int, list<Cell>>
     */
    public static function rows(Sheet $sheet, iterable $entries, array $places, string $timezone): Generator
    {
        $names = $sheet->names();
        $tellsChanges = array_intersect(self::OF_CHANGES, $names) !== [];
        foreach ($entries as $row) {
            $entry = $row->attributes['entry'];
            assert($entry instanceof ActivityEntry);
            $place = ActivityReader::text($row->attributes['resource'] ?? null);
            $shown = [
                ...$row->attributes,
                'time' => Date::parse($entry->createdAt)->setTimezone($timezone)->format('Y-m-d\TH:i:sp'),
                'event' => $row->attributes['label'],
                'resource' => $places[$place] ?? $place,
            ];
            foreach ($tellsChanges && $entry->changes !== [] ? $entry->changes : [null] as $change) {
                $of = [];
                if ($change !== null) {
                    /** @var stdClass $sent */
                    $sent = json_decode(json_encode($change, JSON_THROW_ON_ERROR), flags: JSON_THROW_ON_ERROR);
                    $of = self::ofChange($sent);
                }
                yield array_map(fn (string $name): Cell => new Cell(ActivityReader::text([...$shown, ...$of][$name] ?? null)), $names);
            }
        }
    }

    /**
     * @param  stdClass  $change  As the page gets it. `conformance/vectors/activity-cells.json` has the cases.
     * @return array{field: string, before: string, after: string}
     */
    public static function ofChange(stdClass $change): array
    {
        $isMasked = $change->masked ?? false;

        return [
            'field' => ActivityReader::text($change->label),
            'before' => $isMasked ? '' : self::textOf($change, $change->old),
            'after' => $isMasked ? Catalog::current()->message('activity.changed') : self::textOf($change, $change->new),
        ];
    }

    private static function textOf(stdClass $change, mixed $value): string
    {
        return match (true) {
            $value === null => '',
            is_bool($value) => $value ? 'true' : 'false',
            is_array($value) && ! array_any($value, fn (mixed $item): bool => is_array($item) || is_object($item)) => implode(', ', array_map(fn (mixed $item): string => self::textOf($change, $item), $value)),
            is_scalar($value) => self::labelOf($change, (string) $value),
            default => json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR),
        };
    }

    private static function labelOf(stdClass $change, string $value): string
    {
        /** @var stdClass $component */
        $component = $change->component ?? new stdClass;
        $groups = $component->optionGroups ?? null;
        $lists = [$change->optionLabels->{$change->field} ?? null, $component->options ?? null, ...is_array($groups) ? array_column($groups, 'options') : []];
        // A plugin's own component may call something else its options.
        $options = array_filter(array_merge([], ...array_filter($lists, is_array(...))), fn (mixed $option): bool => $option instanceof stdClass);

        return ActivityReader::text(array_find($options, fn (stdClass $option): bool => ($option->value ?? null) === $value)->label ?? $value);
    }
}
