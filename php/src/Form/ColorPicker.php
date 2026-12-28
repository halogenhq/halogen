<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\ColorFormat;
use Halogen\Schema\ColorPicker as Schema;
use Halogen\Support\CssColor;
use Illuminate\Database\Eloquent\Model;

final class ColorPicker extends Field
{
    use TakesNull;

    private ColorFormat $format = ColorFormat::Hex;

    private bool $hasAlpha = false;

    /** @var list<string> */
    private array $swatches = [];

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string $color): self
    {
        return $this->setDefault($color);
    }

    /** The CSS notation that the column holds, which is `#rrggbb` unless set. */
    public function format(ColorFormat $format): self
    {
        $this->format = $format;

        return $this;
    }

    /** Picks a transparency too. */
    public function alpha(): self
    {
        $this->hasAlpha = true;

        return $this;
    }

    public function swatches(string ...$colors): self
    {
        $this->swatches = [...$this->swatches, ...array_values($colors)];

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            alpha: $this->hasAlpha ?: Absent::Property,
            format: $this->format === ColorFormat::Hex ? Absent::Property : $this->format,
            nullable: $this->isNullable ?: Absent::Property,
            swatches: $this->swatches ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', function (string $attribute, mixed $value, Closure $fail): void {
            if (! is_string($value) || ! CssColor::isValid($value, $this->format)) {
                $fail(Catalog::current()->message($this->format === ColorFormat::Hex ? 'validation.hex_color' : 'validation.color'));
            }
        }];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        return is_string($value) ? trim($value) : $value;
    }

    /** @internal */
    public function problems(): array
    {
        $colors = array_filter([$this->fixedDefault(), ...$this->swatches], is_string(...));
        $wrong = array_filter($colors, fn (string $color): bool => ! CssColor::isValid($color, $this->format));

        return array_values(array_map(fn (string $color): string => "offers [{$color}], which isn't a color in {$this->format->value}.", $wrong));
    }
}
