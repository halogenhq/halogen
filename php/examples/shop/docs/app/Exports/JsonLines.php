<?php

declare(strict_types=1);

namespace Docs\Exports;

// #region resources/exports/4
use Halogen\Export\Cell;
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

    public function write(mixed $to, array $header, iterable $rows): void
    {
        $labels = array_map(fn (Cell $cell): string => $cell->text, $header);
        foreach ($rows as $cells) {
            $values = array_map(fn (Cell $cell): int|float|string => $cell->value(), $cells);
            fwrite($to, json_encode(array_combine($labels, $values), JSON_THROW_ON_ERROR)."\n");
        }
    }
}
// #endregion resources/exports/4
