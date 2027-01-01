<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Carbon\CarbonImmutable;
use DateTimeZone;
use Halogen\Http\Catalog;
use Halogen\Schema\CheckboxList;
use Halogen\Schema\Component;
use Halogen\Schema\DateTimePicker;
use Halogen\Schema\Radio;
use Halogen\Schema\Select;
use Halogen\Schema\SelectOption;
use Halogen\Schema\TextInput;
use Halogen\Schema\ToggleButtons;
use Halogen\Support\Codes;
use Halogen\Support\WallClock;

/**
 * What a cell stands for in its form field, as text. `conformance/vectors/imports.json` has the cases.
 *
 * @internal
 */
final readonly class FieldCell
{
    /** @param string $timezone The reader's, for a field that has none. */
    public function __construct(private Component $field, private string $timezone, private string $header) {}

    /** @throws RefusedRow */
    public function read(string $text): string
    {
        $field = $this->field;

        return match (true) {
            $field instanceof TextInput && $field->minorUnits === true && is_string($field->currency) => Codes::inMinorUnits($text, $field->currency)
                ?? throw $this->refused('imports.row.not_an_amount', $text, ['currency' => $field->currency]),
            $field instanceof DateTimePicker && $field->withoutTime !== true => $this->time($field, $text),
            default => $this->option($text),
        };
    }

    /**
     * The text as a message may quote it: as it is, as the field reads it, and as the amount, the day or the number that it is.
     *
     * @return list<string>
     */
    public function spellings(string $text): array
    {
        try {
            $read = $this->read($text);
        } catch (RefusedRow) {
            $read = $text;
        }
        $field = $this->field;
        $amount = $field instanceof TextInput && $field->minorUnits === true && is_string($field->currency) ? Codes::amount($read, $field->currency) : null;
        $days = preg_filter('/^(\d{4}-\d\d-\d\d).*$/sD', '$1', [$text, $read]);

        return [$text, $read, ...($amount === null ? [] : [$amount]), ...array_values($days), ...(is_numeric($text) ? [(string) (float) $text] : [])];
    }

    // The rule of a boolean takes no words.
    public static function boolean(string $text): bool|string
    {
        return filter_var($text, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE) ?? $text;
    }

    /** @return array<array-key, mixed>|string The pairs that the text holds as JSON, or the text. */
    public static function pairs(string $text): array|string
    {
        $pairs = json_decode($text, true);

        return is_array($pairs) ? $pairs : $text;
    }

    private function time(DateTimePicker $field, string $text): string
    {
        if (preg_match('/^(\d{4}-\d\d-\d\d)(?:[T ](\d\d:\d\d)(:\d\d)?(Z|[+-]\d\d:\d\d)?)?$/D', $text, $parts) !== 1) {
            return $text;
        }
        $wall = $parts[1].'T'.($parts[2] ?? '00:00').(($parts[3] ?? '') === '' ? ':00' : $parts[3]);
        $offset = $parts[4] ?? '';
        // PHP takes a day that its month lacks for one of the next.
        $read = CarbonImmutable::createFromFormat('Y-m-d\TH:i:sP', "{$wall}Z");
        if ($read === null || $read->format('Y-m-d\TH:i:s') !== $wall) {
            return $text;
        }
        if ($field->withoutTimezone === true) {
            return $offset === '' ? $wall : $text;
        }
        $at = $offset === ''
            ? WallClock::at($read, new DateTimeZone(is_string($field->timezone) ? $field->timezone : $this->timezone))
            : CarbonImmutable::createFromFormat('Y-m-d\TH:i:sP', $wall.$offset);

        return $at === null ? $text : $at->setTimezone(new DateTimeZone('UTC'))->format('Y-m-d\TH:i:s\Z');
    }

    private function option(string $text): string
    {
        $options = $this->options();
        if (array_any($options, fn (SelectOption $option): bool => $option->value === $text)) {
            return $text;
        }
        $label = mb_strtolower($text);
        $values = array_unique(array_map(
            fn (SelectOption $option): string => $option->value,
            array_filter($options, fn (SelectOption $option): bool => mb_strtolower(trim($option->label)) === $label),
        ));

        return count($values) > 1 ? throw $this->refused('imports.row.several_options', $text) : array_first($values) ?? $text;
    }

    /** @return list<SelectOption> */
    private function options(): array
    {
        $field = $this->field;
        if (! $field instanceof Select && ! $field instanceof Radio && ! $field instanceof ToggleButtons && ! $field instanceof CheckboxList) {
            return [];
        }
        $options = is_array($field->options) ? $field->options : [];
        foreach (($field instanceof Select || $field instanceof CheckboxList) && is_array($field->optionGroups) ? $field->optionGroups : [] as $group) {
            $options = [...$options, ...$group->options];
        }

        return $options;
    }

    /** @param array<string, string> $replace */
    private function refused(string $key, string $text, array $replace = []): RefusedRow
    {
        return new RefusedRow(Catalog::current()->message($key, ['column' => $this->header, 'value' => $text, ...$replace]));
    }
}
