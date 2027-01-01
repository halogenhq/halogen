<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Catalogs;
use Halogen\Schema\Absent;
use Halogen\Schema\Summarizer as Schema;
use Halogen\Schema\SummaryKind;

/** What a column's values come to, over the records that the list keeps. */
abstract class Summarizer
{
    private ?string $label = null;

    private ?string $locale = null;

    /** @internal */
    abstract public function kind(): SummaryKind;

    /**
     * @internal
     *
     * @return list<ValueKind> The values that it reads.
     */
    abstract public function accepts(): array;

    /** Replaces the word that heads the value. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** Writes the value as this BCP 47 locale does, such as `en-US`, wherever the user is. */
    public function locale(string $locale): static
    {
        $this->locale = Catalogs::tag($locale);

        return $this;
    }

    /** @internal What no other summary of the column is called. */
    public function key(): string
    {
        return $this->kind()->value;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return $this->locale === null || preg_match('/^[a-z]{2,8}(-[a-z0-9]{1,8})*$/i', $this->locale) === 1 ? [] : ["has the locale [{$this->locale}], which isn't a BCP 47 tag."];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->kind(), label: $this->label ?? Absent::Property, locale: $this->locale ?? Absent::Property);
    }
}
