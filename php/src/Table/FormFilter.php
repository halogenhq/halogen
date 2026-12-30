<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\FormComponent;
use Halogen\Form\ShownForm;
use Halogen\Schema\QueryFilter as Schema;
use LogicException;

/**
 * A filter by the values of a small form, which its fields' rules check. Where one refuses its value, the filter keeps every
 * record.
 *
 * @template TInput of Input
 */
final class FormFilter extends FieldsFilter
{
    /** @use TakesInput<TInput> */
    use TakesInput;

    private Form $form;

    private ?ShownForm $shown = null;

    /** @var (Closure(array<mixed>): (array<string, mixed>|null))|null */
    private ?Closure $validate = null;

    /**
     * The fields fill the input: `FormFilter::make('reading_time', ReadingTime::class, fn (Columns $input) => [...])`.
     *
     * @template TFilter of Input
     *
     * @param  class-string<TFilter>  $input
     * @param  Closure(Columns<TFilter>): list<Field|FormComponent>  $components
     * @return self<TFilter>
     */
    public static function make(string $name, string $input, Closure $components): self
    {
        /** @var self<TFilter> $filter */
        $filter = new self(null, $name);
        $filter->input = $input;
        $filter->form = Form::make($components(new Columns($input)));

        return $filter;
    }

    /** @internal */
    public function form(): Form
    {
        return $this->form;
    }

    /**
     * @internal
     *
     * @return list<Field> Those that the user sees.
     */
    public function shownFields(): array
    {
        return $this->shown?->fields() ?? $this->form->fields;
    }

    /**
     * The filter with the fields that the user sees.
     *
     * @internal
     *
     * @param  Closure(array<mixed>): (array<string, mixed>|null)  $validate  What the fields take of the texts, or null where one refuses its own.
     * @return self<TInput>
     */
    public function shownAs(ShownForm $shown, Closure $validate): self
    {
        $filter = clone $this;
        $filter->shown = $shown;
        $filter->validate = $validate;

        return $filter;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), form: $this->form->toSchema($this->shown ?? new ShownForm($this->form->fields, fn (): bool => true)));
    }

    /** @internal */
    public function read(array $asked): ?array
    {
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($this->shownFields(), fn (Field $field): bool => ! $field->isLocked));
        $known = array_intersect_key($asked, array_flip($names));

        return $known === [] || $this->values($known) === null ? null : $known;
    }

    /**
     * What its fields hold for the value, or null for one that they refuse.
     *
     * @internal
     *
     * @param  array<mixed>  $value  What `read()` returned.
     * @return TInput|null
     */
    public function holds(array $value): ?Input
    {
        return $this->input($value);
    }

    /** @internal */
    public function problems(): array
    {
        return $this->query === null ? ['has no query to keep: call queryUsing()'] : [];
    }

    /**
     * @param  array<mixed>  $value
     * @return TInput|null
     */
    private function input(array $value): ?Input
    {
        $values = $this->values($value);

        return $values === null ? null : InputClass::make($this->input, $values);
    }

    /**
     * @param  array<mixed>  $value
     * @return array<string, mixed>|null
     */
    private function values(array $value): ?array
    {
        return $this->validate === null ? throw new LogicException("The filter [{$this->name}] is read outside its list.") : ($this->validate)($value);
    }
}
