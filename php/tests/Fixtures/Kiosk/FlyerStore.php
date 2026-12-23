<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\CreatesRecords;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use RuntimeException;

/**
 * @extends RecordStore<Flyer>
 *
 * @implements FindsRecords<Flyer>
 * @implements CreatesRecords<Flyer>
 * @implements UpdatesRecords<Flyer>
 * @implements VersionsRecords<Flyer>
 */
final class FlyerStore extends RecordStore implements ChecksExistence, CreatesRecords, DeletesRecords, FindsRecords, UpdatesRecords, VersionsRecords
{
    /** @var array<string, array<string, mixed>> What the service holds. */
    public static array $flyers = [];

    /** @var list<string> */
    public static array $calls = [];

    public static bool $isDown = false;

    protected string $model = Flyer::class;

    /** @param array<string, mixed> $attributes */
    public static function print(string $name, array $attributes = []): Flyer
    {
        self::$flyers[$name] = ['name' => $name, 'title' => Str::headline($name), 'copies' => 100, 'photo' => null, 'revision' => 1, ...$attributes];

        return new Flyer(self::$flyers[$name]);
    }

    public function records(SourceQuery $query): SourcePage
    {
        self::$calls[] = "records {$query->page}";
        $found = (new Collection(self::$flyers))->reject(fn (array $flyer): bool => $flyer['title'] === 'Secret')
            ->filter(fn (array $flyer): bool => $query->search === null || Str::contains(self::text($flyer['title']), $query->search, ignoreCase: true));
        $sorted = $found->sortBy(array_map(fn (string $column, \SortDirection $direction): array => [$column, $direction === \SortDirection::Descending ? 'desc' : 'asc'], array_keys($query->sort), array_values($query->sort)));

        return new SourcePage($sorted->slice($query->offset(), $query->perPage)->map(fn (array $flyer): Flyer => new Flyer($flyer))->values(), $sorted->count());
    }

    public function sortable(Columns $flyer): array
    {
        return [$flyer->name, $flyer->copies];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?Flyer
    {
        self::$calls[] = "find {$key}";
        $flyer = self::$flyers[$key] ?? null;

        return $flyer === null || $flyer['title'] === 'Secret' ? null : new Flyer($flyer);
    }

    public function exists(string $key): bool
    {
        return isset(self::$flyers[$key]);
    }

    public function create(Model $flyer): Model
    {
        self::answers();

        return self::print($flyer->name, $flyer->getAttributes());
    }

    public function update(string $key, Model $flyer, ?string $version): Model
    {
        self::answers();
        self::$calls[] = "update {$key} {$version}";
        $held = $this->find($key) ?? throw new RuntimeException("The service has no [{$key}].");
        if ($this->version($held) !== $version) {
            throw new StaleSave($held);
        }
        if ($flyer->name !== $key && isset(self::$flyers[$flyer->name])) {
            throw ValidationException::withMessages(['name' => 'Another flyer has this name.']);
        }
        unset(self::$flyers[$key]);

        return self::print($flyer->name, [...$flyer->getAttributes(), 'revision' => $held->revision + 1]);
    }

    public function delete(string $key): void
    {
        self::answers();
        self::$calls[] = "delete {$key}";
        unset(self::$flyers[$key]);
    }

    public function version(Model $flyer): string
    {
        return "r{$flyer->revision}";
    }

    private static function answers(): void
    {
        if (self::$isDown) {
            throw new RuntimeException('The service is down.');
        }
    }

    private static function text(mixed $value): string
    {
        return is_string($value) ? $value : '';
    }
}
