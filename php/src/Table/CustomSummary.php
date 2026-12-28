<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Words;
use Halogen\Schema\Summarizer as Schema;
use Halogen\Schema\SummaryKind;
use Illuminate\Contracts\Database\Query\Expression;

/** An aggregate of the host's own, such as `DB::raw('count(distinct locale)')`. */
final class CustomSummary extends Summarizer
{
    /** @internal */
    public private(set) bool $isPlain = false;

    private function __construct(private readonly string $name, /** @internal */ public readonly Expression $aggregate) {}

    /** The aggregate names the model's columns. Whoever sees the column sees what it reads. */
    public static function make(string $name, Expression $aggregate): self
    {
        return (new self($name, $aggregate))->label(Words::column($name));
    }

    /** Shows the value as text, in place of a number or a moment that the column writes as its own. */
    public function plain(): self
    {
        $this->isPlain = true;

        return $this;
    }

    /** @internal */
    public function kind(): SummaryKind
    {
        return SummaryKind::Custom;
    }

    /** @internal */
    public function accepts(): array
    {
        return ValueKind::cases();
    }

    /** @internal */
    public function key(): string
    {
        return $this->name;
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...(preg_match('/^[a-z][a-z0-9_]*$/', $this->name) === 1 ? [] : ["has a summary's name that isn't in snake case, as `languages` is."])];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $schema = parent::toSchema();

        return $this->isPlain ? new Schema($schema->kind, label: $schema->label, locale: $schema->locale, name: $this->name, plain: true) : new Schema($schema->kind, label: $schema->label, locale: $schema->locale, name: $this->name);
    }
}
