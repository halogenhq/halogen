<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Action\Input;
use Halogen\Action\InputText;
use Halogen\Schema\CustomFilter as Schema;
use Halogen\Schema\Map;
use Halogen\Support\DrawnByHost;

/**
 * A filter whose control a component of the host's draws. The component writes the fields of the input, whose constructor
 * takes each as a text, a number, a boolean, an enum, a date, or another input.
 *
 * @template TInput of Input
 */
final class CustomFilter extends FieldsFilter implements DrawnByHost
{
    /** @use TakesInput<TInput> */
    use TakesInput;

    public private(set) string $component = '';

    /** @var array<string, mixed> */
    public private(set) array $props = [];

    /**
     * @template TFilter of Input
     *
     * @param  class-string<TFilter>  $input
     * @return self<TFilter>
     */
    public static function make(string $name, string $component, string $input): self
    {
        /** @var self<TFilter> $filter */
        $filter = new self(null, $name);
        $filter->component = $component;
        $filter->input = $input;

        return $filter;
    }

    /**
     * @param  array<string, mixed>  $props  What the component gets beside the filter's value.
     * @return self<TInput>
     */
    public function props(array $props): self
    {
        $this->props = $props;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $base = $this->base();

        return new Schema($this->component, $base->label, $base->name, new Map($this->props), alwaysOn: $base->alwaysOn, promoted: $base->promoted);
    }

    /** @internal */
    public function read(array $asked): ?array
    {
        $known = InputText::known($this->input, $asked);

        return $known === [] || $this->input($known) === null ? null : $known;
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            'has no query to keep: call queryUsing()' => $this->query === null,
            "takes {$this->input}, which InputText can't fill from a query string. Give its constructor texts, numbers, booleans, enums, dates, lists of texts and other inputs" => ! InputText::fills($this->input),
        ]));
    }

    /**
     * @param  array<mixed>  $value
     * @return TInput|null
     */
    private function input(array $value): ?Input
    {
        return InputText::decode($this->input, $value);
    }
}
