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
        return self::of($model)[$column]['text'] ?? true;
    }

    /** @return array<string, array{nullable: bool, text: bool}> */
    private static function of(Model $model): array
    {
        $connection = $model->getConnection();

        return Cache::remember(
            'halogen.columns:'.hash('sha256', (string) json_encode([$connection->getName(), $connection->getDatabaseName(), $connection->getTablePrefix(), $model->getTable()])),
            self::SECONDS,
            fn (): array => array_map(
                fn (array $column): array => ['nullable' => $column['nullable'], 'text' => in_array(ValueKind::ofColumn($column), [ValueKind::Text, null], true)],
                array_column($connection->getSchemaBuilder()->getColumns($model->getTable()), null, 'name'),
            ),
        );
    }
}
