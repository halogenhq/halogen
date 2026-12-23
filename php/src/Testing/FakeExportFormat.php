<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Export\Cell;
use Halogen\Export\ExportedColumn;
use Halogen\Export\Format;
use PHPUnit\Framework\Assert;

/**
 * Stands in for a format of the host's or of a plugin's: it writes a line of JSON for each row, and remembers the columns
 * and the rows of its files.
 */
final class FakeExportFormat implements Format
{
    /** @var list<array{columns: list<string>, rows: int}> */
    private array $files = [];

    private function __construct(private readonly string $id, private readonly string $extension) {}

    /** @param string $id In kebab case, by which the dialog names it too. */
    public static function make(string $id, string $extension): self
    {
        return new self($id, $extension);
    }

    public function id(): string
    {
        return $this->id;
    }

    public function label(): string
    {
        return $this->id;
    }

    public function extension(): string
    {
        return $this->extension;
    }

    public function contentType(): string
    {
        return 'application/octet-stream';
    }

    public function isStreamed(): bool
    {
        return true;
    }

    public function write(mixed $to, array $columns, iterable $rows): void
    {
        $names = array_map(fn (ExportedColumn $column): string => $column->name, $columns);
        $count = 0;
        foreach ($rows as $cells) {
            fwrite($to, json_encode(array_combine($names, array_map(fn (Cell $cell): string => $cell->text, $cells)), JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE)."\n");
            $count++;
        }
        $this->files[] = ['columns' => $names, 'rows' => $count];
    }

    /**
     * Asserts that it wrote a file of these columns, in their order, and of so many rows.
     *
     * @param  list<Column<*, mixed>|RelatedColumn<*, mixed>|string>  $columns
     */
    public function assertWrote(array $columns, int $rows): void
    {
        Assert::assertContains(['columns' => array_map(WireNames::column(...), $columns), 'rows' => $rows], $this->files, "The export format [{$this->id}] wrote no such file, but ".json_encode($this->files).'.');
    }

    public function assertNothingWritten(): void
    {
        Assert::assertSame([], $this->files, "The export format [{$this->id}] wrote a file.");
    }
}
