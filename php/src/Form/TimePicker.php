<?php

declare(strict_types=1);

namespace Halogen\Form;

use Carbon\CarbonImmutable;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\TimePicker as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;

/** Picks a time of day, which a `time` or a text column holds as `08:30:00`. No time zone shifts it. */
final class TimePicker extends Field
{
    use StepsMinutes;

    private ?string $minTime = null;

    private ?string $maxTime = null;

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with, such as `08:30`. */
    public function default(string $time): self
    {
        return $this->setDefault($time);
    }

    /** The earliest time, such as `07:00`. */
    public function minTime(string $time): self
    {
        $this->minTime = $time;

        return $this;
    }

    /** The latest time, such as `18:00`. */
    public function maxTime(string $time): self
    {
        $this->maxTime = $time;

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
            maxTime: $this->maxTime === null ? Absent::Property : self::clock($this->maxTime) ?? $this->maxTime,
            minTime: $this->minTime === null ? Absent::Property : self::clock($this->minTime) ?? $this->minTime,
            minutesStep: $this->minutesStep ?? Absent::Property,
            native: $this->isNative ?: Absent::Property,
            withoutSeconds: $this->leavesOutSeconds() ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', 'date_format:H:i:s', function (string $attribute, mixed $value, Closure $fail): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            assert(is_string($value));
            [$min, $max] = [self::clock((string) $this->minTime), self::clock((string) $this->maxTime)];
            $refusal = match (true) {
                $min !== null && $value < $min => Catalog::current()->message('validation.time_after_or_equal', ['time' => $min]),
                $max !== null && $value > $max => Catalog::current()->message('validation.time_before_or_equal', ['time' => $max]),
                default => $this->stepRefusal(CarbonImmutable::parse("1970-01-01T{$value}Z")),
            };
            if ($refusal !== null) {
                $fail($refusal);
            }
        }];
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        return is_string($value) ? self::clock($value) ?? $value : $value;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return $this->clean($value);
    }

    /** @internal */
    public function problems(): array
    {
        $times = array_filter([$this->minTime, $this->maxTime, $this->fixedDefault()], is_string(...));

        return [
            ...array_values(array_map(
                fn (string $time): string => "has the time [{$time}], which isn't one of day, such as `07:00`.",
                array_filter($times, fn (string $time): bool => self::clock($time) === null),
            )),
            ...$this->stepProblems(),
        ];
    }

    protected function read(string $text): ?string
    {
        return self::clock($text);
    }

    protected function toDefault(mixed $value): mixed
    {
        return $this->clean($value);
    }

    private static function clock(string $time): ?string
    {
        return preg_match('/^((?:[01]\d|2[0-3]):[0-5]\d)(:[0-5]\d)?$/D', $time, $parts) === 1 ? $parts[1].($parts[2] ?? ':00') : null;
    }
}
