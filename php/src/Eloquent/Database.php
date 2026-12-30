<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class Database
{
    /** Whether a query of the model reads the related one's table too, which another connection to the same database has. */
    public static function holds(Model $model, Model $related): bool
    {
        [$own, $other] = [$model->getConnection(), $related->getConnection()];
        if ($own->getName() === $other->getName()) {
            return true;
        }
        $server = fn (Connection $connection): array => array_map($connection->getConfig(...), ['driver', 'host', 'port', 'unix_socket']);

        // A table that names its database, as `stock.products`, needs the same server alone.
        return $server($own) == $server($other) && ($own->getConfig('database') === $other->getConfig('database') || str_contains($related->getTable(), '.'));
    }
}
