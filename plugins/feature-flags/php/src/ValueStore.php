<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Illuminate\Contracts\Config\Repository as Config;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Collection;
use stdClass;

/** Where Pennant's default store keeps the values. Only a table of the database can be listed. */
final class ValueStore
{
    private ?bool $hasTable = null;

    public function __construct(private readonly Config $config, private readonly DatabaseManager $database) {}

    /** The table, or null where no query reads the values. */
    public function values(): ?Builder
    {
        return $this->isDatabase() && $this->hasTable() ? $this->database->connection($this->setting('connection'))->table($this->table()) : null;
    }

    /**
     * One pass over the table, which has no index on what is stored.
     *
     * @param  array<array-key, string>  $flags
     * @return Collection<string, Counts>|null By the flag's name, without the flags that have no values.
     */
    public function counts(array $flags): ?Collection
    {
        return $this->values()?->whereIn('name', $flags)->groupBy('name')
            ->selectRaw("name, count(*) as stored, sum(case when value = 'true' then 1 else 0 end) as is_on, sum(case when value = 'false' then 1 else 0 end) as is_off")
            ->get()
            ->mapWithKeys(fn (stdClass $row): array => [(string) $row->name => new Counts((int) $row->is_on, (int) $row->is_off, (int) $row->stored - (int) $row->is_on - (int) $row->is_off)]);
    }

    /** Whether a value outlives the request, so that a change means something. */
    public function isKept(): bool
    {
        return $this->setting('driver') !== 'array';
    }

    /** Why the page lists no values, or can't change any. */
    public function notice(): ?string
    {
        return match (true) {
            ! $this->isKept() => trans()->string('The flags\' values are in memory, so there\'s nothing to change here.'),
            ! $this->isDatabase() => trans()->string('The application\'s store can\'t list who has a flag. You can still turn it on or off.'),
            ! $this->hasTable() => trans()->string('The database has no [:table] table. Run the migrations of Laravel Pennant.', ['table' => $this->table()]),
            default => null,
        };
    }

    private function isDatabase(): bool
    {
        return $this->setting('driver') === 'database';
    }

    private function hasTable(): bool
    {
        return $this->hasTable ??= $this->database->connection($this->setting('connection'))->getSchemaBuilder()->hasTable($this->table());
    }

    private function table(): string
    {
        return $this->setting('table') ?? 'features';
    }

    private function setting(string $name): ?string
    {
        $value = $this->config->get('pennant.stores.'.$this->config->string('pennant.default').".{$name}");

        return is_string($value) ? $value : null;
    }
}
