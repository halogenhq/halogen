<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Summarizer as Schema;
use Halogen\Schema\SummaryKind;

/** How many records have a value in the column. */
final class Count extends Summarizer
{
    /** @internal */
    public private(set) bool $countsIcons = false;

    public static function make(): self
    {
        return new self;
    }

    /** Counts the records of each value that an `IconColumn` draws an icon for, beside that icon. */
    public function icons(): self
    {
        $this->countsIcons = true;

        return $this;
    }

    /** @internal */
    public function kind(): SummaryKind
    {
        return SummaryKind::Count;
    }

    /** @internal */
    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $schema = parent::toSchema();

        return $this->countsIcons ? new Schema($schema->kind, true, $schema->label, $schema->locale) : $schema;
    }
}
