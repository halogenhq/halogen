<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Schema\Select as Schema;
use Illuminate\Database\Eloquent\Model;

/**
 * The record of a polymorphic relation, among those of the type that the form holds.
 *
 * @internal
 */
final class MorphKey extends Field implements ChoosesRecords, OpensRecords
{
    public string $typeName = '';

    public string $typeAttribute = '';

    /** @var array<string, OfferedRecords> By the type's morph name. */
    public array $types = [];

    public bool $isNullable = false;

    /** @var array<string, OptionModals> */
    private array $modals = [];

    /** @param Column<Model, mixed> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function grant(Closure $grant): void
    {
        $granted = array_map(fn (OfferedRecords $offered): OptionModals => $grant($this, $offered), $this->types);
        $this->modals = array_filter($granted, fn (OptionModals $modals): bool => (array) $modals->jsonSerialize() !== []);
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number];
    }

    public function relatedRecords(?string $type = null): ?OfferedRecords
    {
        return $this->types[$type ?? ''] ?? null;
    }

    public function link(): ?Link
    {
        return null;
    }

    public function dependsOn(): array
    {
        return [$this->typeName];
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            nullable: $this->isNullable ?: Absent::Property,
            optionsFrom: $this->typeName,
            searchResults: true,
            searchable: true,
            typeModals: $this->modals === [] ? Absent::Property : new Map($this->modals),
        );
    }

    public function validationRules(): array
    {
        return [];
    }

    public function rulesBeside(SubmittedForm $form): array
    {
        return [...parent::rulesBeside($form), ...($this->isNullable && filled($form->values->get($this->typeName)) ? [new RequiredWith($this->typeAttribute)] : [])];
    }

    public function mayWriteNull(): bool
    {
        return $this->isNullable && parent::mayWriteNull();
    }
}
