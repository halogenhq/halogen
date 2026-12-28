<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\CodeEntry as Schema;
use Halogen\Schema\EntryBase;
use Halogen\Schema\Language;
use Illuminate\Support\Collection;

/** Shows a text as code, or a value of JSON, indented. */
final class CodeEntry extends Entry
{
    private ?Language $language = null;

    private bool $isCopyable = false;

    /** @param ModelColumn<*, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    public function language(Language $language): self
    {
        $this->language = $language;

        return $this;
    }

    /** Adds a button that copies the code. */
    public function copyable(): self
    {
        $this->isCopyable = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, copyable: $this->isCopyable ?: Absent::Property, language: $this->language ?? Absent::Property);
    }
}
