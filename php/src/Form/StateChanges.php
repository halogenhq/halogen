<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\FieldPatch;
use Halogen\Schema\FormStatePatch;
use Halogen\Schema\Map;
use Halogen\Schema\SelectOption;

/**
 * What the hooks of one request changed in a form, by the paths of its fields.
 *
 * @internal
 */
final class StateChanges
{
    /** @var array<string, mixed> */
    public private(set) array $values = [];

    /** @var array<string, array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool}> */
    private array $fields = [];

    public function set(string $path, mixed $value): void
    {
        $this->values[$path] = $value;
    }

    /** @param array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool} $change */
    public function show(string $path, array $change): void
    {
        $this->fields[$path] = [...$this->fields[$path] ?? [], ...$change];
    }

    public function toPatch(): FormStatePatch
    {
        return new FormStatePatch(
            fields: $this->fields === [] ? Absent::Property : new Map(array_map(fn (array $change): FieldPatch => new FieldPatch(...$change), $this->fields)),
            state: $this->values === [] ? Absent::Property : new Map($this->values),
        );
    }
}
