<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\SplitKey;
use Halogen\Schema\TagsInput as Schema;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Contracts\Validation\Rule;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use Illuminate\Translation\PotentiallyTranslatedString;
use Stringable;

final class TagsInput extends Field
{
    use TakesNull, TakesSeveral, TrimsText;

    private ?string $separator = null;

    /** @var list<string|Closure|Rule|ValidationRule|Stringable> */
    private array $tagRules = [];

    /** @var list<string> */
    private array $suggestions = [];

    private ?string $tagPrefix = null;

    private ?string $tagSuffix = null;

    /** @var list<SplitKey> */
    private array $splitKeys = [];

    private Color|CustomColor|null $color = null;

    private bool $isReorderable = false;

    private bool $hasReorderingButtons = false;

    /**
     * Keeps the tags in a list of the model.
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Keeps the tags in a text, joined by the separator.
     *
     * @param  Column<Model|Input, string>  $column
     */
    public static function separated(Column $column, string $separator): self
    {
        $field = new self($column);
        $field->separator = $separator;

        return $field;
    }

    /** What the create page starts with. */
    public function default(string ...$tags): self
    {
        return $this->setDefault(array_values($tags));
    }

    public function suggestions(string ...$suggestions): self
    {
        $this->suggestions = [...$this->suggestions, ...array_values($suggestions)];

        return $this;
    }

    /**
     * Adds rules of Laravel's or of your own that each tag takes, as `tagRules(['alpha_dash', 'max:30'])` does.
     *
     * @param  array<string|Closure|Rule|ValidationRule|Stringable>  $rules
     */
    public function tagRules(array $rules): self
    {
        $this->tagRules = [...$this->tagRules, ...array_values($rules)];

        return $this;
    }

    /** Shows a text before each tag. No tag holds it. */
    public function tagPrefix(string $prefix): self
    {
        $this->tagPrefix = $prefix;

        return $this;
    }

    public function tagSuffix(string $suffix): self
    {
        $this->tagSuffix = $suffix;

        return $this;
    }

    /** The keys that end a tag beside Enter. */
    public function splitKeys(SplitKey ...$keys): self
    {
        $this->splitKeys = [...$this->splitKeys, ...array_values($keys)];

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    public function reorderable(): self
    {
        $this->isReorderable = true;

        return $this;
    }

    public function reorderableWithButtons(): self
    {
        $this->isReorderable = $this->hasReorderingButtons = true;

        return $this;
    }

    public function accepts(): array
    {
        return [$this->separator === null ? ValueKind::Json : ValueKind::Text];
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            color: $this->color ?? Absent::Property,
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            reorderable: $this->isReorderable ?: Absent::Property,
            reorderableWithButtons: $this->hasReorderingButtons ?: Absent::Property,
            separator: $this->separator ?? Absent::Property,
            splitKeys: $this->splitKeys ?: Absent::Property,
            suggestions: $this->suggestions ?: Absent::Property,
            tagPrefix: $this->tagPrefix ?? Absent::Property,
            tagSuffix: $this->tagSuffix ?? Absent::Property,
        );
    }

    public function validationRules(): array
    {
        return [...$this->listRules(), function (string $attribute, mixed $value, Closure $fail): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            if (is_array($value) && ! array_all($value, fn (mixed $one): bool => is_string($one))) {
                $fail('validation.string')->translate();
            }
        }];
    }

    public function itemRules(mixed $value): array
    {
        // A longer list fails before any rule reads a tag of it.
        return is_array($value) && count($value) <= $this->maxItemsForProcessing ? $this->tagRules : [];
    }

    public function defaults(): array
    {
        return parent::defaults() + ($this->separator === null ? [$this->name() => []] : []);
    }

    public function blank(): mixed
    {
        return $this->dehydrate([]);
    }

    public function clean(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        $kept = self::filled(array_map(fn (mixed $tag): mixed => is_string($tag) ? $this->cleaned($tag) : $tag, $value));

        return array_is_list($value) ? array_values($kept) : $kept;
    }

    public function hydrate(mixed $value, Model $record): mixed
    {
        if ($this->separator !== null) {
            return is_string($value) && $this->separator !== '' ? array_values(self::filled(array_map(Str::trim(...), explode($this->separator, $value)))) : [];
        }

        return is_array($value) ? array_map(fn (mixed $tag): mixed => is_scalar($tag) ? (string) $tag : $tag, array_values($value)) : $value;
    }

    public function dehydrate(mixed $value): mixed
    {
        return match (true) {
            ! is_array($value) => $value,
            $value === [] && $this->isNullable => null,
            $this->separator === null => $value,
            default => implode($this->separator, array_filter($value, is_string(...))),
        };
    }

    public function problems(): array
    {
        return array_keys(array_filter([
            "needs a list from the model: cast it to 'array', or keep the tags in a text with `TagsInput::separated()`." => $this->separator === null && ! ModelCast::isJson($this->cast()),
            'separates its tags with nothing but space, which a tag may hold.' => $this->separator !== null && trim($this->separator) === '',
        ]));
    }

    /**
     * @param  array<array-key, mixed>  $tags
     * @return array<array-key, mixed>
     */
    private static function filled(array $tags): array
    {
        return array_filter($tags, fn (mixed $tag): bool => $tag !== null && $tag !== '');
    }

    protected function hasDefault(): bool
    {
        return $this->separator === null || parent::hasDefault();
    }

    protected function takesTexts(): bool
    {
        return $this->separator === null;
    }

    protected function toDefault(mixed $value): mixed
    {
        return $value instanceof Arrayable ? array_values($value->toArray()) : $value;
    }
}
