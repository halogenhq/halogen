<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\Radio as Schema;
use Illuminate\Database\Eloquent\Model;

final class Radio extends Field
{
    use FollowsFields, TakesCards, TakesColumns, TakesOptions;

    /** @var array<string> */
    private array $descriptions = [];

    private bool $isInline = false;

    /**
     * Give it its `options()`.
     *
     * @param  Column<Model|Input, string|int|float|BackedEnum>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to.
     *
     * @param  Column<Model|Input, BackedEnum>  $column
     */
    public static function enum(Column $column): self
    {
        return self::ofEnum($column);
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

    /** What the create page starts with. */
    public function default(string|int|bool|BackedEnum $value): self
    {
        return $this->setDefault($value);
    }

    /** @param array<string> $descriptions By the option's value. */
    public function descriptions(array $descriptions): self
    {
        $this->descriptions = array_replace($this->descriptions, $descriptions);

        return $this;
    }

    public function inline(): self
    {
        $this->isInline = true;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            boolean: $this->isBoolean ?: Absent::Property,
            cards: $this->isCards ?: Absent::Property,
            columns: $this->columns,
            descriptions: self::mapOf($this->descriptions),
            disabledOptions: $this->shownDisabled(),
            gridDirection: $this->gridDirection,
            icons: self::mapOf($this->cardIcons()),
            inline: $this->isInline ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            options: $this->shownOptions(),
            optionsFrom: $this->parentNames(),
        );
    }

    /** @internal */
    public function problems(): array
    {
        return $this->optionProblems(['descriptions' => $this->descriptions, 'icons' => $this->icons]);
    }
}
