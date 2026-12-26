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

    /**
     * Whether a relation manager keeps the action on its owner's View page while it is read-only, as it does the host's own.
     *
     * @internal
     *
     * @param  Item|class-string<HasDefinition<*, *>>  $item
     */
    public static function isOnReadOnly(Item|string $item): bool
    {
        return ! $item instanceof self || $item instanceof ViewAction || $item instanceof ExportAction || $item instanceof ExportBulkAction || $item instanceof ImpersonateAction;
    }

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
