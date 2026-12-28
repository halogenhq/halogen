<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\CustomEntry as Schema;
use Halogen\Schema\EntryBase;
use Halogen\Schema\Map;
use Halogen\Support\DrawnByHost;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** Shows a value in a component of the host's own, which its asset module registers under the component's name. */
final class CustomEntry extends Entry implements DrawnByHost
{
    /** @internal */
    public private(set) string $component = '';

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $props = [];

    /** @param ModelColumn<*, mixed> $column */
    public static function make(ModelColumn $column, string $component): self
    {
        $entry = new self($column);
        $entry->component = $component;

        return $entry;
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): mixed  $state
     */
    public static function computed(string $name, string $component, Closure $state): self
    {
        $entry = new self(new Computed($name, $state));
        $entry->component = $component;

        return $entry;
    }

    /**
     * Shows what a call loads for the record, by its key, as from another service. A custom column takes the same closure.
     *
     * @template TModel of Model
     *
     * @param  Closure(Collection<int, TModel>): iterable<array-key, mixed>  $load
     */
    public static function loaded(string $name, string $component, Closure $load): self
    {
        $entry = new self(Computed::loaded($name, $load));
        $entry->component = $component;

        return $entry;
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

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, $this->component, new Map($this->props));
    }
}
