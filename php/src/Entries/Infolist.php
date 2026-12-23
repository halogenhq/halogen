<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Form\Form;
use Halogen\Form\FormComponent;
use Halogen\Form\Layout;
use Halogen\Form\Shown;
use Halogen\Form\ShownForm;
use Halogen\Form\TakesLayoutColumns;
use Halogen\Schema\Infolist as Schema;
use Halogen\Schema\Map;

/** What a page or a modal shows of a record: entries, and the layouts that hold them. */
final class Infolist
{
    use TakesLayoutColumns;

    /**
     * Those that its layouts hold too, in their order.
     *
     * @var list<Entry>
     */
    public readonly array $entries;

    /** @param list<FormComponent> $components */
    private function __construct(private readonly array $components)
    {
        foreach ($components as $component) {
            $component->hideWithin(new Shown);
        }
        $this->entries = Entry::within($components);
    }

    /** @param list<FormComponent> $components */
    public static function make(array $components): self
    {
        return new self($components);
    }

    /**
     * @internal
     *
     * @return list<Layout>
     */
    public function layouts(): array
    {
        return Form::layoutsOf($this->components);
    }

    /** @internal */
    public function hasFields(): bool
    {
        return array_any($this->components, fn (FormComponent $component): bool => $component->fields() !== []);
    }

    /** @internal */
    public function toSchema(ShownForm $shown): Schema
    {
        return new Schema(columns: $this->columns ?? new Map(['default' => 1, 'md' => 2]), components: $shown->draw($this->components));
    }
}
