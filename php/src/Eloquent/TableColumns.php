<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Cache;

/**
 * What the database says of a table's columns, which a sort reads to leave the column's index of use.
 *
 * @internal
 */
final class TableColumns
{
    // A migration shows within this long.
    private const int SECONDS = 60;

    /** Whether a row may have no value in the column. */
    public static function takesNull(Model $model, string $column): bool
    {
        return $column !== $model->getKeyName() && (self::of($model)[$column]['nullable'] ?? true);
    }

    public static function isText(Model $model, string $column): bool
    {
        return in_array(self::kind($model, $column), [ValueKind::Text, null], true);
    }

    /** Whether PostgreSQL holds a UUID in the column, which it refuses to compare with any other text. */
    public static function isUuid(Model $model, string $column): bool
    {
        return $model->getConnection()->getDriverName() === 'pgsql' && (self::of($model)[$column]['isUuid'] ?? false);
    }

    /** Null where the engine's type doesn't tell. */
    public static function kind(Model $model, string $column): ?ValueKind
    {
        return ValueKind::tryFrom(self::of($model)[$column]['kind'] ?? '');
    }

    /** @return array<string, array{nullable: bool, kind: string|null, isUuid?: bool}> */
    private static function of(Model $model): array
    {
        $connection = $model->getConnection();

        return Cache::memo()->remember(
            'halogen.columns:'.hash('sha256', (string) json_encode([$connection->getName(), $connection->getDatabaseName(), $connection->getTablePrefix(), $model->getTable()])),
            self::SECONDS,
            fn (): array => array_map(
                fn (array $column): array => ['nullable' => $column['nullable'], 'kind' => ValueKind::ofColumn($column)?->value, 'isUuid' => $column['type_name'] === 'uuid'],
                array_column($connection->getSchemaBuilder()->getColumns($model->getTable()), null, 'name'),
            ),
        );
    }
}
