<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;

use function Illuminate\Support\enum_value;

/** What a row shows while an optimistic action runs. */
final class RowPatch
{
    /** @var array<string, mixed> */
    public private(set) array $values = [];

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /**
     * @template TValue
     *
     * @param  Column<Model, TValue>  $column
     * @param  TValue|null  $value
     */
    public function set(Column $column, mixed $value): self
    {
        $this->values[$column->name()] = enum_value($value);

        return $this;
    }
}
