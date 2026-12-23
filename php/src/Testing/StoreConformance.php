<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Stores\CreatesRecords;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\StoredRecord;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use PHPUnit\Framework\Assert;
use SortDirection;

/**
 * Runs a store through what a resource relies on.
 *
 * @internal
 *
 * @template TRecord of Model
 */
final readonly class StoreConformance
{
    // Few enough that the fixtures span several pages.
    private const int PER_PAGE = 2;

    private const int MAX_PAGES = 1000;

    private string $name;

    private string $key;

    /** @param RecordStore<TRecord> $store */
    public function __construct(private RecordStore $store, private StoreFixtures $fixtures)
    {
        $this->name = $store::class;
        $this->key = new ($store->model())()->getKeyName();
    }

    public function check(): void
    {
        $this->givesEach();
        $listed = $this->list();
        $keys = array_map($this->keyOf(...), $listed);
        $this->hasKeys($this->fixtures->keys, $keys, 'lists');
        Assert::assertSame($keys, array_map($this->keyOf(...), $this->list()), "{$this->name} lists its records in another order each time.");
        if ($this->fixtures->search !== null) {
            [$text, $found] = $this->fixtures->search;
            $this->hasKeys($found, array_map($this->keyOf(...), $this->list(search: $text)), "finds for the search [{$text}]");
        }
        if ($this->fixtures->sort !== null) {
            $this->sorts($this->fixtures->sort, $keys);
        }
        foreach ($this->store instanceof FindsRecords ? $listed : [] as $record) {
            $this->finds($this->keyOf($record), $record, 'lists it');
        }
        if ($this->fixtures->outside !== null) {
            Assert::assertNotContains($this->fixtures->outside, $keys, "{$this->name} lists [{$this->fixtures->outside}], which the user may not see.");
            $this->finds($this->fixtures->outside, null, 'the user may not see it');
        }
        $written = $this->creates();
        $written = $this->updates() ?? $written ?? $keys[0] ?? null;
        if ($this->store instanceof DeletesRecords && $written !== null) {
            $this->store->delete($written);
            $this->finds($written, null, 'deleted it');
            Assert::assertNotContains($written, array_map($this->keyOf(...), $this->list()), "{$this->name} lists [{$written}], but deleted it.");
        }
    }

    /** A check that has nothing to run on would pass in silence. */
    private function givesEach(): void
    {
        $sorts = array_diff($this->store->sorts(), [$this->key]);
        Assert::assertGreaterThan(self::PER_PAGE, count($this->fixtures->keys), "Give {$this->name} three records at least, so that they span two pages.");
        foreach ([
            'search' => [$this->store->isSearchable(), 'searches'],
            'sort' => [$sorts !== [], 'sorts by ['.implode(', ', $sorts).']'],
            'create' => [$this->store instanceof CreatesRecords, 'creates'],
            'update' => [$this->store instanceof UpdatesRecords, 'updates'],
        ] as $fixture => [$isAble, $what]) {
            Assert::assertTrue($isAble || $this->fixtures->{$fixture} === null, "The fixtures give `{$fixture}`, and {$this->name} doesn't do it.");
            Assert::assertTrue(! $isAble || $this->fixtures->{$fixture} !== null, "{$this->name} {$what}: give the fixtures `{$fixture}`.");
        }
        Assert::assertTrue($this->fixtures->create === null || $this->fixtures->create instanceof ($this->store->model()), "The fixtures create a record of another model than {$this->store->model()}.");
        if ($this->fixtures->sort !== null) {
            Assert::assertContains($this->fixtures->sort, $sorts, "The fixtures sort by [{$this->fixtures->sort}], and {$this->name} doesn't.");
        }
        Assert::assertTrue($this->store instanceof FindsRecords || ! $this->store instanceof UpdatesRecords && ! $this->store instanceof DeletesRecords, "{$this->name} updates or deletes a record, and finds none: implement FindsRecords.");
    }

    /**
     * @param  array<string, SortDirection>  $sort
     * @return list<TRecord>
     */
    private function list(array $sort = [], ?string $search = null): array
    {
        $sort += [$this->key => SortDirection::Ascending];
        $records = $totals = [];
        for ($page = 1; $page <= self::MAX_PAGES; $page++) {
            $read = $this->store->records(new SourceQuery($search, [], $sort, [], $page, self::PER_PAGE));
            $rows = iterator_to_array($read->rows, false);
            $shown = array_slice($rows, 0, self::PER_PAGE);
            foreach ($shown as $record) {
                $key = $this->keyOf($record);
                Assert::assertArrayNotHasKey($key, $records, "{$this->name} lists [{$key}] on page {$page} again.");
                $records[$key] = StoredRecord::of($record);
            }
            if ($read->total !== null) {
                $totals[] = $read->total;
            }
            if ($read->total === null ? count($rows) <= self::PER_PAGE : $shown === [] || count($records) >= $read->total) {
                Assert::assertSame([], array_diff($totals, [count($records)]), "{$this->name} lists ".count($records).' records, and counts another total.');

                return array_values($records);
            }
        }
        Assert::fail("{$this->name} lists more than ".self::MAX_PAGES.' full pages.');
    }

    /** @param list<string> $byKey */
    private function sorts(string $column, array $byKey): void
    {
        $orders = [];
        foreach ([SortDirection::Ascending, SortDirection::Descending] as $direction) {
            $groups = [];
            $last = null;
            foreach ($this->list([$column => $direction]) as $record) {
                $value = json_encode($record->getAttribute($column));
                Assert::assertTrue($value === $last || ! isset($groups["{$value}"]), "{$this->name} sorts by [{$column}], and the records that hold [{$value}] are apart.");
                $groups["{$value}"][] = $this->keyOf($record);
                $last = $value;
            }
            $orders[] = $groups;
        }
        Assert::assertTrue(array_any($orders[0], fn (array $keys): bool => count($keys) > 1), "No two records hold the same [{$column}], so nothing shows how {$this->name} orders such records.");
        Assert::assertGreaterThan(1, count($orders[0]), "Every record holds the same [{$column}], so nothing shows that {$this->name} sorts by it.");
        Assert::assertSame(array_reverse(array_keys($orders[0])), array_keys($orders[1]), "{$this->name} doesn't turn the order of [{$column}] around.");
        foreach (array_merge(array_values($orders[0]), array_values($orders[1])) as $keys) {
            Assert::assertSame(array_values(array_intersect($byKey, $keys)), $keys, "{$this->name} doesn't order the records with the same [{$column}] by their key, which `\$query->sort` ends with.");
        }
    }

    private function creates(): ?string
    {
        $model = $this->store->model();
        $record = $this->fixtures->create;
        if (! $this->store instanceof CreatesRecords || ! $record instanceof $model) {
            return null;
        }
        /** @var TRecord $created */
        $created = StoredRecord::of($this->store->create($record));
        $key = $this->keyOf($created);
        $this->finds($key, $created, 'created it');
        Assert::assertContains($key, array_map($this->keyOf(...), $this->list()), "{$this->name} doesn't list [{$key}], but created it.");

        return $key;
    }

    private function updates(): ?string
    {
        if (! $this->store instanceof UpdatesRecords || $this->fixtures->update === null) {
            return null;
        }
        [$key, $change] = $this->fixtures->update;
        $found = $this->store->reach($key);
        if ($found === null) {
            Assert::fail("{$this->name} doesn't find [{$key}], which the fixtures update.");
        }
        $held = StoredRecord::of($found);
        $changed = clone $held;
        $change($changed);
        $version = null;
        if ($this->store instanceof VersionsRecords) {
            $version = $this->store->version($held);
            $current = null;
            try {
                $this->store->update($key, clone $changed, "{$version}-stale");
            } catch (StaleSave $stale) {
                $current = $stale->current;
            }
            Assert::assertNotNull($current, "{$this->name} saves [{$key}] with a version that isn't its own, in place of a StaleSave.");
            Assert::assertEquals($held->attributesToArray(), $current->attributesToArray(), "{$this->name} refuses a stale save of [{$key}] with another record than the one that it holds.");
            $this->finds($key, $held, 'refused a stale save of it');
        }
        /** @var TRecord $saved */
        $saved = StoredRecord::of($this->store->update($key, $changed, $version));
        $this->finds($this->keyOf($saved), $saved, 'saved it');

        return $this->keyOf($saved);
    }

    /** @param TRecord|null $expected */
    private function finds(string $key, ?Model $expected, string $but): void
    {
        if (! $this->store instanceof FindsRecords) {
            return;
        }
        $found = $this->store->reach($key);
        if ($expected === null) {
            Assert::assertNull($found, "{$this->name} finds [{$key}], but {$but}.");

            return;
        }
        Assert::assertNotNull($found, "{$this->name} doesn't find [{$key}], but {$but}.");
        Assert::assertEquals($expected->attributesToArray(), $found->attributesToArray(), "{$this->name} finds [{$key}] as another record than the one that it gave, but {$but}.");
    }

    /**
     * @param  list<string>  $expected
     * @param  list<string>  $actual
     */
    private function hasKeys(array $expected, array $actual, string $what): void
    {
        sort($expected);
        sort($actual);
        Assert::assertSame($expected, $actual, "{$this->name} {$what} other records than those of the fixtures.");
    }

    private function keyOf(Model $record): string
    {
        return WireNames::key($record);
    }
}
