<?php

declare(strict_types=1);

namespace Docs\Exports;

// #region resources/exports/4
use Halogen\Export\Cell;
use Halogen\Export\ExportedColumn;
use Halogen\Export\Format;

/** One JSON object a line, which the warehouse's stock system reads. */
final readonly class JsonLines implements Format
{
    public function id(): string
    {
        return 'json-lines';
    }

    public function label(): string
    {
        return 'JSON Lines';
    }

    public function extension(): string
    {
        return 'jsonl';
    }

    public function contentType(): string
    {
        return 'application/jsonl';
    }

    public function isStreamed(): bool
    {
        return true;
    }

    public function write(mixed $to, array $columns, iterable $rows): void
    {
        $names = array_map(fn (ExportedColumn $column): string => $column->name, $columns);
        foreach ($rows as $cells) {
            $values = array_map(fn (Cell $cell): int|float|string => $cell->value(), $cells);
            fwrite($to, json_encode(array_combine($names, $values), JSON_THROW_ON_ERROR)."\n");
        }
    }
}
// #endregion resources/exports/4
