<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPicker as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;

/** Picks one of the panel's icons, whose name the column holds. */
final class IconPicker extends Field
{
    use NeedsValue;

    /** @var list<Icon> */
    private array $only = [];

    /** @param Column<Model|Input, string|Icon> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(Icon $icon): self
    {
        return $this->setDefault($icon);
    }

    /** The icons that the picker offers, in this order. */
    public function only(Icon $icon, Icon ...$others): self
    {
        $this->only = array_values([$icon, ...$others]);

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), nullable: $this->isNullable ?: Absent::Property);
    }

    /** @internal */
    public function validationRules(): array
    {
        return [...$this->presence(), function (string $attribute, mixed $value, Closure $fail): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $icon = is_string($value) ? Icon::tryFrom($value) : null;
            if ($icon === null || ! $this->offers($icon)) {
                $fail('validation.in')->translate();
            }
        }];
    }

    /** @internal */
    public function problems(): array
    {
        $default = $this->fixedDefault();

        return is_string($default) && ! $this->offers(Icon::from($default)) ? ["starts with [{$default}], which it doesn't offer."] : [];
    }

    /**
     * @internal
     *
     * @return list<Icon> None where it offers every icon.
     */
    public function offered(): array
    {
        return $this->only;
    }

    protected function needsChoice(): bool
    {
        return ! $this->isNullable;
    }

    private function offers(Icon $icon): bool
    {
        return $this->only === [] || in_array($icon, $this->only, true);
    }
}
