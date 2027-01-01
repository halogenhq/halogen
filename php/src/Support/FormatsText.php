<?php

declare(strict_types=1);

namespace Halogen\Support;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\I18n\Catalogs;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\CodeKind;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\DateFormat;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\TextFormat;
use Halogen\Schema\TextSize;
use Halogen\Schema\ValueColor;
use Halogen\Schema\ValueIcon;
use Halogen\Schema\ValueLabel;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

use function Illuminate\Support\enum_value;

/**
 * How a column and an entry show a value as text.
 *
 * @internal
 */
trait FormatsText
{
    /** @internal */
    public private(set) bool $isBadge = false;

    private ?DateFormat $format = null;

    private ?string $timezone = null;

    private ?NumberFormat $numeric = null;

    private ?Closure $currencyUsing = null;

    private ?int $divisor = null;

    private bool $isInMinorUnits = false;

    private bool $isCompact = false;

    private ?string $locale = null;

    private ?CodeKind $nameOf = null;

    private ?PhoneFormat $phone = null;

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $icon = null;

    private Color|CustomColor|null $color = null;

    /** @var array<Color|CustomColor> */
    private array $colors = [];

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    /** @var array<string> */
    private array $labels = [];

    private bool $isCopyable = false;

    private bool $hasAvatar = false;

    private ?int $limit = null;

    private ?int $lineClamp = null;

    private bool $isList = false;

    private ?int $listLimit = null;

    private bool $isBulleted = false;

    private bool $isExpandable = false;

    private ?string $separator = null;

    private ?int $words = null;

    private ?TextSize $size = null;

    private ?FontWeight $weight = null;

    private ?FontFamily $fontFamily = null;

    private ?DateStyle $dateStyle = null;

    private ?DateStyle $timeStyle = null;

    private ?DateFormat $dateTooltip = null;

    public function badge(): static
    {
        $this->isBadge = true;

        return $this;
    }

    public function date(): static
    {
        $this->format = DateFormat::Date;

        return $this;
    }

    public function dateTime(): static
    {
        $this->format = DateFormat::DateTime;

        return $this;
    }

    /** Shows its times in this IANA zone, such as `Asia/Ho_Chi_Minh`, wherever the user is. */
    public function timezone(string $timezone): static
    {
        if (! Timezone::isKnown($timezone)) {
            throw new InvalidArgumentException("[{$timezone}] is no time zone that PHP knows.");
        }
        $this->timezone = $timezone;

        return $this;
    }

    /** How long ago the time was. */
    public function since(): static
    {
        $this->format = DateFormat::Since;

        return $this;
    }

    /** An amount in the currency of an ISO 4217 code. */
    public function money(string $currency): static
    {
        $this->numeric = new NumberFormat(currency: $currency, decimalPlaces: $this->numeric->decimalPlaces ?? Absent::Property);

        return $this;
    }

    /**
     * An amount in the currency that the closure gives each record, an ISO 4217 code, or null for that of `money()`. An
     * amount without either shows as a plain number. A column takes no Sum, Average or Range with it, since amounts of
     * several currencies don't add up.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|BackedEnum|null)  $currency
     */
    public function moneyUsing(Closure $currency): static
    {
        $this->numeric ??= new NumberFormat;
        $this->currencyUsing = $currency;

        return $this;
    }

    /** @internal Null for a code that isn't three letters too, which the browser's formatter fails on. */
    public function currencyOf(mixed $record): ?string
    {
        $code = $this->currencyUsing === null ? null : enum_value(($this->currencyUsing)($record));

        return is_string($code) && preg_match('/^[a-z]{3}$/Di', $code) === 1 ? strtoupper($code) : null;
    }

    /** A number in the page's locale. */
    public function numeric(?int $decimalPlaces = null): static
    {
        $this->numeric = new NumberFormat(currency: $this->numeric->currency ?? Absent::Property, decimalPlaces: $decimalPlaces ?? Absent::Property);

        return $this;
    }

    /** Divides the number before it shows, as by 100 for an amount that the column keeps in cents. */
    public function divideBy(int $divisor): static
    {
        if ($divisor < 1) {
            throw new InvalidArgumentException("divideBy({$divisor}) needs one at least.");
        }
        $this->numeric ??= new NumberFormat;
        $this->divisor = $divisor;

        return $this;
    }

    /**
     * Reads the amount in the minor unit of its currency, as one that the column keeps in cents: 500 shows as $5.00 in US
     * dollars and as ¥500 in yen. An amount without a currency shows as it is.
     */
    public function minorUnits(): static
    {
        $this->numeric ??= new NumberFormat;
        $this->isInMinorUnits = true;

        return $this;
    }

    /** Shows the number in its short form, as in `1.2K`. */
    public function compact(): static
    {
        $this->numeric ??= new NumberFormat;
        $this->isCompact = true;

        return $this;
    }

    /** Writes the number as this BCP 47 locale does, such as `en-US`, wherever the user is. */
    public function locale(string $locale): static
    {
        $tag = Catalogs::tag($locale);
        if (! FormattingLocale::isTag($tag)) {
            throw new InvalidArgumentException("locale(): [{$locale}] isn't a language tag, such as de-DE.");
        }
        $this->numeric ??= new NumberFormat;
        $this->locale = $tag;

        return $this;
    }

    private function number(NumberFormat $format): NumberFormat
    {
        return new NumberFormat(
            compact: $this->isCompact ?: Absent::Property,
            currency: $format->currency,
            decimalPlaces: $format->decimalPlaces,
            divideBy: $this->divisor ?? Absent::Property,
            locale: $this->locale ?? Absent::Property,
            minorUnits: $this->isInMinorUnits ?: Absent::Property,
        );
    }

    /** Shows a country's name in place of its ISO 3166-1 code. */
    public function countryName(): static
    {
        $this->nameOf = CodeKind::Country;

        return $this;
    }

    /** Shows a currency's name in place of its ISO 4217 code. */
    public function currencyName(): static
    {
        $this->nameOf = CodeKind::Currency;

        return $this;
    }

    /** Shows a language's name in place of its code. */
    public function languageName(): static
    {
        $this->nameOf = CodeKind::Language;

        return $this;
    }

    /** Shows a time zone's name in place of its IANA name. */
    public function timeZoneName(): static
    {
        $this->nameOf = CodeKind::TimeZone;

        return $this;
    }

    /** Shows a number in E.164 as people write it, with a link that calls it. */
    public function phone(PhoneFormat $format = PhoneFormat::International): static
    {
        $this->phone = $format;

        return $this;
    }

    public function prefix(string $prefix): static
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): static
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): static
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * Shows an icon with each value: in its `badge()`, or before a single value shown as text. It wins over `icon()`.
     *
     * @param  array<Icon|CustomIcon>  $icons  By value, as in `['draft' => Icon::Pencil]`.
     */
    public function icons(array $icons): static
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    public function color(Color|CustomColor $color): static
    {
        $this->color = $color;

        return $this;
    }

    /** @param array<Color|CustomColor> $colors By value, over `color()`. */
    public function colors(array $colors): static
    {
        $this->colors = array_replace($this->colors, $colors);

        return $this;
    }

    /** @param array<string> $labels By value, in place of the value. */
    public function labels(array $labels): static
    {
        $this->labels = array_replace($this->labels, $labels);

        return $this;
    }

    /** Shows the initials of the person that the value names before it, in a tone that the name picks. */
    public function avatar(): static
    {
        $this->hasAvatar = true;

        return $this;
    }

    public function copyable(): static
    {
        $this->isCopyable = true;

        return $this;
    }

    public function limit(int $characters): static
    {
        $this->limit = $characters;

        return $this;
    }

    public function lineClamp(int $lines): static
    {
        $this->lineClamp = $lines;

        return $this;
    }

    /** Shows each value of a list. */
    public function list(): static
    {
        $this->isList = true;

        return $this;
    }

    /** Shows the first values of a list, and how many more there are. */
    public function limitList(int $values): static
    {
        $this->listLimit = $values;

        return $this;
    }

    /** The time of day alone. */
    public function time(): static
    {
        $this->format = DateFormat::Time;

        return $this;
    }

    /** How long the date is, as in `2 November 2026`, and in what detail. */
    public function dateStyle(DateStyle $style): static
    {
        $this->dateStyle = $style;

        return $this;
    }

    public function timeStyle(DateStyle $style): static
    {
        $this->timeStyle = $style;

        return $this;
    }

    /** Shows the time in this format on hover, such as the full one of what `since()` shortens. */
    public function dateTooltip(DateFormat $format = DateFormat::DateTime): static
    {
        $this->dateTooltip = $format;

        return $this;
    }

    public function size(TextSize $size): static
    {
        $this->size = $size;

        return $this;
    }

    public function weight(FontWeight $weight): static
    {
        $this->weight = $weight;

        return $this;
    }

    public function fontFamily(FontFamily $family): static
    {
        $this->fontFamily = $family;

        return $this;
    }

    /** Shows the first words. */
    public function words(int $words): static
    {
        $this->words = $words;

        return $this;
    }

    /** Splits a text into the values of a list. */
    public function separator(string $separator = ','): static
    {
        $this->separator = $separator;

        return $this;
    }

    /** Shows each value of a list beside a bullet. */
    public function bulleted(): static
    {
        $this->isBulleted = true;

        return $this;
    }

    /** Opens the values that `limitList()` keeps back. */
    public function expandableLimitedList(): static
    {
        $this->isExpandable = true;

        return $this;
    }

    /** @return list<string> */
    private function formatProblems(): array
    {
        return array_keys(array_filter([
            'has minorUnits() and divideBy(), which both divide the amount: keep one of the two.' => $this->isInMinorUnits && $this->divisor !== null,
            'has a limitList() of no values.' => $this->listLimit !== null && $this->listLimit < 1,
            'has expandableLimitedList() without a limitList().' => $this->isExpandable && $this->listLimit === null,
            'shows a date alone, which no time zone shifts: drop `timezone()`.' => $this->timezone !== null && $this->showsDay(),
        ]));
    }

    // A text may hold the time of day that a TimePicker writes.
    private function showsMoment(): bool
    {
        return $this->timezone !== null || $this->dateStyle !== null || $this->dateTooltip !== null
            || in_array($this->format, [DateFormat::Date, DateFormat::DateTime, DateFormat::Since], true);
    }

    private function showsDay(): bool
    {
        $of = $this->column instanceof Aggregate ? $this->column->picked() : $this->column;

        return match (true) {
            $of instanceof ModelColumn => ModelCast::isDay($of->cast()),
            $of instanceof RelatedColumn && $of->relationType() !== null => ModelCast::isDay(ModelCast::of($of->holder(), $of->name())),
            default => false,
        };
    }

    /**
     * @param  ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed|RelatedTrend  $of
     * @return list<ValueIcon>|Absent
     */
    private function shownIcons(ModelColumn|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $of): array|Absent
    {
        return ByValue::of($of, $this->icons, fn (mixed $value, Icon|CustomIcon $icon) => new ValueIcon($icon, $value));
    }

    /** @param ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Relation<*>|Aggregate|Computed|RelatedTrend $of */
    private function toFormat(ModelColumn|RelatedColumn|Relation|Aggregate|Computed|RelatedTrend $of, bool|Absent $wrap, bool $isHtml = false): TextFormat
    {
        return new TextFormat(
            avatar: $this->hasAvatar ?: Absent::Property,
            badge: $this->isBadge ?: Absent::Property,
            bulleted: $this->isBulleted ?: Absent::Property,
            color: $this->color ?? Absent::Property,
            colors: ByValue::of($of, $this->colors, fn (mixed $value, Color|CustomColor $color) => new ValueColor($color, $value)),
            copyable: $this->isCopyable ?: Absent::Property,
            dateStyle: $this->dateStyle ?? Absent::Property,
            dateTooltip: $this->dateTooltip ?? Absent::Property,
            expandableLimitedList: $this->isExpandable ?: Absent::Property,
            fontFamily: $this->fontFamily ?? Absent::Property,
            format: $this->format ?? Absent::Property,
            html: $isHtml ?: Absent::Property,
            icon: $this->icon ?? Absent::Property,
            labels: ByValue::of($of, $this->labels, fn (mixed $value, string $label) => new ValueLabel($label, $value)),
            limit: $this->limit ?? Absent::Property,
            limitList: $this->listLimit ?? Absent::Property,
            lineClamp: $this->lineClamp ?? Absent::Property,
            list: $this->isList ?: Absent::Property,
            nameOf: $this->nameOf ?? Absent::Property,
            numeric: $this->numeric === null ? Absent::Property : $this->number($this->numeric),
            phone: $this->phone ?? Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            separator: $this->separator ?? Absent::Property,
            size: $this->size ?? Absent::Property,
            suffix: $this->suffix ?? Absent::Property,
            timeStyle: $this->timeStyle ?? Absent::Property,
            timezone: $this->timezone ?? Absent::Property,
            weight: $this->weight ?? Absent::Property,
            words: $this->words ?? Absent::Property,
            wrap: $wrap,
        );
    }
}
