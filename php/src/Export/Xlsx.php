<?php

declare(strict_types=1);

namespace Halogen\Export;

use LogicException;
use OpenSpout\Common\Entity\Row;
use OpenSpout\Common\Entity\Style\Style;
use OpenSpout\Writer\XLSX\Entity\SheetView;
use OpenSpout\Writer\XLSX\Options;
use OpenSpout\Writer\XLSX\Writer;

/** An Excel workbook, which `openspout/openspout` writes. */
final readonly class Xlsx implements Format
{
    // Excel's, and a longer cell is no workbook that it opens.
    private const int MAX_CHARACTERS = 32_767;

    private const int MAX_ROWS = 1_048_576;

    public function __construct()
    {
        if (! class_exists(Writer::class)) {
            throw new LogicException('An Excel workbook needs OpenSpout: run `composer require openspout/openspout`.');
        }
    }

    public function id(): string
    {
        return 'xlsx';
    }

    public function label(): ?string
    {
        return null;
    }

    public function extension(): string
    {
        return 'xlsx';
    }

    public function contentType(): string
    {
        return 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';
    }

    public function isStreamed(): bool
    {
        return false;
    }

    public function write(mixed $to, array $columns, iterable $rows): void
    {
        $writer = new Writer(new Options);
        $writer->openToStream($to);
        $titles = Row::fromValuesWithStyle(array_map(fn (ExportedColumn $column): string => mb_substr($column->label, 0, self::MAX_CHARACTERS), $columns), new Style(fontBold: true), detectFormulas: false);
        $writer->getCurrentSheet()->setSheetView(self::frozen());
        $writer->addRow($titles);
        $written = 1;
        foreach ($rows as $cells) {
            if ($written === self::MAX_ROWS) {
                $writer->addNewSheetAndMakeItCurrent()->setSheetView(self::frozen());
                $writer->addRow($titles);
                $written = 1;
            }
            $writer->addRow(Row::fromValues(self::values($cells), detectFormulas: false));
            $written++;
        }
        $writer->close();
    }

    private static function frozen(): SheetView
    {
        return new SheetView(freezeRow: 2);
    }

    /**
     * @param  list<Cell>  $cells
     * @return list<int|float|string>
     */
    private static function values(array $cells): array
    {
        return array_map(function (Cell $cell): int|float|string {
            $value = $cell->value();

            return is_string($value) ? mb_substr($value, 0, self::MAX_CHARACTERS) : $value;
        }, $cells);
    }
}
