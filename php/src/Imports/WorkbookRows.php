<?php

declare(strict_types=1);

namespace Halogen\Imports;

use DateInterval;
use DateTimeInterface;
use Generator;
use Halogen\Support\OpenSpout;
use Illuminate\Validation\ValidationException;
use OpenSpout\Common\Entity\Cell;
use OpenSpout\Common\Entity\Cell\ErrorCell;
use OpenSpout\Common\Entity\Cell\FormulaCell;
use OpenSpout\Common\Exception\OpenSpoutException;
use OpenSpout\Reader\XLSX\Reader;
use ZipArchive;

/**
 * The rows of a workbook's first sheet: what each cell shows, a formula's last result among it.
 *
 * @internal
 */
final readonly class WorkbookRows
{
    // What Excel writes takes about a tenth of its size once packed.
    private const int UNPACKED = 10;

    /**
     * @return Generator<int, list<string>>
     *
     * @throws ValidationException
     */
    public static function of(string $path, int $maxBytes, int $maxColumns): Generator
    {
        if (app(OpenSpout::class)->problem() !== null) {
            throw RefusedFile::because('unreadable');
        }
        $max = $maxBytes * self::UNPACKED;
        self::unpack($path, $max);
        $size = 0;
        $reader = new Reader;
        try {
            $reader->open($path);
            foreach ($reader->getSheetIterator() as $sheet) {
                foreach ($sheet->getRowIterator() as $row) {
                    $cells = array_map(self::text(...), array_values($row->cells));
                    while ($cells !== [] && $cells[array_key_last($cells)] === '') {
                        array_pop($cells);
                    }
                    if (count($cells) > $maxColumns) {
                        throw RefusedFile::because('too_many_columns', ['max' => $maxColumns]);
                    }
                    // Many cells may show one shared string, which the archive holds once.
                    $size += array_sum(array_map(strlen(...), $cells));
                    if ($size > $max) {
                        throw self::tooLarge($max);
                    }
                    yield $cells;
                }

                break;
            }
        } catch (OpenSpoutException) {
            throw RefusedFile::because('unreadable');
        } finally {
            $reader->close();
        }
    }

    /** Counts what the archive's files unpack to, since its own numbers of their sizes may lie. */
    private static function unpack(string $path, int $max): void
    {
        $archive = new ZipArchive;
        if ($archive->open($path, ZipArchive::RDONLY) !== true) {
            throw RefusedFile::because('unreadable');
        }
        $size = 0;
        for ($at = 0; $at < $archive->numFiles; $at++) {
            $file = $archive->getStreamIndex($at);
            while ($file !== false && ! feof($file)) {
                $read = fread($file, 65_536);
                if ($read === false || $read === '') {
                    break;
                }
                $size += strlen($read);
                if ($size > $max) {
                    throw self::tooLarge($max);
                }
            }
        }
        $archive->close();
    }

    private static function tooLarge(int $max): ValidationException
    {
        return RefusedFile::because('too_large_unpacked', ['max' => max(1, $max >> 20)]);
    }

    private static function text(Cell $cell): string
    {
        $value = match (true) {
            $cell instanceof FormulaCell => $cell->getComputedValue(),
            $cell instanceof ErrorCell => $cell->getRawValue(),
            default => $cell->getValue(),
        };

        return match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            $value instanceof DateTimeInterface => $value->format($value->format('His') === '000000' ? 'Y-m-d' : 'Y-m-d H:i:s'),
            $value instanceof DateInterval => $value->format('%H:%I:%S'),
            // A sheet holds a phone number or a code of digits as a float.
            is_float($value) && floor($value) === $value && abs($value) < 1e15 => number_format($value, 0, '', ''),
            // A formula's 59.97 is 59.970000000000006 in the file, and a spreadsheet shows 15 digits.
            is_float($value) => sprintf('%.15H', $value),
            is_scalar($value) => (string) $value,
            default => '',
        };
    }
}
