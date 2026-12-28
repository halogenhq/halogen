<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Answers;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\SearchesOptions;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\SelectOption;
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

    private bool $hasReorderingButtons = true;

    private bool $takesNewTags = true;

    /** @internal */
    public private(set) ?string $newTagsAbility = null;

    /** @var class-string<Model>|null */
    private ?string $newTagsModel = null;

    private ?string $emptyMessage = null;

    private ?int $searchDebounce = null;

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

    /**
     * Keeps the tags in a table of their own, through a class of yours or a plugin's. `input()` names the value, since no
     * column of the record holds it. One that finds options as the user types suggests their values as tags.
     *
     * @template TModel of Model
     *
     * @param  Column<TModel, mixed>  $column
     * @param  RelatedValue<TModel, *>  $value
     */
    public static function related(Column $column, RelatedValue $value): self
    {
        return (new self($column))->keptBy($value);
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

    /** Takes only the tags that the field suggests, and those that the record holds already. */
    public function withoutNewTags(): self
    {
        $this->takesNewTags = false;
        $this->newTagsAbility = null;

        return $this;
    }

    /**
     * Lets only those whom the ability allows add a tag that the field doesn't suggest. For everyone else, the field is one
     * `withoutNewTags()`.
     *
     * @param  class-string<Model>|null  $model  The model whose policy to ask, where it isn't the record's.
     */
    public function newTagsFor(string $ability, ?string $model = null): self
    {
        $this->takesNewTags = true;
        $this->newTagsAbility = $ability;
        $this->newTagsModel = $model;

        return $this;
    }

    /** What the list shows where no suggested tag matches, to a user who can add no other. */
    public function emptyMessage(string $message): self
    {
        $this->emptyMessage = $message;

        return $this;
    }

    /** How many milliseconds to wait after a keystroke before the server searches. */
    public function searchDebounce(int $milliseconds): self
    {
        $this->searchDebounce = $milliseconds;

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

    /** Leaves out the buttons beside a chip's handle that move it back and forth. */
    public function withoutReorderingButtons(): self
    {
        $this->hasReorderingButtons = false;

        return $this;
    }

    public function accepts(): array
    {
        return [$this->separator === null ? ValueKind::Json : ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            color: $this->color ?? Absent::Property,
            emptyMessage: $this->emptyMessage ?? Absent::Property,
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            reorderable: $this->isReorderable ?: Absent::Property,
            searchDebounce: $this->searchDebounce ?? Absent::Property,
            searchResults: $this->related instanceof SearchesOptions ?: Absent::Property,
            separator: $this->separator ?? Absent::Property,
            splitKeys: $this->splitKeys ?: Absent::Property,
            suggestions: $this->suggestions ?: Absent::Property,
            tagPrefix: $this->tagPrefix ?? Absent::Property,
            tagSuffix: $this->tagSuffix ?? Absent::Property,
            withoutNewTags: ! $this->allowsNewTags() ?: Absent::Property,
            withoutReorderingButtons: ! $this->hasReorderingButtons ?: Absent::Property,
        );
    }

    /**
     * @internal
     *
     * @return class-string<Model>|null Null where a gate's own ability decides.
     */
    public function newTagsModel(): ?string
    {
        $own = $this->column->model();

        return $this->newTagsModel ?? (is_a($own, Model::class, true) ? $own : null);
    }

    /** @internal */
    public function choiceRules(SubmittedForm $form): array
    {
        if ($this->allowsNewTags()) {
            return [];
        }

        return [function (string $attribute, mixed $value, Closure $fail) use ($form): void {
            /** @var Closure(string, string): PotentiallyTranslatedString $fail */
            $unknown = $this->unknown(is_array($value) ? $value : [], $form->kept);
            foreach ($unknown as $at) {
                $fail("{$attribute}.{$at}", 'validation.in')->translate(['attribute' => $this->attribute()]);
            }
        }];
    }

    /** @internal */
    public function validationRules(): array
    {
        return [...$this->listRules(), function (string $attribute, mixed $value, Closure $fail): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            if (is_array($value) && ! array_all($value, fn (mixed $one): bool => is_string($one))) {
                $fail('validation.string')->translate();
            }
        }];
    }

    /** @internal */
    public function itemRules(mixed $value): array
    {
        // A longer list fails before any rule reads a tag of it.
        return is_array($value) && count($value) <= $this->maxItemsForProcessing ? $this->tagRules : [];
    }

    /** @internal */
    public function defaults(): array
    {
        return parent::defaults() + ($this->separator === null ? [$this->name() => []] : []);
    }

    /** @internal */
    public function blank(): mixed
    {
        return $this->dehydrate([]);
    }

    /** @internal */
    public function clean(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        $kept = self::filled(array_map(fn (mixed $tag): mixed => is_string($tag) ? $this->cleaned($tag) : $tag, $value));

        return array_is_list($value) ? array_values($kept) : $kept;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        if ($this->separator !== null) {
            return is_string($value) && $this->separator !== '' ? array_values(self::filled(array_map(Str::trim(...), explode($this->separator, $value)))) : [];
        }

        return is_array($value) ? array_map(fn (mixed $tag): mixed => is_scalar($tag) ? (string) $tag : $tag, array_values($value)) : $value;
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        return match (true) {
            ! is_array($value) => $value,
            $value === [] && $this->isNullable => null,
            $this->separator === null => $value,
            default => implode($this->separator, array_filter($value, is_string(...))),
        };
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            "needs a list from the model: cast it to 'array', or keep the tags in a text with `TagsInput::separated()`." => $this->related === null && $this->separator === null && ! ModelCast::isJson($this->cast()),
            "keeps a list: cast its related value to 'array'." => $this->related !== null && ! ModelCast::isJson($this->cast()),
            'takes only the tags that it suggests, and suggests none: add `suggestions()`, or keep the tags in a related value that finds options.' => $this->suggestions === []
                && (! $this->takesNewTags || $this->newTagsAbility !== null) && ! $this->related instanceof SearchesOptions,
            'separates its tags with nothing but space, which a tag may hold.' => $this->separator !== null && trim($this->separator) === '',
        ]));
    }

    private function allowsNewTags(): bool
    {
        return $this->newTagsAbility === null ? $this->takesNewTags : app(Answers::class)->inspect($this->newTagsAbility, $this->newTagsModel() ?? [])->allowed();
    }

    /**
     * Where the value has a tag that the field doesn't suggest and that none of the stored values holds.
     *
     * @param  array<array-key, mixed>  $tags
     * @param  list<array<string, mixed>>  $kept
     * @return list<array-key>
     */
    private function unknown(array $tags, array $kept): array
    {
        $held = array_map(fn (array $values): array => is_array($tags = $values[$this->name()] ?? null) ? array_filter($tags, is_string(...)) : [], $kept);
        $asked = array_diff(array_filter($tags, is_string(...)), $this->suggestions, ...$held);
        if ($asked !== [] && $this->related instanceof SearchesOptions) {
            $found = Options::make($this->related->labels(array_values($asked)))->flat();
            $asked = array_diff($asked, array_map(fn (SelectOption $option): string => $option->value, $found));
        }

        return array_keys($asked);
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
