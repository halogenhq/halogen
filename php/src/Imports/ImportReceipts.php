<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Illuminate\Database\Connection;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\Date;

/**
 * What came of each row of the imports under way. A row that wrote a record has its receipt from the same transaction, so
 * that no retry writes it twice.
 *
 * @internal
 */
final readonly class ImportReceipts
{
    public const string TABLE = 'halogen_import_rows';

    public function __construct(private DatabaseManager $databases) {}

    private function connection(): Connection
    {
        return $this->databases->connection();
    }

    /** @return array<int, true> The rows from the first on that are done, by their places in the file. */
    public function done(ImportRun $run, int $from, int $count): array
    {
        return array_fill_keys($this->of($run)->whereBetween('line', [$from, $from + $count - 1])->pluck('line')->map(fn (mixed $line): int => is_numeric($line) ? (int) $line : -1)->all(), true);
    }

    public function keep(ImportRun $run, int $line, ?string $error = null): void
    {
        $this->connection()->table(self::TABLE)->insert(['import_id' => $run->id, 'line' => $line, 'error' => $error, 'created_at' => Date::now()]);
    }

    public function count(string $import): int
    {
        return $this->connection()->table(self::TABLE)->where('import_id', $import)->count();
    }

    /** @return array<int, string> Why each row that failed did. */
    public function errors(ImportRun $run): array
    {
        /** @var array<int, string> */
        return $this->of($run)->whereNotNull('error')->orderBy('line')->pluck('error', 'line')->all();
    }

    public function forget(ImportRun $run): void
    {
        $this->of($run)->delete();
    }

    /** Of the imports that a worker never finished. */
    public function prune(int $days): void
    {
        if ($this->isMigrated()) {
            $this->connection()->table(self::TABLE)->where('created_at', '<=', Date::now()->subDays($days))->delete();
        }
    }

    public function isMigrated(): bool
    {
        return $this->connection()->getSchemaBuilder()->hasTable(self::TABLE);
    }

    private function of(ImportRun $run): Builder
    {
        return $this->connection()->table(self::TABLE)->where('import_id', $run->id);
    }
}
