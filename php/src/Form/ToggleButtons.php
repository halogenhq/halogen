<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\ToggleButtons as Schema;
use Halogen\Support\WithoutIcons;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

final class ToggleButtons extends Field
{
    use FollowsFields, TakesColumns, TakesOptions, WithoutIcons;

    /** @var array<Color|CustomColor> */
    private array $colors = [];

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    /** @var array<string> */
    private array $tooltips = [];

    private bool $isMultiple = false;

    private bool $isGrouped = false;

    private bool $isFullWidth = false;

    private bool $hasHiddenButtonLabels = false;

    private ?ActionSize $size = null;

    /**
     * Give it its `options()`.
     *
     * @param  Column<Model|Input, string|int|float|BackedEnum|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to, with the icons and the colors that they have.
     *
     * @param  Column<Model|Input, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(Column $column): self
    {
        $field = self::ofEnum($column);
        $field->icons = $field->enumIcons();
        $field->colors = $field->enumColors();

        return $field;
    }

    /**
     * Offers yes and no.
     *
     * @param  Column<Model|Input, bool>  $column
     */
    public static function boolean(Column $column): self
    {
        return self::ofBoolean($column);
    }

    /** What the create page starts with, which is several values with `multiple()`. */
    public function default(string|int|bool|BackedEnum ...$values): self
    {
        return $this->setDefaults($values);
    }

    /** Chooses several, which a list of the model holds. */
    public function multiple(): self
    {
        $this->isMultiple = true;

        return $this;
    }

    /** @param array<Color|CustomColor> $colors By the option's value. */
    public function colors(array $colors): self
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By the option's value. */
    public function icons(array $icons): self
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** @param array<string> $tooltips By the option's value. */
    public function tooltips(array $tooltips): self
    {
        $this->tooltips = array_replace($this->tooltips, $tooltips);

        return $this;
    }

    /** Shows the icons alone. Each option then needs an icon and a tooltip, which names it. */
    public function hiddenButtonLabels(): self
    {
        $this->hasHiddenButtonLabels = true;

        return $this;
    }

    /** Joins the buttons. */
    public function grouped(): self
    {
        $this->isGrouped = true;

        return $this;
    }

    public function fullWidth(): self
    {
        $this->isFullWidth = true;

        return $this;
    }

    public function size(ActionSize $size): self
    {
        $this->size = $size;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            boolean: $this->isBoolean ?: Absent::Property,
            colors: self::mapOf($this->colors),
            columns: $this->columns,
            disabledOptions: $this->shownDisabled(),
            fullWidth: $this->isFullWidth ?: Absent::Property,
            gridDirection: $this->gridDirection,
            grouped: $this->isGrouped ?: Absent::Property,
            hiddenButtonLabels: $this->hasHiddenButtonLabels ?: Absent::Property,
            icons: self::mapOf($this->icons),
            multiple: $this->isMultiple ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            options: $this->shownOptions(),
            optionsFrom: $this->parentNames(),
            size: $this->size ?? Absent::Property,
            tooltips: self::mapOf($this->tooltips),
        );
    }

    /** @internal */
    public function problems(): array
    {
        $isUnnamed = fn (string|int $value): bool => ! isset($this->icons[$value], $this->tooltips[$value]);

        return [
            ...$this->optionProblems(['colors' => $this->colors, 'icons' => $this->icons, 'tooltips' => $this->tooltips]),
            ...($this->hasHiddenButtonLabels && array_any($this->values(), $isUnnamed)
                ? ['hides the labels of its buttons, which then need `icons()` and `tooltips()` for every option.'] : []),
            ...($this->hasHiddenButtonLabels && $this->findsOptions() ? ['hides the labels of its buttons, and `optionsUsing()` gives no icon to show instead: drop `hiddenButtonLabels()`.'] : []),
        ];
    }

    protected function isMultiple(): bool
    {
        return $this->isMultiple;
    }

    /** @return list<string|Closure> */
    private function countRules(): array
    {
        return $this->isMultiple ? ['array', 'list'] : [];
    }
}
