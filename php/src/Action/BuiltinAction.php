<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/** An action that the panel runs itself, in its own words unless `label()` gives others. */
abstract class BuiltinAction extends Modal implements Item
{
    public private(set) ?Closure $visible = null;

    final private function __construct() {}

    public static function make(): static
    {
        return new static;
    }

    /** @internal */
    abstract public function builtin(): string;

    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Record;
    }

    /**
     * Hides the action on the other records, which a run then refuses.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): bool  $visible
     */
    public function visibleUsing(Closure $visible): static
    {
        $this->visible = $visible;

        return $this;
    }
}
