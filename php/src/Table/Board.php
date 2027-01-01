<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\OfferedRecords;
use Halogen\Form\OptionSettings;
use Halogen\Schema\Absent;
use Halogen\Schema\Board as Schema;
use Halogen\Schema\BoardColumn;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Support\EnumLabels;
use Halogen\Support\EnumLooks;
use Halogen\Support\WithoutIcons;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;

/**
 * Shows the records in columns by the value of one of theirs. A card that moves writes the value through the form's field of
 * that column, as a cell of the list does.
 */
final class Board
{
    use WithoutIcons;

    /** @var array<string> */
    private array $labels = [];

    /** @var array<Color|CustomColor> */
    private array $colors = [];

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    private bool $isNullable = false;

    /** @internal Whether a case of the enum has no column. */
    public private(set) bool $leavesOut = false;

    private ?Closure $canMove = null;

    private ?int $optionsLimit = null;

    /**
     * @param  Column<Model, mixed>  $column
     * @param  RelatedColumn<*, mixed>|null  $title
     */
    private function __construct(
        /** @internal */
        public readonly Column $column,
        /** @internal */
        public readonly ?RelatedColumn $title = null,
    ) {}

    /** @param Column<Model, string|int> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * A column for each case of the enum that the model casts the column to, with its label, its color and its icon.
     *
     * @param  Column<Model, BackedEnum>  $column
     */
    public static function enum(Column $column): self
    {
        $board = new self($column);
        $board->labels = EnumLabels::ofColumn($column) ?? [];
        $enum = $column->holder()->getCasts()[$column->name()] ?? null;
        if (is_string($enum) && is_a($enum, BackedEnum::class, true)) {
            $board->colors = EnumLooks::colors($enum::cases());
            $board->icons = EnumLooks::icons($enum::cases());
        }

        return $board;
    }

    /**
     * A column for each related record that the user lists, by its title: `$post->author->name`.
     *
     * @param  RelatedColumn<*, mixed>  $title
     */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title->foreignKey(), $title);
    }

    /** How many related records have a column, the first by title, which are 50 unless set. */
    public function optionsLimit(int $limit): self
    {
        $this->optionsLimit = $limit;

        return $this;
    }

    /** @param array<string> $labels The label of each column, by its value. */
    public function columns(array $labels): self
    {
        $this->labels = $labels;

        return $this;
    }

    /** Shows the columns of these cases alone, in this order. */
    public function only(BackedEnum ...$cases): self
    {
        $labels = [];
        foreach ($cases as $case) {
            $labels[$case->value] = $this->labels[$case->value] ?? (string) $case->value;
        }
        $this->leavesOut = array_diff_key($this->labels, $labels) !== [];
        $this->labels = $labels;

        return $this;
    }

    /** @param array<Color|CustomColor> $colors The color of each column, by its value. */
    public function colors(array $colors): self
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons The icon of each column, by its value. */
    public function icons(array $icons): self
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** Starts with a column of the records without a value. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /**
     * Refuses a move that the closure returns false for, or a denied response with the reason. It takes the record as it is
     * stored, the value that the card moves to, and the user.
     *
     * @template TModel of Model
     * @template TValue
     * @template TUser of Authenticatable
     *
     * @param  Closure(TModel, TValue, TUser): (bool|Response)  $canMove
     */
    public function canMoveUsing(Closure $canMove): self
    {
        $this->canMove = $canMove;

        return $this;
    }

    /** @internal */
    public function answer(Model $record, mixed $to, ?Authenticatable $user): Response
    {
        $answer = $this->canMove === null ? true : ($user === null ? false : ($this->canMove)($record, $to, $user));

        return $answer instanceof Response ? $answer : ($answer === true ? Response::allow() : Response::deny());
    }

    /** @internal The value of the record's column. */
    public function valueOf(Model $record): mixed
    {
        $value = $record->getAttribute($this->column->name());

        return $this->title === null ? $value : $this->title->key($value);
    }

    /** @internal */
    public function takes(mixed $value): bool
    {
        if ($value === null || $value === '') {
            return $this->isNullable;
        }

        return $this->title !== null || is_scalar($value) && array_key_exists((string) $value, $this->labels);
    }

    /** @internal */
    public function offeredRecords(): ?OfferedRecords
    {
        return $this->title === null ? null : OfferedRecords::of($this->title, $this->optionsLimit === null ? new OptionSettings : new OptionSettings($this->optionsLimit));
    }

    /**
     * The values of its columns, or none of those by a relation.
     *
     * @internal
     *
     * @return list<string|null>
     */
    public function values(): array
    {
        return [...($this->isNullable ? [null] : []), ...array_map(strval(...), array_keys($this->labels))];
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return array_keys(array_filter([
            'has no columns: call columns().' => $this->title === null && $this->labels === [],
            'has a column for each related record, which needs a belongs-to relation.' => $this->title !== null && ! $this->title->isBelongsTo(),
            'has no column for a related record, which optionsLimit() counts: start it with Board::relationship().' => $this->optionsLimit !== null && $this->title === null,
            'shows no column: give optionsLimit() one at least.' => $this->optionsLimit !== null && $this->optionsLimit < 1,
            'has columns(), and a column for each related record too.' => $this->title !== null && $this->labels !== [],
        ]));
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->column->name(), $this->title !== null ? Absent::Property : array_values(Arr::map($this->labels, fn (string $label, int|string $value): BoardColumn => new BoardColumn(
            $label,
            (string) $value,
            color: $this->colors[$value] ?? Absent::Property,
            icon: $this->icons[$value] ?? Absent::Property,
        ))));
    }
}
