<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Halogen\Schema\Absent;
use Halogen\Schema\CheckboxListOptions;
use Halogen\Schema\Map;
use Halogen\Schema\OptionGroup;
use Halogen\Schema\SelectOption;

/** The options of a related value, in the order that the field shows them. */
final class Options
{
    /** @var list<array{string, list<Option>}> */
    private array $groups = [];

    /** @param list<Option> $options */
    private function __construct(private readonly array $options) {}

    /** @param array<string|Option> $options Each an `Option`, or a label by its value. */
    public static function make(array $options = []): self
    {
        return new self(self::listed($options));
    }

    /**
     * Adds options under a heading, after those without one.
     *
     * @param  array<string|Option>  $options
     */
    public function group(string $label, array $options): self
    {
        $this->groups[] = [$label, self::listed($options)];

        return $this;
    }

    /**
     * Whether a save may choose the value. A disabled one stays with a record that holds it.
     *
     * @internal
     *
     * @param  list<string>  $held
     */
    public function takes(string $value, array $held): bool
    {
        return in_array($value, $held, true) || array_any($this->all(), fn (Option $option): bool => $option->value === $value && ! $option->isDisabled);
    }

    /** @internal */
    public function toSchema(): CheckboxListOptions
    {
        $disabled = array_values(array_map(fn (Option $option): string => $option->value, array_filter($this->all(), fn (Option $option): bool => $option->isDisabled)));

        return new CheckboxListOptions(
            $disabled ?: Absent::Property,
            array_map(fn (array $group): OptionGroup => new OptionGroup($group[0], self::shown($group[1])), $this->groups) ?: Absent::Property,
            self::shown($this->options) ?: Absent::Property,
        );
    }

    /**
     * Every option, without its heading.
     *
     * @internal
     *
     * @return list<SelectOption>
     */
    public function flat(): array
    {
        return self::shown($this->all());
    }

    /** @return list<Option> */
    private function all(): array
    {
        return [...$this->options, ...array_merge([], ...array_column($this->groups, 1))];
    }

    /**
     * @param  array<string|Option>  $options
     * @return list<Option>
     */
    private static function listed(array $options): array
    {
        return array_map(fn (string|Option $option, int|string $value): Option => is_string($option) ? Option::make((string) $value, $option) : $option, array_values($options), array_keys($options));
    }

    /**
     * @param  list<Option>  $options
     * @return list<SelectOption>
     */
    private static function shown(array $options): array
    {
        return array_map(fn (Option $option): SelectOption => new SelectOption(
            $option->label,
            $option->value,
            description: $option->description ?? Absent::Property,
            image: $option->image ?? Absent::Property,
            props: $option->props === null ? Absent::Property : new Map($option->props),
        ), $options);
    }
}
