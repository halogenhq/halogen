<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\DateTimePicker as Schema;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Translation\PotentiallyTranslatedString;

/** Picks a date and a time, which the browser sends in UTC, or a date alone where the model casts the column to `date`. */
final class DateTimePicker extends Field
{
    private const string WIRE = 'Y-m-d\TH:i:s\Z';

    private bool $hasTime = true;

    private bool $hasSeconds = true;

    private ?DateTimeInterface $start = null;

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
        $this->start = $value;

        return $this;
    }

    public function withoutTime(): self
    {
        $this->hasTime = false;

        return $this;
    }

    public function withoutSeconds(): self
    {
        $this->hasSeconds = false;

        return $this;
    }

    /** The IANA time zone to pick in, such as `Asia/Ho_Chi_Minh`. The application's, unless set. */
    public function timezone(string $timezone): self
    {
        $this->timezone = $timezone;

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

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            // A suffix icon takes 1rem beside the calendar's button.
            inputWidth: $this->suffixIcon === null ? '10rem' : '11rem',
            maxDate: $this->maxDate ?? Absent::Property,
            minDate: $this->minDate ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            timezone: $this->timezone ?? Absent::Property,
            withoutSeconds: $this->hasSeconds || ! $this->picksTime() ? Absent::Property : true,
            withoutTime: $this->picksTime() ? Absent::Property : true,
        );
    }

    public function rules(): array
    {
        return [
            $this->picksTime() ? 'date_format:Y-m-d\TH:i:s\Z,Y-m-d\TH:i:s.v\Z,Y-m-d\TH:i:sP' : 'date_format:Y-m-d',
            ...($this->minDate === null ? [] : [$this->bound($this->minDate, fn (string $day, string $bound): bool => $day >= $bound, 'validation.after_or_equal')]),
            ...($this->maxDate === null ? [] : [$this->bound($this->maxDate, fn (string $day, string $bound): bool => $day <= $bound, 'validation.before_or_equal')]),
        ];
    }

    public function defaults(): array
    {
        return match (true) {
            $this->start === null => [],
            // A date alone has no time zone to shift it to.
            $this->isDay() => [$this->name() => $this->start->format('Y-m-d')],
            default => [$this->name() => $this->hydrate($this->start->format(DATE_ATOM))],
        };
    }

    public function hydrate(mixed $value): mixed
    {
        return is_string($value) && ! $this->isDay()
            ? Date::parse($value)->utc()->format($this->picksTime() ? self::WIRE : 'Y-m-d')
            : $value;
    }

    public function dehydrate(mixed $value): mixed
    {
        // Eloquent stores a time as its digits, which it reads back in the application's time zone.
        return is_string($value) && ! $this->isDay()
            ? Date::parse($value, 'UTC')->setTimezone(config()->string('app.timezone'))
            : $value;
    }

    public function problems(): array
    {
        return array_keys(array_filter([
            "needs a date from the model: cast it to 'datetime' or 'date'." => ! ModelCast::isDate($this->cast()),
            "has the time zone [{$this->timezone}], which isn't in the IANA database." => $this->timezone !== null && ! in_array($this->timezone, DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC), true),
            'picks a date alone, which no time zone shifts: drop `timezone()`.' => $this->timezone !== null && ! $this->picksTime(),
        ]));
    }

    private function picksTime(): bool
    {
        return $this->hasTime && ! $this->isDay();
    }

    private function isDay(): bool
    {
        // An input's type tells no day from a time.
        return ModelCast::isDay($this->cast()) || ! $this->hasTime && $this->column instanceof Column && $this->column->isInput();
    }

    /**
     * @param  Closure(string, string): bool  $holds
     * @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void
     */
    private function bound(string $bound, Closure $holds, string $message): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($bound, $holds, $message): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            assert(is_string($value));
            $day = $this->picksTime()
                ? Date::parse($value)->setTimezone($this->timezone ?? config()->string('app.timezone'))->format('Y-m-d')
                : $value;
            if (! $holds($day, $bound)) {
                $fail($message)->translate(['date' => $bound]);
            }
        };
    }
}
