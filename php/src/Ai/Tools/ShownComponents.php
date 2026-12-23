<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Schema\Absent;

/**
 * What a page's schema says of its named components, such as their labels and the options that they offer.
 *
 * @internal
 *
 * @phpstan-type Props array<string, mixed>
 */
final readonly class ShownComponents
{
    // A longer text comes cut, with its length.
    private const int LONGEST_TEXT = 2000;

    /** @param array<string, Props> $props By the component's name. */
    private function __construct(private array $props) {}

    /**
     * @param  mixed  $shown  Whatever the wire has: a form, an infolist or some of their components.
     * @param  array<string>  $names  The components to find, whose own children name something else.
     */
    public static function in(mixed $shown, array $names): self
    {
        if ($shown instanceof Absent) {
            return new self([]);
        }
        $found = [];
        self::find(json_decode(json_encode($shown, JSON_THROW_ON_ERROR), true), array_flip($names), $found);

        return new self($found);
    }

    /** @return Props */
    public function props(string $name): array
    {
        return $this->props[$name] ?? [];
    }

    /**
     * Those that a write may choose.
     *
     * @return array<string> By their value's text.
     */
    public function options(string $name): array
    {
        $props = $this->props($name);
        $options = [self::labels($props['options'] ?? null)];
        foreach (is_array($props['optionGroups'] ?? null) ? $props['optionGroups'] : [] as $group) {
            $options[] = self::labels(is_array($group) ? $group['options'] ?? null : null);
        }
        $disabled = is_array($props['disabledOptions'] ?? null) ? $props['disabledOptions'] : [];

        return array_diff_key(array_replace(...$options), array_flip(array_filter($disabled, is_string(...))));
    }

    /**
     * A record's values, each beside the label that the panel shows for it.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function labelled(array $attributes): array
    {
        $labelled = [];
        foreach ($attributes as $name => $value) {
            $labelled[$name] = $this->value($name, $value);
        }

        return $labelled;
    }

    public function value(string $name, mixed $value): mixed
    {
        $props = $this->props($name);
        $text = match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            is_scalar($value) => (string) $value,
            default => null,
        };
        $label = $text === null ? null : self::labels($props['labels'] ?? null)[$text] ?? $this->options($name)[$text] ?? null;

        return $label === null ? $value : ['value' => $value, 'label' => $label];
    }

    /** The value with each of its texts cut that is too long to answer whole. */
    public static function cut(mixed $value): mixed
    {
        if (is_string($value)) {
            $length = strlen($value) <= self::LONGEST_TEXT ? 0 : mb_strlen($value);

            return $length <= self::LONGEST_TEXT ? $value : ['text' => mb_substr($value, 0, self::LONGEST_TEXT), 'truncated' => true, 'length' => $length];
        }
        if (is_object($value)) {
            $value = json_decode(json_encode($value, JSON_THROW_ON_ERROR));

            return is_object($value) ? (object) array_map(self::cut(...), get_object_vars($value)) : self::cut($value);
        }

        return is_array($value) ? array_map(self::cut(...), $value) : $value;
    }

    /** @return array<string> */
    private static function labels(mixed $listed): array
    {
        $labels = [];
        foreach (is_array($listed) ? $listed : [] as $key => $one) {
            if (is_string($one)) {
                $labels[$key] = $one;
            } elseif (is_array($one) && is_string($one['label'] ?? null) && is_scalar($one['value'] ?? null)) {
                $labels[is_bool($one['value']) ? ($one['value'] ? 'true' : 'false') : (string) $one['value']] = $one['label'];
            }
        }

        return $labels;
    }

    /**
     * @param  array<string, int>  $names
     * @param  array<string, Props>  $found
     */
    private static function find(mixed $tree, array $names, array &$found): void
    {
        if (! is_array($tree)) {
            return;
        }
        $name = $tree['name'] ?? null;
        if (is_string($name) && isset($names[$name])) {
            /** @var Props $tree */
            $found[$name] ??= $tree;

            return;
        }
        foreach ($tree as $member) {
            self::find($member, $names, $found);
        }
    }
}
