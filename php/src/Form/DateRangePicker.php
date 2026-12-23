<?php

declare(strict_types=1);

namespace Halogen\Form;

use Carbon\WeekDay;
use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\DateRangePicker as Schema;
use Halogen\Schema\Expr;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\Visibility;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;

/** Picks a start and an end in one calendar. The user fills in both or neither, and the end is never before the start. */
final class DateRangePicker implements FormComponent
{
    private ?string $label = null;

    private ?string $helperText = null;

    /** @var Map<'full'|int>|null */
    private ?Map $columnSpan = null;

    /** @var Map<int>|null */
    private ?Map $columnStart = null;

    /** @var Map<int>|null */
    private ?Map $columnOrder = null;

    private function __construct(private readonly DateTimePicker $start, private readonly DateTimePicker $end) {}

    /**
     * @param  Column<Model|Input, DateTimeInterface>  $start
     * @param  Column<Model|Input, DateTimeInterface>  $end
     */
    public static function make(Column $start, Column $end): self
    {
        $range = new self(DateTimePicker::make($start), DateTimePicker::make($end));
        $range->start->to($range->end);

        return $range;
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    public function startLabel(string $label): self
    {
        $this->start->label($label);

        return $this;
    }

    public function endLabel(string $label): self
    {
        $this->end->label($label);

        return $this;
    }

    public function helperText(string $text): self
    {
        $this->helperText = $text;

        return $this;
    }

    public function required(): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->required());
    }

    public function requiredWhen(Expr $condition): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->requiredWhen($condition));
    }

    public function disabled(): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->disabled());
    }

    public function disabledWhen(Expr $condition): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->disabledWhen($condition));
    }

    public function withoutTime(): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->withoutTime());
    }

    public function withoutSeconds(): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->withoutSeconds());
    }

    public function withoutTimezone(): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->withoutTimezone());
    }

    /** The IANA time zone to pick in, such as `Asia/Ho_Chi_Minh`. The application's, unless set. */
    public function timezone(string $timezone): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->timezone($timezone));
    }

    public function minDate(DateTimeInterface $date): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->minDate($date));
    }

    public function maxDate(DateTimeInterface $date): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->maxDate($date));
    }

    /** Takes a range that starts after today or after this moment, as the form validates. */
    public function afterDate(RelativeDate $date): self
    {
        $this->start->afterDate($date);

        return $this;
    }

    /** Takes a range that ends before today or before this moment. */
    public function beforeDate(RelativeDate $date): self
    {
        $this->end->beforeDate($date);

        return $this;
    }

    /** The dates that neither end can be. A range may hold one. */
    public function disabledDates(DateTimeInterface ...$dates): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->disabledDates(...$dates));
    }

    public function firstDayOfWeek(WeekDay $day): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->firstDayOfWeek($day));
    }

    public function minutesStep(int $minutes): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->minutesStep($minutes));
    }

    public function hiddenOn(Operation ...$operations): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->hiddenOn(...$operations));
    }

    public function visibleOn(Operation ...$operations): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->visibleOn(...$operations));
    }

    public function hiddenWhen(Expr $condition): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->hiddenWhen($condition));
    }

    public function visibleWhen(Expr $condition): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->visibleWhen($condition));
    }

    public function visibleFor(string $ability): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->visibleFor($ability));
    }

    public function editableFor(string $ability): self
    {
        return $this->both(fn (DateTimePicker $end) => $end->editableFor($ability));
    }

    public function columnSpan(int $columns): self
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    public function columnSpanFull(): self
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    /** @param int|array<string, int> $start One column, or one by the container's size, as in `['default' => 1, 'xl' => 2]`. */
    public function columnStart(int|array $start): self
    {
        $this->columnStart = Responsive::counts($start);

        return $this;
    }

    /** @param int|array<string, int> $order One place, or one by the container's size, as in `['default' => 0, 'xl' => -1]`. */
    public function columnOrder(int|array $order): self
    {
        $this->columnOrder = Responsive::counts($order);

        return $this;
    }

    /**
     * @internal
     *
     * @return array{DateTimePicker, DateTimePicker}
     */
    public function fields(): array
    {
        return [$this->start, $this->end];
    }

    /**
     * @internal
     *
     * @param  non-empty-list<Field>  $fields
     */
    public function toSchema(array $fields): Schema
    {
        $start = $this->start->base();

        return new Schema(
            children: array_map(fn (Field $end) => $end->toSchema(), $fields),
            label: $this->label ?? $start->label,
            visibility: new Visibility($start->hiddenOn, $start->hiddenWhen, $start->visibleWhen),
            columnOrder: $this->columnOrder ?? Absent::Property,
            columnSpan: $this->columnSpan ?? Absent::Property,
            columnStart: $this->columnStart ?? Absent::Property,
            helperText: $this->helperText ?? Absent::Property,
        );
    }

    /** @param callable(DateTimePicker): DateTimePicker $configure */
    private function both(callable $configure): self
    {
        array_map($configure, $this->fields());

        return $this;
    }
}
