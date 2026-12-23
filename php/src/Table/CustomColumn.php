<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\CustomColumn as Schema;
use Halogen\Schema\Map;
use Halogen\Support\DrawnByHost;
use Illuminate\Database\Eloquent\Model;

/** Shows each value in a component of the host's own, which its asset module registers under the component's name. */
final class CustomColumn extends Column implements DrawnByHost
{
    use DescribesCells, NamesColumns;

    /** @internal */
    public private(set) string $component = '';

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $props = [];

    /** @param ModelColumn<Model, mixed> $column */
    public static function make(ModelColumn $column, string $component): self
    {
        return (new self($column))->drawnBy($component);
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function relationship(RelatedColumn $column, string $component): self
    {
        return (new self($column))->drawnBy($component);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): mixed  $state
     */
    public static function computed(string $name, string $component, Closure $state): self
    {
        return (new self(new Computed($name, $state)))->drawnBy($component);
    }

    /** @param array<string, mixed> $props What the component takes beside the value, for any user to read. */
    public function props(array $props): self
    {
        $this->props = $props;

        return $this;
    }

    public function accepts(): array
    {
        return ValueKind::cases();
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            $this->component,
            new Map($this->props),
            description: $this->description?->name() ?? Absent::Property,
            tooltip: $this->tooltip ?? Absent::Property,
        );
    }

    private function drawnBy(string $component): self
    {
        $this->component = $component;

        return $this;
    }
}
