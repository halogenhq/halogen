<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Trash;
use Halogen\Schema\TrashedFilter as Schema;
use Illuminate\Database\Eloquent\Builder;

/** Shows the deleted records of a model that uses SoftDeletes, beside the others or alone. A list leaves them out until then. */
final class TrashedFilter extends ValueFilter
{
    public static function make(): self
    {
        return new self(null, 'trashed');
    }

    public function accepts(): array
    {
        return [];
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base());
    }

    /** @return '0'|'1'|null */
    public function read(string|array $asked): ?string
    {
        return match ($asked) {
            '1', 'true' => '1',
            '0', 'false' => '0',
            default => null,
        };
    }

    public function initial(): null
    {
        return null;
    }

    public function apply(Builder $query, string|array $value): void
    {
        if ($value === '0') {
            $query->whereNotNull($query->qualifyColumn(Trash::column($query->getModel())));
        }
    }
}
