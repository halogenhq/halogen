<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @property string $connection What it reads its jobs from, by the name of a property that Eloquent keeps for itself. */
final class Worker extends Model
{
    /**
     * @param  Columns<self>  $worker
     * @return list<TextColumn>
     */
    public static function columns(Columns $worker): array
    {
        return [
            TextColumn::make($worker->connection),
            TextColumn::make($worker->table), // @phpstan-ignore property.notFound
        ];
    }
}
