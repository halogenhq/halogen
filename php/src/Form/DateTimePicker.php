<?php

declare(strict_types=1);

namespace Halogen\Form;

use Carbon\CarbonInterface;
use Carbon\WeekDay;
use Closure;
use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\DateTimePicker as Schema;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Validator;
use Illuminate\Translation\PotentiallyTranslatedString;

/** Picks a date and a time, which the browser sends in UTC, or a date alone where the model casts the column to `date`. */
final class DateTimePicker extends Field
{
    use StepsMinutes;

    private const string WIRE = 'Y-m-d\TH:i:s\Z';

    private const string WALL = 'Y-m-d\TH:i:s';

    private const string MOMENTS = 'Y-m-d\TH:i:s\Z,Y-m-d\TH:i:s.v\Z,Y-m-d\TH:i:sP';

    private bool $hasTime = true;

    private bool $hasTimezone = true;

    private ?WeekDay $firstDayOfWeek = null;

    /** @var list<string> */
    private array $disabledDates = [];

    /** @var Column<Model|Input, DateTimeInterface>|null The other end of a range. */
    private ?Column $start = null;

    /** @var Column<Model|Input, DateTimeInterface>|null */
    private ?Column $end = null;

    private ?string $timezone = null;

    private ?string $minDate = null;

    private ?string $maxDate = null;

    private Icon|CustomIcon|null $prefixIcon = null;

    private Icon|CustomIcon|null $suffixIcon = null;

    /** @param Column<Model|Input, DateTimeInterface> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(DateTimeInterface $value): self
    {
        return $this->setDefault($value);
    }

    public function withoutTime(): self
    {
        $this->hasTime = false;

        return $this;
    }

    /** The IANA time zone to pick in, such as `Asia/Ho_Chi_Minh`. The panel's, unless set. */
    public function timezone(string $timezone): self
    {
        $this->timezone = $timezone;

        return $this;
    }

    /** Picks the time that a clock on the wall shows, which no time zone shifts. The column holds its digits as they are. */
    public function withoutTimezone(): self
    {
        $this->hasTimezone = false;

        return $this;
    }

    /** The day that the calendar's weeks start on, which is the page's locale's unless set. */
    public function firstDayOfWeek(WeekDay $day): self
    {
        $this->firstDayOfWeek = $day;

        return $this;
    }

    /** The dates that the user can't pick, in the picker's time zone. */
    public function disabledDates(DateTimeInterface ...$dates): self
    {
        $this->disabledDates = [...$this->disabledDates, ...array_map(fn (DateTimeInterface $date): string => $date->format('Y-m-d'), array_values($dates))];

        return $this;
    }

    /** The earliest date, in the picker's time zone. */
    public function minDate(DateTimeInterface $date): self
    {
        $this->minDate = $date->format('Y-m-d');

        return $this;
    }

    /** The latest date, in the picker's time zone. */
    public function maxDate(DateTimeInterface $date): self
    {
        $this->maxDate = $date->format('Y-m-d');

        return $this;
    }

    /** Takes a value after today or after this moment, as the form validates. */
    public function afterDate(RelativeDate $date): self
    {
        return $this->relativeTo($date, RuleKind::After);
    }

    public function beforeDate(RelativeDate $date): self
    {
        return $this->relativeTo($date, RuleKind::Before);
    }

    /**
     * Takes a value after another field's, which leaves it free while it has none.
     *
     * @param  Column<Model|Input, DateTimeInterface>  $column
     */
    public function after(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::After, static fn (int $order): bool => $order > 0);
    }

    /** @param Column<Model|Input, DateTimeInterface> $column */
    public function afterOrEqual(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::AfterOrEqual, static fn (int $order): bool => $order >= 0);
    }

    /** @param Column<Model|Input, DateTimeInterface> $column */
    public function before(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::Before, static fn (int $order): bool => $order < 0);
    }

    /** @param Column<Model|Input, DateTimeInterface> $column */
    public function beforeOrEqual(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::BeforeOrEqual, static fn (int $order): bool => $order <= 0);
    }

    public function prefixIcon(Icon|CustomIcon $icon): self
    {
        $this->prefixIcon = $icon;

        return $this;
    }

    public function suffixIcon(Icon|CustomIcon $icon): self
    {
        $this->suffixIcon = $icon;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Date];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            // A suffix icon takes 1rem beside the calendar's button.
            inputWidth: $this->suffixIcon === null ? '10rem' : '11rem',
            disabledDates: $this->disabledDates ?: Absent::Property,
            firstDayOfWeek: $this->firstDayOfWeek->value ?? Absent::Property,
            maxDate: $this->maxDate ?? Absent::Property,
            minDate: $this->minDate ?? Absent::Property,
            minutesStep: $this->minutesStep ?? Absent::Property,
            native: $this->isNative ?: Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            timezone: $this->timezone ?? Absent::Property,
            withoutSeconds: $this->picksTime() && $this->leavesOutSeconds() ?: Absent::Property,
            withoutTime: $this->picksTime() ? Absent::Property : true,
            withoutTimezone: $this->hasTimezone ? Absent::Property : true,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return [
            $this->format(),
            function (string $attribute, mixed $value, Closure $fail): void {
                /** @var Closure(string): PotentiallyTranslatedString $fail */
                assert(is_string($value));
                $moment = $this->shown($value);
                $day = $moment->format('Y-m-d');
                match (true) {
                    $this->minDate !== null && $day < $this->minDate => $fail('validation.after_or_equal')->translate(['date' => $this->minDate]),
                    $this->maxDate !== null && $day > $this->maxDate => $fail('validation.before_or_equal')->translate(['date' => $this->maxDate]),
                    in_array($day, $this->disabledDates, true) => $fail(Catalog::current()->message('validation.date_pickable', ['date' => $day])),
                    default => ($refusal = $this->picksTime() ? $this->stepRefusal($moment) : null) === null ? null : $fail($refusal),
                };
            },
        ];
    }

    /** @internal */
    public function messages(): array
    {
        // The format is the browser's, which says nothing to the user.
        return ["{$this->name()}.date_format" => Catalog::current()->message('validation.date'), ...parent::messages()];
    }

    /** @internal */
    public function rulesBeside(SubmittedForm $form): array
    {
        $rules = parent::rulesBeside($form);
        $other = $this->start ?? $this->end;
        if ($other === null) {
            return $rules;
        }
        $value = $form->values->get($other->name());
        // The end words a range that runs backwards, unless this write leaves it as it is.
        $compares = $this->start !== null || ! $form->isSent($other->name());

        return [
            ...$rules,
            ...(blank($value) ? [] : [new RequiredWith($form->label($other->name()))]),
            ...(is_string($value) && $value !== '' && $compares ? [$this->startsBefore($form->label($other->name()), $value)] : []),
        ];
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return match (true) {
            $value instanceof DateTimeInterface => $this->isDay() ? $value->format('Y-m-d') : $this->onWire(Date::instance($value)),
            is_string($value) && ! $this->isDay() => $this->onWire(Date::parse($value)),
            // An input's value comes as JSON writes a moment.
            is_string($value) && $value !== '' => Date::parse($value)->setTimezone(config()->string('app.timezone'))->format('Y-m-d'),
            default => $value,
        };
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        if (! is_string($value) || $this->isDay()) {
            return $value;
        }
        $timezone = config()->string('app.timezone');

        // Eloquent stores a time as its digits, which it reads back in the application's time zone.
        return $this->hasTimezone ? Date::parse($value, 'UTC')->setTimezone($timezone) : Date::parse($value, $timezone);
    }

    /** @internal */
    public function comparable(mixed $value): mixed
    {
        return $this->picksTime() || ! is_string($value) || strtotime($value) === false ? $value : $this->compared($value)->format('Y-m-d');
    }

    /**
     * @internal
     *
     * @param  Column<Model|Input, DateTimeInterface>  $start
     * @param  Column<Model|Input, DateTimeInterface>  $end
     * @return array{self, self}
     */
    public static function range(Column $start, Column $end): array
    {
        [$from, $to] = [new self($start), new self($end)];
        [$from->end, $to->start] = [$end, $start];

        return [$from, $to];
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            "needs a date from the model: cast it to 'datetime' or 'date'." => ! ModelCast::isDate($this->cast()),
            "has the time zone [{$this->timezone}], which isn't in the IANA database." => $this->timezone !== null && ! Timezone::isKnown($this->timezone),
            'picks a date alone, which no time zone shifts: drop `timezone()`.' => $this->timezone !== null && ! $this->picksTime(),
            'picks a time that no time zone shifts: drop `timezone()` or `withoutTimezone()`.' => $this->timezone !== null && $this->picksTime() && ! $this->hasTimezone,
            'picks a date alone, which has no minutes and no time zone: drop `minutesStep()` and `withoutTimezone()`.' => ! $this->picksTime() && ($this->minutesStep !== null || ! $this->hasTimezone),
            'ends a range that starts with another kind of moment: give both columns one cast.' => $this->start !== null && $this->isDayOf($this->start) !== $this->isDay(),
            ...array_fill_keys($this->stepProblems(), true),
        ]));
    }

    protected function read(string $text): ?string
    {
        return Validator::make(['date' => $text], ['date' => $this->format()])->passes() ? $text : null;
    }

    protected function toDefault(mixed $value): mixed
    {
        return match (true) {
            ! $value instanceof DateTimeInterface => $value,
            // A date alone has no time zone to shift it to.
            $this->isDay() => $value->format('Y-m-d'),
            ! $this->hasTime => Date::instance($value)->utc()->format('Y-m-d'),
            ! $this->hasTimezone => $value->format(self::WALL),
            default => $this->onWire(Date::instance($value)),
        };
    }

    private function format(): string
    {
        return match (true) {
            $this->isDay() => 'date_format:Y-m-d',
            // The browser sends back the moment that the day is of, unless the user picks another day.
            ! $this->hasTime => 'date_format:Y-m-d,'.self::MOMENTS,
            ! $this->hasTimezone => 'date_format:Y-m-d\TH:i:s,Y-m-d\TH:i',
            default => 'date_format:'.self::MOMENTS,
        };
    }

    private function picksTime(): bool
    {
        return $this->hasTime && ! $this->isDay();
    }

    private function isDay(): bool
    {
        // An input's type tells no day from a time.
        return ModelCast::isDay($this->cast()) || ! $this->hasTime && $this->isInput();
    }

    /** @param Column<Model|Input, DateTimeInterface> $column */
    private function isDayOf(Column $column): bool
    {
        return ModelCast::isDay($column->cast()) || ! $this->hasTime && ($column->isInput || $column->isOfAction());
    }

    private function onWire(CarbonInterface $moment): string
    {
        return match (true) {
            ! $this->hasTimezone => $moment->setTimezone(config()->string('app.timezone'))->format(self::WALL),
            default => $moment->utc()->format(self::WIRE),
        };
    }

    /** The browser's value as the picker shows it. */
    private function shown(string $value): CarbonInterface
    {
        $moment = $this->compared($value);

        return $this->picksTime() && $this->hasTimezone ? $moment->setTimezone($this->timezone ?? Timezone::current()) : $moment;
    }

    /** The browser's value as a rule compares it, which for a day is its midnight. */
    private function compared(string $value): CarbonInterface
    {
        $moment = Date::parse($value, 'UTC');

        return $this->picksTime() ? $moment : $moment->utc()->startOfDay();
    }

    /**
     * @param  Column<Model|Input, DateTimeInterface>  $column
     * @param  Closure(int): bool  $holds
     */
    private function comparedWith(Column $column, RuleKind $kind, Closure $holds): self
    {
        return $this->beside($column, $kind, static fn (mixed $own, mixed $other, self $field, ?Field $beside): bool => is_string($own) && is_string($other)
            && strtotime($own) !== false && strtotime($other) !== false
            && ! $holds($field->compared($own) <=> ($beside instanceof self ? $beside : $field)->compared($other)));
    }

    /** @param RuleKind::After|RuleKind::Before $kind */
    private function relativeTo(RelativeDate $date, RuleKind $kind): self
    {
        return $this->ruleOf(static fn (SubmittedForm $submitted, self $field): Closure => static function (string $attribute, mixed $value, Closure $fail) use ($field, $date, $kind): void {
            assert(is_string($value));
            $order = $field->order($value, $date);
            if ($kind === RuleKind::After ? $order <= 0 : $order >= 0) {
                $fail($field->refusal($kind, ['date' => Catalog::current()->message("validation.relative.{$date->value}")]));
            }
        });
    }

    private function order(string $value, RelativeDate $date): int
    {
        $now = Date::now($this->timezone ?? Timezone::current());
        $isDay = ! $this->picksTime();
        if ($isDay || $date === RelativeDate::Today) {
            $order = $this->shown($value)->format('Y-m-d') <=> $now->format('Y-m-d');

            return $order === 0 && $date === RelativeDate::Now ? -1 : $order;
        }

        // A wall time compares by its digits.
        return $this->hasTimezone ? Date::parse($value, 'UTC') <=> $now : Date::parse($value, 'UTC')->format(self::WALL) <=> $now->format(self::WALL);
    }

    /** @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void */
    private function startsBefore(string $other, string $value): Closure
    {
        return function (string $attribute, mixed $own, Closure $fail) use ($other, $value): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            assert(is_string($own));
            if (strtotime($value) === false) {
                return;
            }
            [$start, $end] = $this->start === null ? [$own, $value] : [$value, $own];
            if ($this->compared($end)->lessThan($this->compared($start))) {
                $fail($this->start === null ? 'validation.before_or_equal' : 'validation.after_or_equal')->translate(['date' => $other]);
            }
        };
    }
}
