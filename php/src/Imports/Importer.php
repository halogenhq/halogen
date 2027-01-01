<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\FormComponent;
use Halogen\Transfers\TransferOptions;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/** Creates and updates records from a CSV file or an Excel workbook, each row through the resource's form and its policy. */
final class Importer
{
    /** @internal */
    public private(set) int $maxRows = 10_000;

    /** @internal */
    public private(set) int $maxBytes = 20 * 1024 * 1024;

    /** @internal */
    public private(set) int $headerOffset = 0;

    /** @internal */
    public private(set) ?string $csvEncoding = null;

    /**
     * @internal
     *
     * @var int<1, max>
     */
    public private(set) int $chunkSize = 100;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $resolve = null;

    /** @internal */
    public private(set) bool $isUpdateOnly = false;

    /**
     * @internal
     *
     * @var list<array{ModelColumn<*, mixed>, Closure}>
     */
    public private(set) array $fills = [];

    /** @internal */
    public private(set) ?string $fileDisk = null;

    /** @internal */
    public private(set) ?BoundAction $options = null;

    /** @param list<ImportColumn> $columns */
    private function __construct(public readonly array $columns) {}

    /** @param list<ImportColumn> $columns */
    public static function make(array $columns): self
    {
        return new self($columns);
    }

    /** The most rows that a file holds. */
    public function maxRows(int $rows): self
    {
        $this->maxRows = self::positive($rows);

        return $this;
    }

    /** How large the file may be. A workbook unpacks to ten times as much at most. */
    public function maxBytes(int $bytes): self
    {
        $this->maxBytes = self::positive($bytes);

        return $this;
    }

    /** How many rows stand above the header, such as a sheet's title. Blank rows count for none. */
    public function headerOffset(int $rows): self
    {
        $this->headerOffset = max(0, $rows);

        return $this;
    }

    /**
     * The encoding of a CSV file that isn't UTF-8 or UTF-16, by its name in the WHATWG Encoding Standard, such as
     * `windows-1258`. Windows-1252, unless set.
     */
    public function csvEncoding(string $name): self
    {
        $this->csvEncoding = strtolower($name);

        return $this;
    }

    /** How many rows one job writes. */
    public function chunkSize(int $rows): self
    {
        $this->chunkSize = self::positive($rows);

        return $this;
    }

    /**
     * Updates the record that holds the row's value of the column, rather than creating another. The import has the column.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function resolveRecord(ModelColumn $column): self
    {
        $this->resolve = $column;

        return $this;
    }

    /** Refuses a row that `resolveRecord()` finds no record for. */
    public function updateOnly(): self
    {
        $this->isUpdateOnly = true;

        return $this;
    }

    /**
     * Gives a record that a row creates a value that the file doesn't hold.
     *
     * @template TValue
     *
     * @param  ModelColumn<*, TValue>  $column
     * @param  TValue  $value
     */
    public function fillOnCreate(ModelColumn $column, mixed $value): self
    {
        return $this->fillOnCreateUsing($column, static fn (Input $options): mixed => $value);
    }

    /**
     * As `fillOnCreate()`, with a value that the import's options decide.
     *
     * @template TOptions of Input
     *
     * @param  ModelColumn<*, mixed>  $column
     * @param  Closure(TOptions): mixed  $value  It takes the import's options.
     */
    public function fillOnCreateUsing(ModelColumn $column, Closure $value): self
    {
        $this->fills[] = [$column, $value];

        return $this;
    }

    /** Where the queue keeps the rows, in place of the panel's `filesDisk()`. */
    public function fileDisk(string $disk): self
    {
        $this->fileDisk = $disk;

        return $this;
    }

    /**
     * The fields that the dialog asks for beside the file, which fill the input that the closures take: `options(SignUpOptions::class,
     * fn (Columns $options) => [...])`.
     *
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  Closure(Columns<TInput>): list<Field|FormComponent>  $components
     */
    public function options(string $input, Closure $components): self
    {
        $this->options = TransferOptions::ask('import', $input, $components);

        return $this;
    }

    /** @return int<1, max> */
    private static function positive(int $number): int
    {
        return $number > 0 ? $number : throw new InvalidArgumentException('An import takes one row, of one byte, at least.');
    }
}
