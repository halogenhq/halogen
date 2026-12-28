<?php

declare(strict_types=1);

namespace Halogen\Entries;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\FileStorage;
use Halogen\Files\FileVisibility;
use Halogen\Form\Markdown;
use Halogen\Form\ShownForm;
use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\CustomBlock;
use Halogen\RichContent\RichContentRenderer;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\EntryBase;
use Halogen\Schema\IconPosition;
use Halogen\Schema\TextEntry as Schema;
use Halogen\Support\FormatsText;
use Halogen\Support\PeeksAtRelated;
use Halogen\Support\ShowsEnum;
use Halogen\Support\WithoutIcons;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

final class TextEntry extends Entry
{
    use FormatsText, PeeksAtRelated, ShowsEnum, WithoutIcons;

    private Color|CustomColor|null $iconColor = null;

    private ?IconPosition $iconPosition = null;

    private bool $isUnwrapped = false;

    /** @internal */
    public private(set) bool $isHtml = false;

    private bool $isMarkdown = false;

    /** @var list<class-string<CustomBlock>> */
    private array $customBlocks = [];

    private ?FileStorage $storage = null;

    /** @internal */
    public private(set) bool $isTranslatable = false;

    /**
     * Shows a boolean as Yes or No, and the values of a list in a row unless `list()` or `bulleted()` sets each on a line of its own.
     *
     * @param  ModelColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows the label, the color and the icon of the case that the column holds, of the enum that the model casts it to.
     *
     * @param  ModelColumn<*, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        return (new self($column))->ofEnum($column->cast());
    }

    /**
     * Shows a column of the related record, or of each, to a user who lists them in their own resource.
     *
     * @param  RelatedColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface>  $column
     */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): mixed  $state
     */
    public static function computed(string $name, Closure $state): self
    {
        return new self(new Computed($name, $state));
    }

    /**
     * Shows what a call loads for the record, by its key, as from another service. A text column takes the same closure.
     *
     * @template TModel of Model
     *
     * @param  Closure(EloquentCollection<int, TModel>): iterable<array-key, mixed>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        return new self(Computed::loaded($name, $load));
    }

    /**
     * How many records the relation relates, of those that the user reaches.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /**
     * Whether the relation relates any record.
     *
     * @param  Relation<*>  $relation
     */
    public static function exists(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Exists, $relation));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function avg(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Avg, $column));
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function max(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Max, $column));
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function min(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Min, $column));
    }

    /** Shows a translated column in the language that the page's switcher picks. */
    public function translatable(): self
    {
        $this->isTranslatable = true;

        return $this;
    }

    public function iconColor(Color|CustomColor $color): self
    {
        $this->iconColor = $color;

        return $this;
    }

    public function iconPosition(IconPosition $position): self
    {
        $this->iconPosition = $position;

        return $this;
    }

    /** Keeps the text on one line, cut at the entry's edge. */
    public function withoutWrap(): self
    {
        $this->isUnwrapped = true;

        return $this;
    }

    /** Shows what a rich editor wrote, once the server has sanitized it. */
    public function html(): self
    {
        $this->isHtml = true;

        return $this;
    }

    /** Shows Markdown as HTML, once the server has sanitized it. */
    public function markdown(): self
    {
        $this->isMarkdown = true;

        return $this;
    }

    /** @param class-string<CustomBlock> ...$blocks Those of the editor that `html()` shows as they render. It leaves out any other. */
    public function customBlocks(string ...$blocks): self
    {
        $this->customBlocks = [...$this->customBlocks, ...array_values($blocks)];

        return $this;
    }

    /** The disk of the images that the editor attached, which `html()` leaves out without it. */
    public function fileAttachmentsDisk(string $name): self
    {
        $this->storage = ($this->storage ?? new FileStorage)->onDisk($name);

        return $this;
    }

    public function fileAttachmentsVisibility(FileVisibility $visibility): self
    {
        $this->storage = ($this->storage ?? new FileStorage)->visible($visibility);

        return $this;
    }

    /** @internal */
    public function storage(): ?FileStorage
    {
        return $this->storage;
    }

    /** @internal */
    public function rendersHtml(): bool
    {
        return $this->isHtml || $this->isMarkdown;
    }

    /**
     * The value as sanitized HTML, or null for a blank one.
     *
     * @internal
     *
     * @param  Closure(string): (string|null)  $url  Of an attached image, or null for one that the user may not see.
     */
    public function render(mixed $value, Closure $url): mixed
    {
        // The records of a relation have a value each, and a document is no list.
        if (is_array($value) && array_is_list($value)) {
            return array_map(fn (mixed $one): mixed => $this->render($one, $url), $value);
        }
        $html = match (true) {
            $this->isMarkdown => is_string($value) ? Markdown::make($value)->toHtml() : '',
            is_string($value), is_array($value) => RichContentRenderer::make()->customBlocks(...$this->customBlocks)->render($value, $url),
            default => '',
        };

        return ContentHtml::isBlank($html) ? null : $html;
    }

    public function accepts(): array
    {
        return match (true) {
            $this->isTranslatable => [ValueKind::Json],
            $this->isMarkdown => [ValueKind::Text],
            $this->isHtml => [ValueKind::Text, ValueKind::Json],
            $this->column instanceof Aggregate && $this->column->picked() === null => [ValueKind::Number],
            ($this->isList || $this->isBulleted) && $this->column instanceof ModelColumn => [ValueKind::Json],
            $this->separator !== null => [ValueKind::Text],
            $this->showsMoment() => [ValueKind::Date],
            default => ValueKind::cases(),
        };
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->formatProblems(),
            ...$this->peekProblems(),
            ...$this->enumProblems(),
            ...($this->isUnwrapped && $this->lineClamp !== null ? ['keeps its text on one line, and lineClamp() takes more: keep one of the two.'] : []),
            ...array_keys(array_filter([
                'is translatable(), which only a column of the record itself is.' => $this->isTranslatable && ! $this->column instanceof ModelColumn,
                'shows its text as html() and as markdown(): keep one of the two.' => $this->isHtml && $this->isMarkdown,
                'has customBlocks(), or a disk of attached images, without html(), which shows them.' => ! $this->isHtml && ($this->customBlocks !== [] || $this->storage !== null),
                (string) $this->storage?->problem() => $this->storage?->problem() !== null,
                'shows images of a private disk, whose links go to those who may view the record that holds them: show a column of the record itself.' => ! $this->column instanceof ModelColumn
                    && $this->storage !== null && $this->storage->problem() === null && ! $this->storage->isPublic(),
            ])),
        ];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema(
            $base,
            $this->toFormat($this->column, $this->isUnwrapped ? false : Absent::Property, $this->rendersHtml()),
            iconColor: $this->iconColor ?? Absent::Property,
            iconPosition: $this->iconPosition ?? Absent::Property,
            icons: $this->shownIcons($this->column),
        );
    }
}
