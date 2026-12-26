<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\I18n\Translations;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\TextColumn as TextSchema;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\TextColumn;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/** @internal */
final readonly class SheetColumn
{
    public string $name;

    public string $label;

    /** How the list shows the values, where it has a text column of them. */
    public ?TextSchema $text;

    /** @param string|null $locale The language whose value a translated column holds. */
    public function __construct(public ?Column $shown, public ?ExportColumn $own, public bool $isSelected, public ?string $locale = null, ?string $language = null)
    {
        $name = $own?->name() ?? $shown?->name() ?? throw new LogicException('A column of a file is the list\'s, the export\'s, or both.');
        $this->name = $locale === null ? $name : "{$name}_{$locale}";
        $schema = $shown?->toSchema(Absent::Property);
        $this->text = $schema instanceof TextSchema ? $schema : null;
        $format = $this->text?->textFormat->numeric;
        $currency = $format instanceof NumberFormat && is_string($format->currency) ? " ({$format->currency})" : '';
        $source = $own?->column;
        $label = $own->label ?? ($shown !== null ? $shown->shownLabel().$currency : Words::column($source instanceof RelatedColumn ? $source->relation() : $name));
        $this->label = $language === null ? $label : "{$label} ({$language})";
    }

    /** @return ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed|RelatedTrend|null Null where the export's own closure gives the value. */
    public function source(): ModelColumn|RelatedColumn|Aggregate|Computed|RelatedTrend|null
    {
        return $this->own?->state !== null ? null : $this->own->column ?? $this->shown?->column;
    }

    /** The currency of the record's own amount, which no header can name. */
    public function currencyOf(Model $record): ?string
    {
        return $this->shown instanceof TextColumn ? $this->shown->currencyOf($record) : null;
    }

    /** The column that a translation driver reads, where the value is of one language. */
    public function translated(): ?string
    {
        $source = $this->locale === null ? null : $this->source();

        return $source instanceof ModelColumn ? $source->name() : null;
    }

    /** @return non-empty-list<self> One for each of the panel's languages where the column is translated. */
    public function inLocales(Translations $translations): array
    {
        $source = $this->source();
        if (! $source instanceof ModelColumn || ! $translations->translates($source->holder(), $source->name())) {
            return [$this];
        }

        return array_map(fn (string $locale): self => new self($this->shown, $this->own, $this->isSelected, $locale, $translations->names[$locale]), $translations->locales()) ?: [$this];
    }

    /** The list's column whose values one call loads for many records, where the file shows them. */
    public function loaded(): ?Column
    {
        return $this->shown?->load !== null && $this->source() === $this->shown->column ? $this->shown : null;
    }

    public function isProtected(): bool
    {
        return $this->own->isProtected ?? true;
    }

    /** Whether the values are amounts, which a text of digits is one of too. */
    public function isNumeric(): bool
    {
        return $this->text?->textFormat->numeric instanceof NumberFormat;
    }
}
