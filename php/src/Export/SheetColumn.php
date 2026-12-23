<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\TextColumn as TextSchema;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/** @internal */
final readonly class SheetColumn
{
    public string $name;

    public string $label;

    /** How the list shows the values, where it has a text column of them. */
    public ?TextSchema $text;

    public function __construct(public ?Column $shown, public ?ExportColumn $own, public bool $isSelected)
    {
        $this->name = $own?->name() ?? $shown?->name() ?? throw new LogicException('A column of a file is the list\'s, the export\'s, or both.');
        $schema = $shown?->toSchema(Absent::Property);
        $this->text = $schema instanceof TextSchema ? $schema : null;
        $format = $this->text?->textFormat->numeric;
        $currency = $format instanceof NumberFormat && is_string($format->currency) ? " ({$format->currency})" : '';
        $source = $own?->column;
        $this->label = $own->label ?? ($shown !== null ? $shown->shownLabel().$currency : Words::column($source instanceof RelatedColumn ? $source->relation() : $this->name));
    }

    /** @return ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed|null Null where the export's own closure gives the value. */
    public function source(): ModelColumn|RelatedColumn|Aggregate|Computed|null
    {
        return $this->own?->state !== null ? null : $this->own->column ?? $this->shown?->column;
    }

    /** The list's column whose values one call loads for many records, where the file shows them. */
    public function loaded(): ?TextColumn
    {
        return $this->shown instanceof TextColumn && $this->shown->load !== null && $this->source() === $this->shown->column ? $this->shown : null;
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
