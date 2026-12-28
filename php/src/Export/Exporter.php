<?php

declare(strict_types=1);

namespace Halogen\Export;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\FormComponent;
use Halogen\Support\QueueConnection;
use Halogen\Transfers\TransferOptions;
use InvalidArgumentException;

/** A download of a list's records, in the columns that the user sees and those that it adds. */
final class Exporter
{
    private const int TIMEOUT = 300;

    // Between the end of a job that ran out of time and the queue's next try.
    private const int MARGIN = 5;

    /** @var non-empty-list<Format> */
    public private(set) array $formats;

    /** @internal */
    public private(set) int $maxRows = 50_000;

    /** @internal */
    public private(set) ?int $timeout = null;

    /** @internal */
    public private(set) bool $isQueued = false;

    /** @internal */
    public private(set) bool $selectsColumns = true;

    /** @internal */
    public private(set) ?string $fileDisk = null;

    /** @internal */
    public private(set) ?BoundAction $options = null;

    /** @param list<ExportColumn> $columns */
    private function __construct(public readonly array $columns)
    {
        $this->formats = [new Csv];
    }

    /** @param list<ExportColumn> $columns After the list's own. One of the same name writes the list's column its own way. */
    public static function make(array $columns = []): self
    {
        return new self($columns);
    }

    /** The kinds of file that the dialog offers, the first of which it starts with, in place of CSV alone. */
    public function formats(Format $format, Format ...$others): self
    {
        $this->formats = [$format, ...array_values($others)];

        return $this;
    }

    /** The most records that a download writes while the browser waits. A queue writes more of them. */
    public function maxRows(int $rows): self
    {
        $this->maxRows = $rows > 0 ? $rows : throw new InvalidArgumentException('An export holds one row at least.');

        return $this;
    }

    /** How long a file may take to write, in place of five minutes. Keep the connection's `retry_after` above it. */
    public function timeout(int $seconds): self
    {
        $this->timeout = $seconds > 0 ? $seconds : throw new InvalidArgumentException('An export takes one second at least.');

        return $this;
    }

    /** Writes every file from the queue, and tells its user under the bell. */
    public function queued(): self
    {
        $this->isQueued = true;

        return $this;
    }

    /** The user picks each column, rather than leaving out some. */
    public function withoutDefaultSelection(): self
    {
        $this->selectsColumns = false;

        return $this;
    }

    /** Where the queue keeps the files, in place of the panel's `filesDisk()`. */
    public function fileDisk(string $disk): self
    {
        $this->fileDisk = $disk;

        return $this;
    }

    /**
     * The fields that the dialog asks for, which fill the input that the columns' closures take: `options(ReaderOptions::class,
     * fn (Columns $options) => [...])`.
     *
     * @template TInput of Input
     *
     * @param  class-string<TInput>  $input
     * @param  Closure(Columns<TInput>): list<Field|FormComponent>  $components
     */
    public function options(string $input, Closure $components): self
    {
        $this->options = TransferOptions::ask('export', $input, $components);

        return $this;
    }

    /** @internal */
    public function downloadTimeout(): int
    {
        return $this->timeout ?? self::TIMEOUT;
    }

    /**
     * How long a job of it may take. Past `retry_after`, a second worker would start it beside the first.
     *
     * @internal
     */
    public function jobTimeout(): int
    {
        $retryAfter = QueueConnection::retryAfter();

        return $this->timeout ?? ($retryAfter === null ? self::TIMEOUT : max(1, min(self::TIMEOUT, $retryAfter - self::MARGIN)));
    }

    /** @internal */
    public function format(?string $id): ?Format
    {
        return $id === null ? $this->formats[0] : array_find($this->formats, fn (Format $format): bool => $format->id() === $id);
    }
}
