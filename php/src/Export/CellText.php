<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Action\Input;
use Halogen\Schema\Absent;
use Halogen\Schema\DateFormat;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\ValueLabel;
use Halogen\Support\Codes;
use Halogen\Support\ListCell;
use Illuminate\Support\Facades\Date;
use Stringable;
use Throwable;

/**
 * What a file holds of a value, which another program reads: no locale's separators, dates in ISO 8601, and nothing that
 * only a screen shows.
 *
 * @internal
 */
final readonly class CellText
{
    public function __construct(private string $timezone, private Input $options) {}

    public function of(SheetColumn $column, mixed $value, ?string $currency = null): Cell
    {
        $own = $column->own;
        $separator = $own->separator ?? ', ';
        $value ??= $column->text?->default instanceof Absent ? null : $column->text?->default;
        $text = match (true) {
            is_array($value) && array_is_list($value) => ListCell::join(array_map(fn (mixed $item): string => $this->item($column, $item, $separator, $currency), $value), $separator),
            default => $this->item($column, $value, $separator, $currency),
        };
        $isAmount = is_int($value) || is_float($value) || $column->isNumeric() && is_string($value) && preg_match('/^-?\d+(\.\d+)?$/D', $value) === 1;
        $isNumber = $isAmount && is_numeric($text);
        if ($text !== '' && $own !== null) {
            $text = $own->prefix.($own->limit !== null && mb_strlen($text) > $own->limit ? mb_substr($text, 0, $own->limit).'...' : $text).$own->suffix;
        }

        return new Cell($text, $isNumber && is_numeric($text), $column->isProtected());
    }

    private function item(SheetColumn $column, mixed $value, string $separator, ?string $currency): string
    {
        if ($column->own?->format !== null && $value !== null) {
            return self::plain(($column->own->format)($value, $this->options), $separator);
        }
        $format = $column->text?->textFormat;
        if ($format === null || $value === null || $value === '') {
            return self::plain($value, $separator);
        }
        $labels = $format->labels instanceof Absent ? [] : $format->labels;
        $label = array_find($labels, fn (ValueLabel $label): bool => $label->value === $value);
        $text = match (true) {
            $label !== null => $label->label,
            $format->numeric instanceof NumberFormat && is_numeric($value) => self::amount($value, $format->numeric, $currency).($currency === null ? '' : " {$currency}"),
            $format->format instanceof DateFormat && is_string($value) => $this->moment($value, $format->timezone instanceof Absent ? $this->timezone : $format->timezone),
            default => self::plain($value, $separator),
        };

        return ($format->prefix instanceof Absent ? '' : $format->prefix).$text.($format->suffix instanceof Absent ? '' : $format->suffix);
    }

    private static function amount(int|float|string $value, NumberFormat $format, ?string $currency): string
    {
        $currency ??= is_string($format->currency) ? $format->currency : null;
        $digits = $format->minorUnits === true && $currency !== null ? Codes::minorUnits($currency) : null;
        $divisor = $digits !== null ? 10 ** $digits : $format->divideBy;
        // Most amounts are whole cents, which a float holds.
        $value = is_int($divisor) && $divisor !== 0 ? (float) $value / $divisor : $value;
        $places = is_int($format->decimalPlaces) ? $format->decimalPlaces : $digits;

        return $places === null ? self::plain($value, '') : number_format((float) $value, $places, '.', '');
    }

    /** A day stays as it is, and a time tells its offset. */
    private function moment(string $value, string $timezone): string
    {
        if (preg_match('/^\d{4}-\d\d-\d\d[T ]/', $value) !== 1) {
            return $value;
        }
        try {
            return Date::parse($value)->setTimezone($timezone)->format('Y-m-d\TH:i:sp');
        } catch (Throwable) {
            return $value;
        }
    }

    private static function plain(mixed $value, string $separator): string
    {
        return match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            is_scalar($value), $value instanceof Stringable => (string) $value,
            $value === null => '',
            is_array($value) && array_is_list($value) => ListCell::join(array_map(fn (mixed $item): string => self::plain($item, $separator), $value), $separator),
            default => trim((string) json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_INVALID_UTF8_SUBSTITUTE), '"'),
        };
    }
}
