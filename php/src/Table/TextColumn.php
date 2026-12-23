<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\CardRole;
use Halogen\Schema\CodeKind;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\DateFormat;
use Halogen\Schema\Icon;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\TextColumn as Schema;
use Halogen\Schema\TextFormat;
use Halogen\Schema\ValueColor;
use Halogen\Schema\ValueLabel;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Support\Collection;
use InvalidArgumentException;

use function Illuminate\Support\enum_value;

final class TextColumn extends Column
{
    /** @internal */
    public private(set) bool $isBadge = false;

    private ?DateFormat $format = null;

    private ?string $timezone = null;

    private ?NumberFormat $numeric = null;

    private ?CodeKind $nameOf = null;

    private ?PhoneFormat $phone = null;

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $icon = null;

    private Color|CustomColor|null $color = null;

    /** @var array<Color|CustomColor> */
    private array $colors = [];

    /** @var array<string> */
    private array $labels = [];

    private bool $isCopyable = false;

    private ?int $limit = null;

    private bool $wraps = false;

    private ?int $lineClamp = null;

    private ?string $placeholder = null;

    private ?string $tooltip = null;

    private mixed $default = null;

    private bool $isList = false;

    private ?int $listLimit = null;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $description = null;

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    private array $sortedBy = [];

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    private array $searchedBy = [];

    /** @internal */
    public private(set) ?Closure $url = null;

    /** @internal */
    public private(set) bool $linksToRelated = false;

    private bool $opensInNewTab = false;

    /**
     * Shows a boolean as Yes or No. Call `list()` on a column of a list.
     *
     * @param  ModelColumn<Model, string|int|float|bool|BackedEnum|DateTimeInterface|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** @param RelatedColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): mixed  $state
     */
    public static function computed(string $name, Closure $state): self
    {
        return new self(new Computed($name, $state));
    }

    /**
     * How many records the relation relates.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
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

    /**
     * Sorts a computed column by the columns, in turn.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function sortableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->sortedBy = array_values($columns);
        $this->isSortable = true;

        return $this;
    }

    /**
     * Searches a computed column through the columns.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function searchableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->searchedBy = array_values($columns);
        $this->isSearchable = true;

        return $this;
    }

    public function sortColumns(): array
    {
        return $this->isSortable && $this->column instanceof Computed ? $this->sortedBy : parent::sortColumns();
    }

    public function searchColumns(): array
    {
        return $this->isSearchable && $this->column instanceof Computed ? $this->searchedBy : parent::searchColumns();
    }

    /** The list's search looks in the column. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    public function badge(): self
    {
        $this->isBadge = true;

        return $this;
    }

    public function date(): self
    {
        $this->format = DateFormat::Date;

        return $this;
    }

    public function dateTime(): self
    {
        $this->format = DateFormat::DateTime;

        return $this;
    }

    /** Shows its times in this IANA zone, such as `Asia/Ho_Chi_Minh`, wherever the user is. */
    public function timezone(string $timezone): self
    {
        if (! Timezone::isKnown($timezone)) {
            throw new InvalidArgumentException("[{$timezone}] is no time zone that PHP knows.");
        }
        $this->timezone = $timezone;

        return $this;
    }

    /** How long ago the time was. */
    public function since(): self
    {
        $this->format = DateFormat::Since;

        return $this;
    }

    /** An amount in the currency of an ISO 4217 code. */
    public function money(string $currency): self
    {
        $this->numeric = new NumberFormat(currency: $currency);

        return $this;
    }

    /** A number in the page's locale. */
    public function numeric(?int $decimalPlaces = null): self
    {
        $this->numeric = new NumberFormat(decimalPlaces: $decimalPlaces ?? Absent::Property);

        return $this;
    }

    /** Shows a country's name in place of its ISO 3166-1 code. */
    public function countryName(): self
    {
        $this->nameOf = CodeKind::Country;

        return $this;
    }

    /** Shows a currency's name in place of its ISO 4217 code. */
    public function currencyName(): self
    {
        $this->nameOf = CodeKind::Currency;

        return $this;
    }

    /** Shows a language's name in place of its code. */
    public function languageName(): self
    {
        $this->nameOf = CodeKind::Language;

        return $this;
    }

    /** Shows a time zone's name in place of its IANA name. */
    public function timeZoneName(): self
    {
        $this->nameOf = CodeKind::TimeZone;

        return $this;
    }

    /** Shows a number in E.164 as people write it, with a link that calls it. */
    public function phone(PhoneFormat $format = PhoneFormat::International): self
    {
        $this->phone = $format;

        return $this;
    }

    public function prefix(string $prefix): self
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): self
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @param array<Color|CustomColor> $colors By value, over `color()`. */
    public function colors(array $colors): self
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<string> $labels By value, in place of the value. */
    public function labels(array $labels): self
    {
        $this->labels = array_replace($this->labels, $labels);

        return $this;
    }

    public function copyable(): self
    {
        $this->isCopyable = true;

        return $this;
    }

    public function limit(int $characters): self
    {
        $this->limit = $characters;

        return $this;
    }

    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    public function lineClamp(int $lines): self
    {
        $this->lineClamp = $lines;

        return $this->wrap();
    }

    /** Shows each value of a list. */
    public function list(): self
    {
        $this->isList = true;

        return $this;
    }

    /** Shows the first values of a list, and how many more there are. */
    public function limitList(int $values): self
    {
        $this->isList = true;
        $this->listLimit = $values;

        return $this;
    }

    /**
     * Shows another column's value under this one's.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function description(ModelColumn $column): self
    {
        $this->description = $column;

        return $this;
    }

    /** @internal */
    public function withoutDescription(): self
    {
        $column = clone $this;
        $column->description = null;

        return $column;
    }

    /**
     * Links each cell to the URL, unless it is null or its scheme is none of http, https, mailto and tel.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;
        $this->linksToRelated = false;

        return $this;
    }

    /** Links each cell to its related record's page in the panel, where the user may open it. */
    public function urlToRelated(): self
    {
        $this->url = null;
        $this->linksToRelated = true;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function tooltip(string $tooltip): self
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    /** The value that an empty one shows as. */
    public function default(mixed $value): self
    {
        $this->default = enum_value($value);

        return $this;
    }

    public function accepts(): array
    {
        if ($this->column instanceof Aggregate) {
            return [ValueKind::Number];
        }

        return $this->isList && $this->column instanceof ModelColumn ? [ValueKind::Json] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date];
    }

    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...array_keys(array_filter([
                'has a sortableBy() or a searchableBy(), which only a computed column takes.' => ($this->sortedBy !== [] || $this->searchedBy !== []) && ! $this->column instanceof Computed,
                'has a limitList() of no values.' => $this->listLimit !== null && $this->listLimit < 1,
                'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null && ! $this->linksToRelated,
                'has urlToRelated(), which only a column of a relation to one record takes.' => $this->linksToRelated && ! ($this->column instanceof RelatedColumn && array_any([BelongsTo::class, HasOne::class], fn (string $kind): bool => is_a($this->column->relationType() ?? '', $kind, true))),
            ])),
        ];
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        // Digits line up at the end.
        $this->alignment ??= $this->numeric === null ? null : Alignment::End;

        return new Schema(
            $this->base($card),
            new TextFormat(
                badge: $this->isBadge ? true : Absent::Property,
                color: $this->color ?? Absent::Property,
                colors: $this->byValue($this->colors, fn (mixed $value, Color|CustomColor $color) => new ValueColor($color, $value)),
                copyable: $this->isCopyable ? true : Absent::Property,
                format: $this->format ?? Absent::Property,
                icon: $this->icon ?? Absent::Property,
                labels: $this->byValue($this->labels, fn (mixed $value, string $label) => new ValueLabel($label, $value)),
                limit: $this->limit ?? Absent::Property,
                limitList: $this->listLimit ?? Absent::Property,
                lineClamp: $this->lineClamp ?? Absent::Property,
                list: $this->isList ?: Absent::Property,
                nameOf: $this->nameOf ?? Absent::Property,
                numeric: $this->numeric ?? Absent::Property,
                phone: $this->phone ?? Absent::Property,
                prefix: $this->prefix ?? Absent::Property,
                suffix: $this->suffix ?? Absent::Property,
                timezone: $this->timezone ?? Absent::Property,
                wrap: $this->wraps || $this->lineClamp !== null ? true : Absent::Property,
            ),
            default: $this->default ?? Absent::Property,
            description: $this->description?->name() ?? Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            tooltip: $this->tooltip ?? Absent::Property,
        );
    }
}
