<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;

/**
 * A rule that asks the database whether a record has the value.
 *
 * @internal
 */
final readonly class Lookup
{
    /**
     * @param  RuleKind::Unique|RuleKind::Exists  $kind
     * @param  Column<Model, mixed>|null  $column  The field's own, unless set.
     * @param  (Closure(Builder): mixed)|null  $where
     */
    public function __construct(public RuleKind $kind, public ?Column $column = null, public ?Closure $where = null) {}
}
